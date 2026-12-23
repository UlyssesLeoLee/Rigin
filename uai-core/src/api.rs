//! # MOD-013 API Gateway / CLI 域层（`UAI-DD-MOD-013`）
//!
//! 对外暴露**资产提交 / 结果查询 / 修正提交**三类请求的**字段级校验**、**1:1 路由**
//! 与 **run 存储**。CLI（`uai-cli`）是 MVP 唯一交互形态，本模块是其背后的域层。
//!
//! ## 覆盖的规格
//!
//! | 规格 | 本模块的落点 |
//! |---|---|
//! | `UAI-DD-IF-001` 资产提交 | [`SubmitRequest`] / [`SubmitResponse`] |
//! | `UAI-DD-IF-002` 结果查询 | [`StatusRequest`] / [`StatusResponse`] |
//! | `UAI-DD-IF-003` 人工修正提交 | [`CorrectRequest`] / [`CorrectResponse`] |
//! | `UAI-DD-IF-004` CLI 命令映射 | 由 `uai-cli` 的 `CliCommandDispatcher` 承担 |
//! | CASE-126 字段级校验 | [`RequestSchemaValidator`] |
//! | CASE-128 1:1 路由 | [`RequestRouter`] / [`ROUTE_TABLE`] |
//!
//! ## 三条**刻意为之**的口径（偏离与取舍，诚实登记）
//!
//! ### 1. `run_id` 不是随机 UUID
//!
//! 规格写 `run_id: UUID`。但核心逻辑**禁用随机数**（`lib.rs` 设计原则），
//! 因此本模块产出的是**内容派生的确定性 UUID 形状标识**（8-4-4-4-12 十六进制），
//! 由 `asset_content_ref` ＋ 存储内序号经 FNV-1a 派生。
//! **它不是 UUID v4，不保证全局唯一性**，只在同一存储内唯一。
//! 相同资产重复提交会得到不同 `run_id`（序号递增），相同输入 + 相同序号则完全可复现。
//!
//! ### 2. 「未找到 run / hypothesis」复用 `UAI-E-1021`
//!
//! 目录的 50 码全集里**没有**「run 不存在」这类码。新增码会扩大目录全集，
//! 因此本模块把「`run_id` / `hypothesis_id` 指向不存在的实体」表达为
//! [`UaiError::JsonSchemaError`]（`field` = 字段名，`reason` = `"unknown run_id"` 等）——
//! 语义是「请求字段取值无法解析到已知实体」。
//! **已知局限**：这让「schema 不合法」与「引用完整性失败」共用一个码，
//! 只能靠 `field` + `reason` 区分。若后续需要独立码，应在目录新增并同步 §6.9。
//!
//! ### 3. 本模块**不**自带响应信封
//!
//! `ResponseSerializer`（§8.0 三段式 `{status, data, error}`）由 `uai-cli` 的
//! `ApiResponse` 承担并已有 27 条测试（单元 8 ＋ CLI 端到端 7 ＋ MOD-013 端到端 12）。本模块的公开方法一律返回
//! `Result<T, UaiError>`，**避免域层与 CLI 各有一套信封**。
//!
//! ## 受理语义（`Accepted` / `Rejected` / `Failed` 的分工）
//!
//! | 情形 | `submit` 的行为 | `SubmitResponse.status` | run 状态 |
//! |---|---|---|---|
//! | 请求字段不合法 | **硬错误** `UAI-E-1021`（不创建 run） | — | — |
//! | 文件不存在 / 读取失败 | **硬错误** `UAI-E-4001` / `UAI-E-4003`（CASE-129 友好提示） | — | — |
//! | `MeshInput::from_file` 格式探测失败 | **硬错误**（不创建 run） | — | — |
//! | 流水线判定资产内容不满足受理条件（空 mesh / 格式不支持） | 登记 run | **`Rejected`** + `reject_reason` | `Rejected` |
//! | 受理成功、流水线跑完 | 登记 run | `Accepted` | `Completed` |
//! | 受理成功、流水线失败（如全部候选编译失败） | 登记 run | `Accepted` | `Failed` + `reject_reason` |
//!
//! **失败细节一律由 `status` 查询**，`submit` 不因流水线失败而报错 ——
//! 否则「受理」与「执行」就混成一件事，调用方无法区分。
//!
//! ⚠️ **实现陷阱（已被测试钉住）**：`MeshInput::from_file` **只记录路径、不触碰文件系统**。
//! 因此「文件是否存在」必须由本模块**显式探测**；否则「文件不存在」会一路走到流水线，
//! 被误判成「已受理但执行失败」，CASE-129 的友好提示永远不会触发。
//! 回归防线见 `test_case_129_missing_file_is_hard_error_and_creates_no_run`。
//!
//! ## 确定性
//!
//! 存储内容与 `run_id` 均**确定性**派生；不使用时间、随机数或哈希迭代顺序。
//! 唯一的外部时间输入是 [`RunStore::correct`] 的 `now_unix` 参数 ——
//! 由**调用方**提供（与 `experience` 模块「`created_at_unix` 由调用方提供」同口径）。

#![allow(dead_code)]

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::confidence::Explanation;
use crate::error::{Result, UaiError};
use crate::experience::{fnv1a_64, CorrectionRecord, CorrectionTarget, ExperienceStore};
use crate::hypothesis::HypothesisOrigin;
use crate::mesh::MeshInput;
use crate::partition::StructuralPartGraph;
use crate::pipeline::{
    run_pipeline_with, PipelineConfig, PipelineOutput, PipelineProviders, StageRecord,
};
use crate::rig_types::DegradedMode;
use crate::validation::ValidationReport;

/// 修正记录缺物理分数时采用的中性先验
///
/// 与 `confidence` 模块「缺失分量取中性先验 0.5」同口径 —— **不得**用 `0.0`
/// 冒充「物理验证失败」，也不得用 `1.0` 冒充「已验证」。
pub const NEUTRAL_PHYSICS_PRIOR: f32 = 0.5;

/// run 存储的文件名（相对存储根目录）
const RUNS_FILE: &str = "runs.json";

// ============================================================================
// §8.1 资产提交（UAI-DD-IF-001）
// ============================================================================

/// 资产类型（MVP 仅 `StaticMesh`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetType {
    /// 静态网格
    StaticMesh,
}

impl AssetType {
    /// 解析 CLI 字符串（`static_mesh` / `static-mesh`）
    ///
    /// 返回 `None` 表示取值不在 MVP 支持范围 —— 由
    /// [`RequestSchemaValidator`] 转成 `UAI-E-1021`。
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "static_mesh" | "static-mesh" => Some(Self::StaticMesh),
            _ => None,
        }
    }

    /// 规范字面量
    pub fn as_str(self) -> &'static str {
        "static_mesh"
    }
}

/// 处理选项（`UAI-DD-IF-001` 的 `processing_options`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProcessingOptions {
    /// 跳过可选校验
    pub skip_optional_validations: bool,
}

/// 资产提交请求（`UAI-DD-IF-001`）
///
/// `asset_type` 刻意为 `Option` —— 规格要求它是**必须**字段，
/// 用 `Option` 才能让校验器报出 `field = "asset_type", reason = "required"`
/// （CASE-126 的字面期望），而不是把它做成"永远存在"从而无法表达缺失。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubmitRequest {
    /// 资产内容引用（MVP：本地文件路径）
    pub asset_content_ref: String,
    /// 资产类型（**必须**；`None` = 未提供）
    pub asset_type: Option<AssetType>,
    /// 处理选项（可选）
    pub processing_options: Option<ProcessingOptions>,
}

/// 受理状态（`UAI-DD-IF-001` 响应）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmitStatus {
    /// 已受理
    Accepted,
    /// 已拒绝（资产内容不满足受理条件）
    Rejected,
}

/// 资产提交响应（`UAI-DD-IF-001`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubmitResponse {
    /// run 标识（**确定性**派生，非随机 UUID —— 见模块文档 §1）
    pub run_id: String,
    /// 受理状态
    pub status: SubmitStatus,
    /// 拒绝原因（`Rejected` 时有值）
    pub reject_reason: Option<String>,
}

// ============================================================================
// §8.2 结果查询（UAI-DD-IF-002）
// ============================================================================

/// 结果查询请求（`UAI-DD-IF-002`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusRequest {
    /// run 标识
    pub run_id: String,
}

/// run 生命周期状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    /// 已受理、尚未执行完（本 MVP 同步执行，故不会长期停留在此态）
    Accepted,
    /// 执行完成
    Completed,
    /// 受理后执行失败
    Failed,
    /// 受理前被拒绝
    Rejected,
}

/// 假设摘要（`UAI-DD-IF-002` 的 `hypotheses`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HypothesisSummary {
    /// 假设 ID
    pub id: String,
    /// 来源
    pub origin: HypothesisOrigin,
    /// 自报置信度
    pub confidence: f32,
    /// 是否为主假设
    pub is_primary: bool,
    /// 排序名次
    pub rank: Option<u32>,
    /// 触发该假设的规则引用（`AC-03` 的 `triggering_rules` 引用）
    ///
    /// 2026-12-23 第 28 轮新增：在此之前 `HypothesisSummary` **丢弃**了
    /// `Hypothesis::source_rule_refs` ⇒ `status` / `result --json` 的消费方
    /// 看不到任何规则引用，`AC-03` 的「evidence 列表（含 `triggering_rules` 引用）」
    /// 在输出面**不可验证**。本字段把它补回输出契约。
    pub source_rule_refs: Vec<String>,
}

/// 处理运行视图（`UAI-DD-DATA §3.7` `ProcessingRun`）
///
/// 记录一次 run 的状态、阶段执行轨迹与降级标志，供事后追溯
/// （`UAI-POC-EXIT-006` / `UAI-DD-NFR-003`）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessingRunRecord {
    /// run 标识
    pub run_id: String,
    /// 资产内容引用
    pub asset_ref: String,
    /// run 状态
    pub status: RunState,
    /// 阶段执行轨迹（模块 1-10 各一条；未执行时为空）
    pub stage_timeline: Vec<StageRecord>,
    /// 降级模式标志
    pub degraded_mode_flags: Vec<String>,
    /// schema 版本
    pub schema_version: String,
}

/// 结果查询响应（`UAI-DD-IF-002`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusResponse {
    /// run 标识
    pub run_id: String,
    /// run 状态
    pub status: RunState,
    /// 结构分区图（未执行成功时为 `None`）
    pub structural_part_graph: Option<StructuralPartGraph>,
    /// 假设摘要
    pub hypotheses: Vec<HypothesisSummary>,
    /// 物理验证报告
    pub validation_reports: Vec<ValidationReport>,
    /// 置信度与解释
    pub confidence_data: Option<Explanation>,
    /// 降级模式标志（字符串形态，便于直接序列化给调用方）
    pub degraded_mode_flags: Vec<String>,
    /// 拒绝 / 失败原因
    pub reject_reason: Option<String>,
    /// 处理运行记录（含 `stage_timeline` 阶段执行轨迹）
    pub processing_run: ProcessingRunRecord,
    /// 关节候选（含**联合置信度**与**联合证据**，`UAI-FR-TOP-006`）
    ///
    /// 2026-12-23 第 28 轮新增：`AC-03` 要求「每个 Joint Candidate 携带
    /// confidence / evidence / alternative」。在此之前关节候选**只**是
    /// 管线内的局部变量 ⇒ `submit` / `status` / `result` 的消费方
    /// **完全看不到**关节候选，无法按候选粒度审计
    /// 「瓶颈证据不得单独判定关节」这一 ★强约束。
    pub joint_candidates: Vec<crate::joint::JointHypothesis>,
}

// ============================================================================
// §8.3 人工修正提交（UAI-DD-IF-003）
// ============================================================================

/// 人工修正提交请求（`UAI-DD-IF-003`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorrectRequest {
    /// 被修正的假设 ID
    pub hypothesis_id: String,
    /// 修正值（不得为空）
    pub corrected_value: String,
    /// 结构化原因标签（`accepted = true` 时至少要有一个非空标签）
    pub reason_tags: Vec<String>,
    /// 自由文本原因（可选）
    pub reason_text: Option<String>,
    /// 该修正是否作为**成功案例**参与规律挖掘统计
    pub accepted: bool,
    /// 是否标记为**最终采纳**
    pub final_accepted: bool,
    /// 提交者标识（入库前脱敏）
    pub corrected_by: Option<String>,
}

/// 人工修正提交响应（`UAI-DD-IF-003`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorrectResponse {
    /// 修正记录 ID
    pub correction_id: String,
    /// 回显：该修正是否作为成功案例参与统计
    pub accepted: bool,
}

// ============================================================================
// CASE-126 字段级校验
// ============================================================================

/// 请求字段级校验器（`UAI-DD-MOD-013` / CASE-126）
///
/// **契约**：校验失败**不进入任何内部模块**，直接返回
/// [`UaiError::JsonSchemaError`]（`UAI-E-1021`），携带 `field` 与 `reason`。
pub struct RequestSchemaValidator;

impl RequestSchemaValidator {
    /// 构造字段级校验错误
    fn reject(field: &str, reason: &str) -> UaiError {
        UaiError::JsonSchemaError {
            field: field.to_string(),
            reason: reason.to_string(),
        }
    }

    /// 校验资产提交请求
    ///
    /// # Errors
    /// `asset_content_ref` 为空或 `asset_type` 缺失时返回 `UAI-E-1021`。
    pub fn validate_submit(request: &SubmitRequest) -> Result<()> {
        if request.asset_content_ref.trim().is_empty() {
            return Err(Self::reject("asset_content_ref", "required"));
        }
        if request.asset_type.is_none() {
            return Err(Self::reject("asset_type", "required"));
        }
        Ok(())
    }

    /// 校验结果查询请求
    ///
    /// # Errors
    /// `run_id` 为空时返回 `UAI-E-1021`。
    pub fn validate_status(request: &StatusRequest) -> Result<()> {
        if request.run_id.trim().is_empty() {
            return Err(Self::reject("run_id", "required"));
        }
        Ok(())
    }

    /// 校验人工修正请求
    ///
    /// # Errors
    /// `hypothesis_id` / `corrected_value` 为空时返回 `UAI-E-1021`。
    pub fn validate_correct(request: &CorrectRequest) -> Result<()> {
        if request.hypothesis_id.trim().is_empty() {
            return Err(Self::reject("hypothesis_id", "required"));
        }
        if request.corrected_value.trim().is_empty() {
            return Err(Self::reject("corrected_value", "required"));
        }
        Ok(())
    }
}

// ============================================================================
// CASE-128 1:1 路由
// ============================================================================

/// 对外 API 标识（`UAI-API-001~004`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ApiId {
    /// `UAI-API-001` 资产提交
    AssetSubmit,
    /// `UAI-API-002` 结果查询
    ResultQuery,
    /// `UAI-API-003` 人工修正提交
    CorrectionSubmit,
    /// `UAI-API-004` CLI 命令映射
    CliCommandMapping,
}

impl ApiId {
    /// 需求侧编号
    pub fn requirement_id(self) -> &'static str {
        match self {
            Self::AssetSubmit => "UAI-API-001",
            Self::ResultQuery => "UAI-API-002",
            Self::CorrectionSubmit => "UAI-API-003",
            Self::CliCommandMapping => "UAI-API-004",
        }
    }
}

/// 内部模块（路由目标）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum InternalModule {
    /// `UAI-BD-FUNC-001` 几何特征抽取 / Ingestion
    Func001Ingestion,
    /// `UAI-BD-FUNC-008` 置信度与解释汇总（结果查询的数据来源）
    Func008Confidence,
    /// `UAI-BD-FUNC-009` 人工修正录入
    Func009CorrectionIntake,
    /// `UAI-DD-MOD-013` `CliCommandDispatcher`
    Mod013CliDispatcher,
}

impl InternalModule {
    /// 设计侧编号
    pub fn design_id(self) -> &'static str {
        match self {
            Self::Func001Ingestion => "UAI-BD-FUNC-001",
            Self::Func008Confidence => "UAI-BD-FUNC-008",
            Self::Func009CorrectionIntake => "UAI-BD-FUNC-009",
            Self::Mod013CliDispatcher => "UAI-DD-MOD-013",
        }
    }
}

/// 路由映射表（**静态、1:1**，CASE-128 要求「路由映射表静态可验证」）
pub const ROUTE_TABLE: [(ApiId, InternalModule); 4] = [
    (ApiId::AssetSubmit, InternalModule::Func001Ingestion),
    (ApiId::ResultQuery, InternalModule::Func008Confidence),
    (
        ApiId::CorrectionSubmit,
        InternalModule::Func009CorrectionIntake,
    ),
    (
        ApiId::CliCommandMapping,
        InternalModule::Mod013CliDispatcher,
    ),
];

/// 请求路由器（`UAI-DD-MOD-013`）
///
/// **不含任何业务逻辑** —— 只做 API 标识到内部模块的查表。
pub struct RequestRouter;

impl RequestRouter {
    /// 查表路由
    pub fn route(api: ApiId) -> InternalModule {
        ROUTE_TABLE.iter().find(|(id, _)| *id == api).map_or_else(
            || unreachable!("ROUTE_TABLE must cover every ApiId variant"),
            |(_, module)| *module,
        )
    }

    /// 完整映射表（供测试与文档核对）
    pub fn table() -> &'static [(ApiId, InternalModule); 4] {
        &ROUTE_TABLE
    }
}

// ============================================================================
// run 存储
// ============================================================================

/// 单条 run 记录
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunRecord {
    /// run 标识
    pub run_id: String,
    /// 存储内序号（从 `1` 开始递增，参与 `run_id` 派生）
    pub seq: u64,
    /// 资产内容引用
    pub asset_content_ref: String,
    /// 资产类型
    pub asset_type: AssetType,
    /// run 状态
    pub state: RunState,
    /// 拒绝 / 失败原因
    pub reject_reason: Option<String>,
    /// 流水线产物（未跑成功时为 `None`）
    pub output: Option<PipelineOutput>,
}

/// 存储文件内容
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct StoreFile {
    /// 全部 run（按 `seq` 升序）
    runs: Vec<RunRecord>,
    /// 修正记录存储
    experience: ExperienceStore,
}

/// 确定性 `run_id`（UUID 形状，内容派生）
///
/// **不是随机 UUID v4**：核心逻辑禁随机数，故由 `asset_content_ref` ＋ `seq`
/// 经两次 FNV-1a 派生 32 位十六进制，再按 `8-4-4-4-12` 排版。
fn deterministic_run_id(asset_content_ref: &str, seq: u64) -> String {
    let forward = fnv1a_64(format!("{asset_content_ref}\u{0}{seq}").as_bytes());
    let backward = fnv1a_64(format!("{seq}\u{0}{asset_content_ref}").as_bytes());
    let hex = format!("{forward:016x}{backward:016x}");
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// 把 IO / 序列化失败包装成 `UaiError::FileReadError`
fn io_failure(path: &Path, message: impl Into<String>) -> UaiError {
    UaiError::FileReadError {
        path: path.display().to_string(),
        source: io::Error::new(io::ErrorKind::InvalidData, message.into()),
    }
}

/// run 存储（文件持久化）
///
/// `submit` / `status` / `correct` 是**三条独立 CLI 调用**，因此状态必须落盘。
/// 存储根目录下的 `runs.json` 同时保存 run 记录与修正记录。
#[derive(Debug, Clone, PartialEq)]
pub struct RunStore {
    root: PathBuf,
    state: StoreFile,
}

impl RunStore {
    /// 打开（不存在则新建）存储
    ///
    /// # Errors
    /// 存储文件存在但无法读取 / 反序列化时返回 `UAI-E-4003`。
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        let path = root.join(RUNS_FILE);
        let state = if path.exists() {
            let text = std::fs::read_to_string(&path)?;
            serde_json::from_str::<StoreFile>(&text)
                .map_err(|e| io_failure(&path, format!("corrupt store file: {e}")))?
        } else {
            StoreFile::default()
        };
        Ok(Self { root, state })
    }

    /// 存储根目录
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 全部 run（按 `seq` 升序）
    pub fn runs(&self) -> &[RunRecord] {
        &self.state.runs
    }

    /// 修正记录存储
    pub fn experience(&self) -> &ExperienceStore {
        &self.state.experience
    }

    /// 落盘
    ///
    /// # Errors
    /// 目录无法创建或文件无法写入时返回 `UAI-E-4003`。
    pub fn flush(&self) -> Result<()> {
        std::fs::create_dir_all(&self.root)?;
        let path = self.root.join(RUNS_FILE);
        let text = serde_json::to_string_pretty(&self.state)
            .map_err(|e| io_failure(&path, format!("store serialization failed: {e}")))?;
        std::fs::write(&path, text)?;
        Ok(())
    }

    /// 资产提交（`UAI-DD-IF-001`）
    ///
    /// 先做字段级校验（CASE-126：**不合法则不进入内部模块**），再受理并**同步**执行流水线。
    /// 受理 / 拒绝 / 失败的分工见模块文档「受理语义」表。
    ///
    /// # Errors
    /// - 字段不合法 ⇒ `UAI-E-1021`
    /// - 文件不存在 / 读取失败 ⇒ `UAI-E-4001` / `UAI-E-4003`（CASE-129 友好提示）
    pub fn submit(
        &mut self,
        request: &SubmitRequest,
        providers: &PipelineProviders<'_>,
    ) -> Result<SubmitResponse> {
        RequestSchemaValidator::validate_submit(request)?;

        // 资产必须可读 —— 否则是**硬错误**（CASE-129 要求友好提示，而非"已拒绝"）。
        //
        // 注意：`MeshInput::from_file` 只记录路径、**不触碰文件系统**，
        // 因此必须显式探测；否则"文件不存在"会一路走到流水线，
        // 被误判成"已受理但执行失败"，CASE-129 的友好提示就永远不会触发。
        match std::fs::metadata(&request.asset_content_ref) {
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(UaiError::FileNotFound {
                    path: request.asset_content_ref.clone(),
                });
            }
            Err(e) => return Err(UaiError::from(e)),
        }

        let input = MeshInput::from_file(&request.asset_content_ref)?;
        let asset_type = request
            .asset_type
            .ok_or_else(|| UaiError::JsonSchemaError {
                field: "asset_type".to_string(),
                reason: "required".to_string(),
            })?;

        let seq = u64::try_from(self.state.runs.len()).unwrap_or(u64::MAX) + 1;
        let run_id = deterministic_run_id(&request.asset_content_ref, seq);

        let (state, reject_reason, output, submit_status) =
            match run_pipeline_with(&input, &PipelineConfig::default(), providers) {
                Ok(out) => (RunState::Completed, None, Some(out), SubmitStatus::Accepted),
                Err(err) => {
                    // 资产**内容**不满足受理条件 ⇒ Rejected；流水线内部失败 ⇒ Accepted + Failed
                    let rejected = matches!(
                        err,
                        UaiError::EmptyMesh { .. } | UaiError::InvalidMeshFormat { .. }
                    );
                    (
                        if rejected {
                            RunState::Rejected
                        } else {
                            RunState::Failed
                        },
                        Some(err.to_string()),
                        None,
                        if rejected {
                            SubmitStatus::Rejected
                        } else {
                            SubmitStatus::Accepted
                        },
                    )
                }
            };

        self.state.runs.push(RunRecord {
            run_id: run_id.clone(),
            seq,
            asset_content_ref: request.asset_content_ref.clone(),
            asset_type,
            state,
            reject_reason: reject_reason.clone(),
            output,
        });
        self.flush()?;

        Ok(SubmitResponse {
            run_id,
            status: submit_status,
            reject_reason,
        })
    }

    /// 批量提交（CASE-124）
    ///
    /// 逐条调用 [`RunStore::submit`]，**不因单条失败而中断** —— 每条各自返回
    /// `Result`，调用方据此判断。顺序执行（规格允许「顺序或并行由实现决定」）。
    ///
    /// # Errors
    /// 本方法自身不返回错误；每条请求的成败在返回的 `Vec` 里。
    pub fn batch_submit(
        &mut self,
        requests: &[SubmitRequest],
        providers: &PipelineProviders<'_>,
    ) -> Vec<Result<SubmitResponse>> {
        requests
            .iter()
            .map(|request| self.submit(request, providers))
            .collect()
    }

    /// 结果查询（`UAI-DD-IF-002`）
    ///
    /// # Errors
    /// - `run_id` 为空 ⇒ `UAI-E-1021`（`reason = "required"`）
    /// - `run_id` 未知 ⇒ `UAI-E-1021`（`reason = "unknown run_id"`，见模块文档 §2）
    pub fn status(&self, request: &StatusRequest) -> Result<StatusResponse> {
        RequestSchemaValidator::validate_status(request)?;

        let record = self
            .state
            .runs
            .iter()
            .find(|r| r.run_id == request.run_id)
            .ok_or_else(|| UaiError::JsonSchemaError {
                field: "run_id".to_string(),
                reason: "unknown run_id".to_string(),
            })?;

        let (
            part_graph,
            hypotheses,
            validations,
            confidence,
            degraded,
            stage_timeline,
            joint_candidates,
        ) = match &record.output {
            Some(out) => (
                Some(out.part_graph.clone()),
                out.hypotheses
                    .iter()
                    .map(|h| HypothesisSummary {
                        id: h.id.clone(),
                        origin: h.origin,
                        confidence: h.confidence,
                        is_primary: h.is_primary,
                        rank: h.rank,
                        source_rule_refs: h.source_rule_refs.clone(),
                    })
                    .collect(),
                out.validations.clone(),
                Some(out.confidence.clone()),
                out.degraded_modes
                    .iter()
                    .map(|m| m.as_str().to_string())
                    .collect(),
                out.stage_timeline.clone(),
                out.joint_candidates.clone(),
            ),
            None => (
                None,
                Vec::new(),
                Vec::new(),
                None,
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ),
        };

        Ok(StatusResponse {
            run_id: record.run_id.clone(),
            status: record.state,
            structural_part_graph: part_graph,
            hypotheses,
            validation_reports: validations,
            confidence_data: confidence,
            processing_run: ProcessingRunRecord {
                run_id: record.run_id.clone(),
                asset_ref: record.asset_content_ref.clone(),
                status: record.state,
                stage_timeline: stage_timeline.clone(),
                degraded_mode_flags: degraded.clone(),
                schema_version: crate::experience::SCHEMA_VERSION.to_string(),
            },
            degraded_mode_flags: degraded,
            reject_reason: record.reject_reason.clone(),
            joint_candidates,
        })
    }

    /// 人工修正提交（`UAI-DD-IF-003`）
    ///
    /// `now_unix` 由**调用方**提供（核心逻辑禁时间源）。
    /// 修正记录的 `physics_score` 取该假设的验证报告分数；物理未参与时取
    /// [`NEUTRAL_PHYSICS_PRIOR`]（中性先验，**不得**冒充已验证或已失败）。
    ///
    /// # Errors
    /// - 字段不合法 ⇒ `UAI-E-1021`
    /// - `hypothesis_id` 在任何 run 中都不存在 ⇒ `UAI-E-1021`（`reason = "unknown hypothesis_id"`）
    /// - 记录不满足 `experience` 录入口径 ⇒ `UAI-E-7001`
    pub fn correct(&mut self, request: &CorrectRequest, now_unix: u64) -> Result<CorrectResponse> {
        RequestSchemaValidator::validate_correct(request)?;

        // 定位假设：必须在某个已完成 run 的产物里存在
        let mut found: Option<(String, Option<f32>)> = None;
        for record in &self.state.runs {
            let Some(out) = &record.output else { continue };
            if let Some(h) = out
                .hypotheses
                .iter()
                .find(|h| h.id == request.hypothesis_id)
            {
                let physics = out
                    .validations
                    .iter()
                    .find(|v| v.hypothesis_id == h.id)
                    .and_then(ValidationReport::physics_score);
                found = Some((h.dsl.clone(), physics));
                break;
            }
        }
        let (original_snapshot, physics_score) =
            found.ok_or_else(|| UaiError::JsonSchemaError {
                field: "hypothesis_id".to_string(),
                reason: "unknown hypothesis_id".to_string(),
            })?;

        let hypothesis_id = request.hypothesis_id.clone();
        let corrected = CorrectionRecord {
            id: 0,
            target_kind: CorrectionTarget::JointCandidate,
            target_id: hypothesis_id.clone(),
            original_snapshot,
            corrected_value: request.corrected_value.clone(),
            reason_tags: request.reason_tags.clone(),
            reason_text: request.reason_text.clone(),
            physics_score: physics_score.unwrap_or(NEUTRAL_PHYSICS_PRIOR),
            accepted: request.accepted,
            final_accepted: request.final_accepted,
            corrected_by: request.corrected_by.clone(),
            condition_signature: String::new(),
            schema_version: crate::experience::SCHEMA_VERSION.to_string(),
            created_at_unix: now_unix,
        };

        let id = self
            .state
            .experience
            .submit_correction(corrected, |kind, target| {
                // 目标存在性：必须是某个 run 产物里的关节候选假设
                if kind != CorrectionTarget::JointCandidate {
                    return false;
                }
                self.state.runs.iter().any(|record| {
                    record
                        .output
                        .as_ref()
                        .is_some_and(|out| out.hypotheses.iter().any(|h| h.id == target))
                })
            })?;
        self.flush()?;

        Ok(CorrectResponse {
            correction_id: format!("cor_{id}"),
            accepted: request.accepted,
        })
    }
}

/// 降级模式字符串形态的便捷再导出（供 CLI 直接使用）
pub fn degraded_flag_strings(modes: &[DegradedMode]) -> Vec<String> {
    modes.iter().map(|m| m.as_str().to_string()).collect()
}

#[cfg(test)]
mod tests {
    //! MOD-013 域层测试（CASE-121~124 / 126 / 128 / 129）。
    //!
    //! 断言刻意指向**只有正确实现才说得出口**的那句话，避免恒真断言
    //! （第 7 轮 M7 / M8 / V-M2 与第 8 轮 M-CLI-3 的教训）。

    use super::*;
    use std::path::PathBuf;

    /// 夹具路径（**不依赖 CWD**）
    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    /// 每个测试用**独立且确定**的存储目录（并行安全，无随机数）
    fn store_for(test_name: &str) -> RunStore {
        let root = std::env::temp_dir().join("uai-api-tests").join(test_name);
        let _ = std::fs::remove_dir_all(&root);
        RunStore::open(root).expect("store must open")
    }

    fn cube_request() -> SubmitRequest {
        SubmitRequest {
            asset_content_ref: fixture("cube.obj").display().to_string(),
            asset_type: Some(AssetType::StaticMesh),
            processing_options: None,
        }
    }

    // ------------------------------------------------------------------
    // CASE-126 字段级校验
    // ------------------------------------------------------------------

    /// 缺失必须字段 ⇒ `UAI-E-1021`，且 `field` / `reason` 必须**精确**指向该字段。
    #[test]
    fn test_case_126_missing_asset_type_is_field_level_rejected() {
        let request = SubmitRequest {
            asset_content_ref: "x.obj".to_string(),
            asset_type: None,
            processing_options: None,
        };
        let err = RequestSchemaValidator::validate_submit(&request)
            .expect_err("missing asset_type must be rejected");
        assert_eq!(err.code(), "UAI-E-1021");
        match err {
            UaiError::JsonSchemaError { field, reason } => {
                assert_eq!(field, "asset_type");
                assert_eq!(reason, "required");
            }
            other => panic!("must be JsonSchemaError, got {other:?}"),
        }
    }

    /// 空 `asset_content_ref` 同样必须被字段级拒绝（**不是**等到读文件才失败）。
    #[test]
    fn test_case_126_blank_asset_content_ref_is_rejected_before_io() {
        let request = SubmitRequest {
            asset_content_ref: "   ".to_string(),
            asset_type: Some(AssetType::StaticMesh),
            processing_options: None,
        };
        let err = RequestSchemaValidator::validate_submit(&request)
            .expect_err("blank ref must be rejected");
        match err {
            UaiError::JsonSchemaError { field, reason } => {
                assert_eq!(field, "asset_content_ref");
                assert_eq!(reason, "required");
            }
            other => panic!("must be JsonSchemaError, got {other:?}"),
        }
    }

    /// 校验失败**不得创建 run**（CASE-126「不进入内部模块」）。
    #[test]
    fn test_case_126_invalid_request_creates_no_run() {
        let mut store = store_for("case126_no_run");
        let bad = SubmitRequest {
            asset_content_ref: "x.obj".to_string(),
            asset_type: None,
            processing_options: None,
        };
        let err = store
            .submit(&bad, &PipelineProviders::default())
            .expect_err("must be rejected");
        assert_eq!(err.code(), "UAI-E-1021");
        assert!(
            store.runs().is_empty(),
            "a schema-invalid request must not create a run"
        );
    }

    /// `correct` 的两个必须字段各自都要能被字段级拒绝。
    #[test]
    fn test_case_126_correct_request_required_fields() {
        let blank_hypothesis = CorrectRequest {
            hypothesis_id: " ".to_string(),
            corrected_value: "v".to_string(),
            reason_tags: vec![],
            reason_text: None,
            accepted: false,
            final_accepted: false,
            corrected_by: None,
        };
        match RequestSchemaValidator::validate_correct(&blank_hypothesis) {
            Err(UaiError::JsonSchemaError { field, reason }) => {
                assert_eq!(field, "hypothesis_id");
                assert_eq!(reason, "required");
            }
            other => panic!("must reject blank hypothesis_id, got {other:?}"),
        }

        let blank_value = CorrectRequest {
            hypothesis_id: "h1".to_string(),
            corrected_value: "  ".to_string(),
            reason_tags: vec![],
            reason_text: None,
            accepted: false,
            final_accepted: false,
            corrected_by: None,
        };
        match RequestSchemaValidator::validate_correct(&blank_value) {
            Err(UaiError::JsonSchemaError { field, reason }) => {
                assert_eq!(field, "corrected_value");
                assert_eq!(reason, "required");
            }
            other => panic!("must reject blank corrected_value, got {other:?}"),
        }
    }

    // ------------------------------------------------------------------
    // CASE-128 1:1 路由
    // ------------------------------------------------------------------

    /// 路由表必须**静态 1:1**：每个 API 恰好出现一次，每个内部模块恰好出现一次。
    #[test]
    fn test_case_128_route_table_is_one_to_one() {
        let table = RequestRouter::table();
        assert_eq!(table.len(), 4);

        let mut apis: Vec<ApiId> = table.iter().map(|(api, _)| *api).collect();
        apis.sort_unstable();
        apis.dedup();
        assert_eq!(apis.len(), 4, "every ApiId must appear exactly once");

        let mut modules: Vec<InternalModule> = table.iter().map(|(_, m)| *m).collect();
        modules.sort_unstable();
        modules.dedup();
        assert_eq!(
            modules.len(),
            4,
            "every InternalModule must appear exactly once (no two APIs share a target)"
        );
    }

    /// CASE-128 字面要求：`UAI-API-001`（submit）路由到 `UAI-BD-FUNC-001`（Ingestion）。
    #[test]
    fn test_case_128_submit_routes_to_ingestion() {
        assert_eq!(ApiId::AssetSubmit.requirement_id(), "UAI-API-001");
        let target = RequestRouter::route(ApiId::AssetSubmit);
        assert_eq!(target, InternalModule::Func001Ingestion);
        assert_eq!(target.design_id(), "UAI-BD-FUNC-001");
    }

    /// 每个 API 都必须能路由（表必须覆盖全集）。
    #[test]
    fn test_case_128_every_api_resolves() {
        for api in [
            ApiId::AssetSubmit,
            ApiId::ResultQuery,
            ApiId::CorrectionSubmit,
            ApiId::CliCommandMapping,
        ] {
            let target = RequestRouter::route(api);
            assert!(
                !target.design_id().is_empty(),
                "{api:?} must resolve to a design id"
            );
        }
    }

    // ------------------------------------------------------------------
    // CASE-121 submit
    // ------------------------------------------------------------------

    /// CASE-121：合法请求 ⇒ `run_id` ＋ `status = Accepted`。
    #[test]
    fn test_case_121_submit_returns_run_id_and_accepted() {
        let mut store = store_for("case121_submit");
        let response = store
            .submit(&cube_request(), &PipelineProviders::default())
            .expect("submit must succeed");

        assert_eq!(response.status, SubmitStatus::Accepted);
        assert!(response.reject_reason.is_none());
        assert!(!response.run_id.is_empty(), "submit must return a run_id");
        // run 必须真的落库
        assert_eq!(store.runs().len(), 1);
        assert_eq!(store.runs()[0].run_id, response.run_id);
    }

    /// `run_id` 必须是**确定性**的：同资产 + 同序号 ⇒ 同 ID（不是随机 UUID）。
    #[test]
    fn test_run_id_is_deterministic_not_random() {
        let a = deterministic_run_id("tests/fixtures/cube.obj", 1);
        let b = deterministic_run_id("tests/fixtures/cube.obj", 1);
        assert_eq!(a, b, "same input + same seq must yield the same run_id");
        // UUID 形状 8-4-4-4-12
        let parts: Vec<&str> = a.split('-').collect();
        assert_eq!(parts.len(), 5, "run_id must be UUID-shaped: {a}");
        assert_eq!(
            parts.iter().map(|p| p.len()).collect::<Vec<_>>(),
            vec![8, 4, 4, 4, 12],
            "run_id must be 8-4-4-4-12: {a}"
        );
        // 不同序号必须不同（否则同资产重复提交会撞 ID）
        assert_ne!(a, deterministic_run_id("tests/fixtures/cube.obj", 2));
    }

    /// CASE-129：文件不存在 ⇒ **硬错误**（友好提示由 CLI 负责），且不创建 run。
    #[test]
    fn test_case_129_missing_file_is_hard_error_and_creates_no_run() {
        let mut store = store_for("case129_missing");
        let request = SubmitRequest {
            asset_content_ref: fixture("definitely_absent.obj").display().to_string(),
            asset_type: Some(AssetType::StaticMesh),
            processing_options: None,
        };
        let err = store
            .submit(&request, &PipelineProviders::default())
            .expect_err("missing file must be a hard error");
        assert_eq!(err.code(), "UAI-E-4001");
        assert!(
            store.runs().is_empty(),
            "a hard error must not leave a run behind"
        );
    }

    // ------------------------------------------------------------------
    // CASE-122 status
    // ------------------------------------------------------------------

    /// CASE-122：`status` 必须返回规格列出的全部字段（成功 run）。
    #[test]
    fn test_case_122_status_returns_all_spec_fields() {
        let mut store = store_for("case122_status");
        let submitted = store
            .submit(&cube_request(), &PipelineProviders::default())
            .expect("submit must succeed");

        let response = store
            .status(&StatusRequest {
                run_id: submitted.run_id.clone(),
            })
            .expect("status must succeed");

        assert_eq!(response.run_id, submitted.run_id);
        assert_eq!(response.status, RunState::Completed);
        assert!(
            response.structural_part_graph.is_some(),
            "structural_part_graph must be present"
        );
        assert!(
            !response.hypotheses.is_empty(),
            "hypotheses summary must be present"
        );
        assert!(
            !response.validation_reports.is_empty(),
            "validation_reports must be present"
        );
        assert!(
            response.confidence_data.is_some(),
            "confidence_data must be present"
        );
        // 无 Provider ⇒ 必须如实标出降级（不得伪装成正常结果）
        let expected: Vec<String> = vec![
            DegradedMode::LlmDegraded.as_str().to_string(),
            DegradedMode::PhysicsSkipped.as_str().to_string(),
        ];
        for flag in &expected {
            assert!(
                response.degraded_mode_flags.contains(flag),
                "no provider ⇒ must flag {flag}, got {:?}",
                response.degraded_mode_flags
            );
        }
    }

    /// 未知 `run_id` ⇒ `UAI-E-1021` + `reason = "unknown run_id"`。
    #[test]
    fn test_status_unknown_run_id_is_rejected() {
        let store = store_for("status_unknown");
        let err = store
            .status(&StatusRequest {
                run_id: "no-such-run".to_string(),
            })
            .expect_err("unknown run_id must be rejected");
        assert_eq!(err.code(), "UAI-E-1021");
        match err {
            UaiError::JsonSchemaError { field, reason } => {
                assert_eq!(field, "run_id");
                assert_eq!(reason, "unknown run_id");
            }
            other => panic!("must be JsonSchemaError, got {other:?}"),
        }
    }

    /// 空 `run_id` 必须在**查库之前**被字段级拒绝。
    #[test]
    fn test_status_blank_run_id_is_rejected_by_validator() {
        let store = store_for("status_blank");
        let err = store
            .status(&StatusRequest {
                run_id: "  ".to_string(),
            })
            .expect_err("blank run_id must be rejected");
        match err {
            UaiError::JsonSchemaError { field, reason } => {
                assert_eq!(field, "run_id");
                assert_eq!(reason, "required");
            }
            other => panic!("must be JsonSchemaError, got {other:?}"),
        }
    }

    // ------------------------------------------------------------------
    // CASE-123 correct
    // ------------------------------------------------------------------

    /// CASE-123：修正必须落库并返回 `correction_id`，且 `accepted` 如实回显。
    #[test]
    fn test_case_123_correct_stores_record_and_returns_correction_id() {
        let mut store = store_for("case123_correct");
        let submitted = store
            .submit(&cube_request(), &PipelineProviders::default())
            .expect("submit must succeed");
        let status = store
            .status(&StatusRequest {
                run_id: submitted.run_id.clone(),
            })
            .expect("status must succeed");
        let hypothesis_id = status.hypotheses[0].id.clone();

        let response = store
            .correct(
                &CorrectRequest {
                    hypothesis_id: hypothesis_id.clone(),
                    corrected_value: "REVOLUTE axis=(0,0,1)".to_string(),
                    reason_tags: vec!["wrong_axis".to_string()],
                    reason_text: Some("axis was inverted".to_string()),
                    accepted: true,
                    final_accepted: true,
                    corrected_by: Some("artist@example.com".to_string()),
                },
                1_700_000_000,
            )
            .expect("correct must succeed");

        assert!(
            response.correction_id.starts_with("cor_"),
            "correction_id must be prefixed, got {}",
            response.correction_id
        );
        assert!(response.accepted, "accepted must be echoed back");

        // 记录必须真的落库，且提交者已脱敏（明文邮箱永不落库）
        assert_eq!(store.experience().len(), 1);
        let record = &store.experience().records()[0];
        assert_eq!(record.target_id, hypothesis_id);
        assert!(
            !record
                .corrected_by
                .as_deref()
                .unwrap_or_default()
                .contains('@'),
            "corrected_by must be masked, got {:?}",
            record.corrected_by
        );
        assert_eq!(record.created_at_unix, 1_700_000_000);
    }

    /// 未知 `hypothesis_id` ⇒ `UAI-E-1021` + `reason = "unknown hypothesis_id"`。
    #[test]
    fn test_correct_unknown_hypothesis_is_rejected() {
        let mut store = store_for("correct_unknown");
        store
            .submit(&cube_request(), &PipelineProviders::default())
            .expect("submit must succeed");

        let err = store
            .correct(
                &CorrectRequest {
                    hypothesis_id: "no-such-hypothesis".to_string(),
                    corrected_value: "v".to_string(),
                    reason_tags: vec![],
                    reason_text: None,
                    accepted: false,
                    final_accepted: false,
                    corrected_by: None,
                },
                1_700_000_000,
            )
            .expect_err("unknown hypothesis must be rejected");
        assert_eq!(err.code(), "UAI-E-1021");
        match err {
            UaiError::JsonSchemaError { field, reason } => {
                assert_eq!(field, "hypothesis_id");
                assert_eq!(reason, "unknown hypothesis_id");
            }
            other => panic!("must be JsonSchemaError, got {other:?}"),
        }
        assert!(
            store.experience().is_empty(),
            "a rejected correction must not be stored"
        );
    }

    /// `accepted = true` 但无有效 reason tag ⇒ `UAI-E-7001`（experience 录入口径）。
    #[test]
    fn test_correct_accepted_without_reason_tag_is_rejected_by_experience() {
        let mut store = store_for("correct_no_tag");
        let submitted = store
            .submit(&cube_request(), &PipelineProviders::default())
            .expect("submit must succeed");
        let status = store
            .status(&StatusRequest {
                run_id: submitted.run_id.clone(),
            })
            .expect("status must succeed");

        let err = store
            .correct(
                &CorrectRequest {
                    hypothesis_id: status.hypotheses[0].id.clone(),
                    corrected_value: "v".to_string(),
                    reason_tags: vec!["   ".to_string()],
                    reason_text: None,
                    accepted: true,
                    final_accepted: false,
                    corrected_by: None,
                },
                1_700_000_000,
            )
            .expect_err("accepted correction without a usable tag must be rejected");
        assert_eq!(err.code(), "UAI-E-7001");
    }

    // ------------------------------------------------------------------
    // CASE-124 batch-submit
    // ------------------------------------------------------------------

    /// CASE-124：批量提交必须产出与请求数相同的 run，且**单条失败不中断**其余。
    #[test]
    fn test_case_124_batch_submit_yields_one_result_per_request() {
        let mut store = store_for("case124_batch");
        let requests = vec![
            cube_request(),
            SubmitRequest {
                asset_content_ref: fixture("definitely_absent.obj").display().to_string(),
                asset_type: Some(AssetType::StaticMesh),
                processing_options: None,
            },
            cube_request(),
        ];

        let results = store.batch_submit(&requests, &PipelineProviders::default());
        assert_eq!(results.len(), 3, "one result per request");
        assert!(results[0].is_ok(), "first must succeed");
        assert!(results[1].is_err(), "missing file must fail");
        assert!(
            results[2].is_ok(),
            "a failed entry must not abort the remaining ones"
        );

        // 只有两条成功的请求创建了 run
        assert_eq!(store.runs().len(), 2);
        // 两条 run_id 必须不同（同资产重复提交不得撞 ID）
        assert_ne!(store.runs()[0].run_id, store.runs()[1].run_id);
    }

    // ------------------------------------------------------------------
    // 持久化
    // ------------------------------------------------------------------

    /// 重新打开存储必须完整恢复 run 与修正记录（跨进程语义）。
    #[test]
    fn test_store_round_trips_through_disk() {
        let root = std::env::temp_dir()
            .join("uai-api-tests")
            .join("round_trip");
        let _ = std::fs::remove_dir_all(&root);

        let submitted_id = {
            let mut store = RunStore::open(&root).expect("open");
            let submitted = store
                .submit(&cube_request(), &PipelineProviders::default())
                .expect("submit");
            let status = store
                .status(&StatusRequest {
                    run_id: submitted.run_id.clone(),
                })
                .expect("status");
            store
                .correct(
                    &CorrectRequest {
                        hypothesis_id: status.hypotheses[0].id.clone(),
                        corrected_value: "v".to_string(),
                        reason_tags: vec!["t".to_string()],
                        reason_text: None,
                        accepted: true,
                        final_accepted: false,
                        corrected_by: None,
                    },
                    1_700_000_000,
                )
                .expect("correct");
            submitted.run_id
        };

        // 全新实例（模拟另一次 CLI 进程）
        let reopened = RunStore::open(&root).expect("reopen");
        assert_eq!(reopened.runs().len(), 1, "runs must survive a reopen");
        assert_eq!(reopened.runs()[0].run_id, submitted_id);
        assert_eq!(
            reopened.experience().len(),
            1,
            "corrections must survive a reopen"
        );
        assert_eq!(
            reopened.experience().next_id(),
            2,
            "correction id sequence must continue after a reopen"
        );
    }

    /// `AssetType::parse` 只接受 MVP 支持的取值。
    #[test]
    fn test_asset_type_parse_rejects_unknown_values() {
        assert_eq!(AssetType::parse("static_mesh"), Some(AssetType::StaticMesh));
        assert_eq!(AssetType::parse("static-mesh"), Some(AssetType::StaticMesh));
        assert_eq!(AssetType::parse("skeletal_mesh"), None);
        assert_eq!(AssetType::parse(""), None);
        assert_eq!(AssetType::StaticMesh.as_str(), "static_mesh");
    }
}
