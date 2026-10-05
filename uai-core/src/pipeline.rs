//! # Pipeline 主流程 (Phase 53-58)
//!
//! 主流程编排, 详见 `UAI-Program-Structure-Design §5.1` 的调用图。
//!
//! ## 数据流
//!
//! ```text
//! MeshInput → Mesh::parse → TopologyGraph → Region[]
//!          → GeometryEvidence → Joint[] → Skeleton → RigOutput
//! ```
//!
//! ## Provider seam (G-15 接线)
//!
//! 4 个 Provider (LLM / 物理 / 向量 / 图) 由 [`crate::providers`] 定义, 本模块
//! 通过 [`ProviderBundle`] 接入其中 2 个。三个入口的分工:
//!
//! - [`run_pipeline`] / [`run_pipeline_with_options`] / [`run_pipeline_on_mesh`]
//!   —— **不接收任何 Provider**, 产物与接线前逐字节相同;
//! - [`run_pipeline_with_providers`] / [`run_pipeline_with_options_and_providers`] /
//!   [`run_pipeline_on_mesh_with_providers`] —— 传 [`ProviderBundle`], 启用步骤 6
//!   的 LLM 半边与步骤 9 的物理校验。
//!
//! 传入空集合 ([`ProviderBundle::none()`]) 等价于走老入口, 因此既有调用方与
//! 既有测试一行未改。ADR-006 规定的同步、无 tokio 约束在两条路径上都成立。
//!
//! **未接的 2 个 trait 是刻意的** ([`ProviderBundle`] 的文档给了逐条理由):
//! `VectorProvider` 需要嵌入模型, `GraphProvider` 当前无需求场景。G-15 因此
//! 记为**部分闭环**而非闭环。
//!
//! ## 签名稳定性
//!
//! [`run_pipeline`] 的签名 `(&MeshInput, &PipelineConfig) -> Result<RigOutput>`
//! 与基线保持一致, 集成测试无需修改。需要调参时用
//! [`run_pipeline_with_options`] (新增, 不破坏既有调用点), 需要跳过 OBJ
//! 解析时用 [`run_pipeline_on_mesh`]。
//!
//! ## 配置面: 为什么 `PipelineConfig` 只有 `seed`
//!
//! `PipelineConfig` 保持基线的单一 `seed` 字段, 几何阈值一律走
//! [`GeometryOptionsBundle`] (topology / geometry / joint 三段)。两个原因:
//!
//! 1. **确定性 (D-26 / D-43)**: `seed` 只参与 `derive_skeleton_id` (内部函数),
//!    几何
//!    结果与它无关; 把阈值塞进 `PipelineConfig` 会诱导"改配置 ⇒ 改几何"的
//!    误解, 而 UAI-UT-CASE-018 正是要钉死"seed 不影响几何证据"。
//! 2. **无二面角概念**: 本管线的区域切分依据是图瓶颈 (bottleneck) +
//!    割点 (articulation point), 不是相邻面二面角 (见 `topology` 模块文档
//!    §4.3-§4.7)。因此不存在 `dihedral_threshold_deg` 这个可调项; 若强行
//!    加一个二面角阈值, 就会与既有的瓶颈分割形成两套互不相干的区域定义。

use crate::error::Result;
use crate::evidence::{
    extract_geometry, GeometryEvidence, GeometryOptions, GEOMETRY_EVIDENCE_SCHEMA_VERSION,
};
use crate::joint::{infer_joints, validate_joint_hierarchy, Joint, JointOptions};
use crate::mesh::{Mesh, MeshInput};
use crate::providers::{
    AabbLike, InferenceRequest, LlmProvider, MeshSummary, PhysicsProvider, Pose,
};
use crate::skeleton::{
    build_skeleton, compute_confidence, meta_f32, meta_usize, to_rig_output, RigOutput, SkeletonId,
    DEGRADED_PHYSICS_SKIPPED, RIG_OUTPUT_FORMAT_VERSION,
};
use crate::topology::{
    build_topology_graph, detect_bottlenecks, find_connected_components, partition_regions,
    BottleneckAnalysis, TopologyGraph, TopologyOptions,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::{info, instrument};

/// Pipeline 配置
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipelineConfig {
    /// 随机种子 (默认 0xDEADBEEF, 见 D-26)
    pub seed: u64,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self { seed: 0xDEAD_BEEF }
    }
}

/// 几何路径的完整可调参数 (各阶段配置的聚合体)
///
/// 不派生 `Copy`: [`crate::evidence::GeometryOptions`] 含
/// `BTreeSet<RegionId>` (故障注入集合), 不是 `Copy`。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GeometryOptionsBundle {
    /// 拓扑阶段配置
    pub topology: TopologyOptions,
    /// 证据阶段配置
    pub geometry: GeometryOptions,
    /// 关节阶段配置
    pub joint: JointOptions,
}

impl GeometryOptionsBundle {
    /// 全默认配置
    pub fn new() -> Self {
        Self::default()
    }
}

/// Provider 集合 —— G-15 接线的载体
///
/// **设计取舍: 缺席即保持原样。** [`ProviderBundle::none()`] 的两个字段全为
/// `None`, 此时 [`run_pipeline_with_providers`] 的产物与接线前**逐字节相同**
/// (降级标记仍是 `["PhysicsSkipped", "LlmSeamPending"]`)。这样接线本身
/// 不会改动任何既有行为与既有测试, provider 是**可选增强**而非**必需依赖**。
///
/// **只接了 2 / 4 个 trait, 另 2 个刻意不接** (per "缺标比错标"):
///
/// - [`LlmProvider`] —— 步骤 6 的 LLM 半边。已接: 调用后把假设**记入产物**并
///   与几何关节做一致性交叉核对。**不用 LLM 假设替换几何关节** ——
///   `UAI-FR-TOP-006` 明确要求假设与证据分离, 让 LLM 直接改写骨架等于把
///   假设当结论。
/// - [`PhysicsProvider`] —— 步骤 9, 原本整步跳过。已接: 逐关节校验姿态。
///   校验失败**如实上报** (计数 + 降级标记), 不静默修正骨架。
/// - `VectorProvider` —— **未接**。向量检索需要一个嵌入模型, 本仓没有; 拿
///   `FEATURE_ORDER` 的 128 维特征向量冒充嵌入是编造, 不做。G-15 因此保持
///   **部分闭环**而非闭环。
/// - `GraphProvider` —— **未接**。库内已用 petgraph 持有真实拓扑图, 外部图
///   provider 的用途 (跨资产检索) 尚无需求场景。
///
/// 生命周期 `'a` 只是为了让 `&dyn Trait` 能活过调用; 两个 trait 本身已是
/// `Send + Sync`, 需要跨线程持有时把 `ProviderBundle` 换成 `Arc` 即可, 无需
/// 在本类型上加 `Send` 约束。
#[derive(Clone, Copy, Default)]
pub struct ProviderBundle<'a> {
    /// 关节推理 provider (步骤 6)
    pub llm: Option<&'a dyn LlmProvider>,
    /// 姿态物理校验 provider (步骤 9)
    pub physics: Option<&'a dyn PhysicsProvider>,
}

impl std::fmt::Debug for ProviderBundle<'_> {
    /// 手写 `Debug`: 4 个 trait 都**不要求** `Debug` 超级trait, `&dyn LlmProvider`
    /// 因此不是 `Debug`, derive 会编译失败。这里只报告"接了没有", 不打印
    /// provider 内部状态 —— 打印外部服务对象既做不到也无意义。
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProviderBundle")
            .field("llm", &self.llm.map(LlmProvider::name))
            .field("physics", &self.physics.map(PhysicsProvider::name))
            .finish()
    }
}

impl<'a> ProviderBundle<'a> {
    /// 空集合 —— 等价于"不接任何 provider"
    pub fn none() -> Self {
        Self::default()
    }

    /// 只接 LLM, 物理校验仍走跳过路径
    pub fn with_llm(llm: &'a dyn LlmProvider) -> Self {
        Self {
            llm: Some(llm),
            ..Self::default()
        }
    }

    /// 只接物理校验, LLM 半边仍不接
    pub fn with_physics(physics: &'a dyn PhysicsProvider) -> Self {
        Self {
            physics: Some(physics),
            ..Self::default()
        }
    }

    /// 两个 provider 都接
    pub fn new(llm: &'a dyn LlmProvider, physics: &'a dyn PhysicsProvider) -> Self {
        Self {
            llm: Some(llm),
            physics: Some(physics),
        }
    }
}

/// 降级标记: 未接 LLM provider (纯几何路径, 接缝未启用)
pub const DEGRADED_LLM_SEAM_PENDING: &str = "LlmSeamPending";
/// 降级标记: LLM provider 存在但调用失败, 几何关节路径仍然成立
pub const DEGRADED_LLM_PROVIDER_FAILED: &str = "LlmProviderFailed";
/// 降级标记: 物理 provider 存在但调用失败, 关节位置**未经**物理校验
pub const DEGRADED_PHYSICS_PROVIDER_FAILED: &str = "PhysicsProviderFailed";
/// 降级标记: 物理校验跑通, 但有关节未通过约束
pub const DEGRADED_PHYSICS_REJECTED: &str = "PhysicsRejectedJoints";

/// LLM 假设与几何关节的**一致性交叉核对**容差
///
/// 取网格包围盒对角线的 `1%`: 与网格尺度成比例, 因此对整体缩放不变
/// (缩放 2 倍时容差同步放大, 判定结果不变)。
const LLM_AGREEMENT_TOLERANCE_RATIO: f32 = 0.01;

/// LLM 交叉核对结果 —— 记入 `metadata`, 供人工审计
///
/// **不 derive `Copy`**: [`LlmProvider::name`] 声明为 `fn name(&self) -> &str`
/// (生命周期绑定 `self`), 因此 provider 名只能存成 `String`。
#[derive(Debug, Clone, Default, PartialEq)]
struct LlmCrossCheck {
    /// provider 返回的假设条数
    proposals: usize,
    /// 与某个几何关节位置吻合的假设条数
    agreed: usize,
    /// provider 返回的模型标识
    model_id: String,
    /// provider 名 (成功时)
    provider: String,
    /// provider 报错时的 Display 文本 (成功时为空)
    error: Option<String>,
}

/// 逐关节姿态校验结果 —— 记入 `metadata`
#[derive(Debug, Clone, Default, PartialEq)]
struct PhysicsReport {
    /// 送校验的关节数
    checked: usize,
    /// 未通过约束的关节数
    rejected: usize,
    /// 最大穿模深度
    max_penetration: f32,
    /// provider 报错时的 Display 文本 (成功时为空)
    error: Option<String>,
}

/// 网格摘要 —— [`LlmProvider`] 请求的载荷
fn mesh_summary_of(mesh: &Mesh) -> MeshSummary {
    let aabb = mesh.bounds();
    MeshSummary::new(
        mesh.vertex_count(),
        mesh.triangle_count(),
        [aabb.min.x, aabb.min.y, aabb.min.z],
        [aabb.max.x, aabb.max.y, aabb.max.z],
    )
}

/// 步骤 6 的 LLM 半边: 取假设, 与几何关节交叉核对, **不替换**关节
fn consult_llm(
    llm: Option<&dyn LlmProvider>,
    mesh: &Mesh,
    config: &PipelineConfig,
    joints: &[Joint],
) -> LlmCrossCheck {
    let Some(llm) = llm else {
        return LlmCrossCheck::default();
    };
    let request = InferenceRequest::new(mesh_summary_of(mesh), config.seed);
    let response = match llm.infer_joints(&request) {
        Ok(r) => r,
        Err(err) => {
            // provider 故障**不冒泡**为整条管线失败: 几何路径本就完整,
            // 丢掉它去换一个不可用的外部服务不划算。降级标记如实记录。
            tracing::warn!(error = %err, "pipeline: llm provider failed");
            return LlmCrossCheck {
                provider: llm.name().to_string(),
                error: Some(err.to_string()),
                ..LlmCrossCheck::default()
            };
        }
    };
    let aabb = mesh.bounds();
    let tolerance = (aabb.max - aabb.min).norm() * LLM_AGREEMENT_TOLERANCE_RATIO;
    let agreed = response
        .proposals
        .iter()
        .filter(|proposal| {
            // 逐分量算欧氏距离, 不走 `Vec3 - Vec3` 运算符: `Joint::position`
            // 与 provider 边界上的 `[f32; 3]` 是两套坐标系表达, 下标取值
            // 是唯一不依赖类型推断结果的写法 (D-43 要求逐位可复现, 距离
            // 的求和顺序也固定为 x→y→z)。
            joints.iter().any(|j| {
                let dx = proposal.position[0] - j.position[0];
                let dy = proposal.position[1] - j.position[1];
                let dz = proposal.position[2] - j.position[2];
                (dx * dx + dy * dy + dz * dz).sqrt() <= tolerance
            })
        })
        .count();
    LlmCrossCheck {
        proposals: response.proposals.len(),
        agreed,
        model_id: response.model_id,
        provider: llm.name().to_string(),
        error: None,
    }
}

/// 步骤 9: 逐关节姿态物理校验
///
/// 校验失败**如实上报**, 不静默丢弃关节 —— 丢掉一个关节会让父子层级出现悬挂
/// 指针, 那比留一个"已标记越界"的关节更难排查。
fn validate_poses_with_physics(
    physics: Option<&dyn PhysicsProvider>,
    mesh: &Mesh,
    joints: &[Joint],
) -> PhysicsReport {
    let Some(physics) = physics else {
        return PhysicsReport::default();
    };
    let aabb = mesh.bounds();
    let bounds = AabbLike::new(
        [aabb.min.x, aabb.min.y, aabb.min.z],
        [aabb.max.x, aabb.max.y, aabb.max.z],
    );
    let mut report = PhysicsReport::default();
    for joint in joints {
        // 纯几何路径不产出旋转, 故用单位四元数; 物理 provider 若关心朝向,
        // 应在接 LLM/骨骼绑定那一步再传真实 rest_transform。
        let pose = Pose::new(
            joint.name.clone(),
            [joint.position.x, joint.position.y, joint.position.z],
            [0.0, 0.0, 0.0, 1.0],
        );
        match physics.validate_pose(&pose, &bounds) {
            Ok(validation) => {
                // 只有真的跑完一次校验才计数: 中途报错时 `checked` 必须停在
                // 实际校验过的条数, 否则"未送校验"会被记成"通过"。
                report.checked += 1;
                if !validation.is_valid {
                    report.rejected += 1;
                }
                if validation.penetration_depth > report.max_penetration {
                    report.max_penetration = validation.penetration_depth;
                }
            }
            Err(err) => {
                tracing::warn!(error = %err, "pipeline: physics provider failed");
                report.error = Some(err.to_string());
                return report;
            }
        }
    }
    report
}

/// 主流程: 纯几何路径 (不接任何 Provider)
///
/// 步骤 (对照 `UAI-Program-Structure-Design §5.1`):
/// 1. 解析输入 ([UAI-E-1001/1002]);
/// 2. 构建拓扑图 ([UAI-E-2001]);
/// 3. 区域划分 ([UAI-E-2011]);
/// 4. 证据提取 (Partial Result, [UAI-E-3030/3031] 属 Provider 层, 此处不产生);
/// 5. Bottleneck 检测 ([UAI-E-2010] 由 `require_candidates` 按需触发);
/// 6. 关节假设生成 (纯几何路径);
/// 7. 层级验证 ([UAI-E-2021]);
/// 8. 骨架组装 ([UAI-E-2030]);
/// 9. 物理验证 —— 跳过并打 `DEGRADED_PHYSICS_SKIPPED`;
/// 10. 置信度计算 (D-21);
/// 11. 输出组装 (§12.1)。
///
/// 需要启用步骤 6 的 LLM 半边与步骤 9 的物理校验时用
/// [`run_pipeline_with_providers`]。
#[instrument(name = "run_pipeline", skip(input, config), fields(seed = config.seed))]
pub fn run_pipeline(input: &MeshInput, config: &PipelineConfig) -> Result<RigOutput> {
    run_pipeline_with_options(input, config, &GeometryOptionsBundle::new())
}

/// 主流程: 带完整几何参数的可调版本 (不接任何 Provider)
#[instrument(name = "run_pipeline_with_options", skip(input, config, options), fields(seed = config.seed))]
pub fn run_pipeline_with_options(
    input: &MeshInput,
    config: &PipelineConfig,
    options: &GeometryOptionsBundle,
) -> Result<RigOutput> {
    run_pipeline_with_options_and_providers(input, config, options, &ProviderBundle::none())
}

/// 主流程: 接入 Provider (G-15 接线入口)
///
/// 传 [`ProviderBundle::none()`] 时产物与 [`run_pipeline`] 逐字节相同 —— 本函数
/// 刻意不改动既有入口的行为, provider 是可选增强。
#[instrument(name = "run_pipeline_with_providers", skip(input, config, providers), fields(seed = config.seed, llm = providers.llm.is_some(), physics = providers.physics.is_some()))]
pub fn run_pipeline_with_providers(
    input: &MeshInput,
    config: &PipelineConfig,
    providers: &ProviderBundle<'_>,
) -> Result<RigOutput> {
    run_pipeline_with_options_and_providers(input, config, &GeometryOptionsBundle::new(), providers)
}

/// 主流程: 几何参数 + Provider 全部可调
#[instrument(name = "run_pipeline_with_options_and_providers", skip(input, config, options, providers), fields(seed = config.seed, llm = providers.llm.is_some(), physics = providers.physics.is_some()))]
pub fn run_pipeline_with_options_and_providers(
    input: &MeshInput,
    config: &PipelineConfig,
    options: &GeometryOptionsBundle,
    providers: &ProviderBundle<'_>,
) -> Result<RigOutput> {
    let mesh = Mesh::parse(input)?;
    run_pipeline_core(&mesh, config, options, providers)
}

/// 主流程: 跳过 OBJ 解析, 直接对已加载的 [`Mesh`] 跑几何路径
///
/// 与 [`run_pipeline_with_options`] 的唯一区别是不做输入解析 (步骤 1), 供
/// 库内复用与需要自行控制解析的调用方使用 (批量处理、`Mesh::new` 构造的
/// 合成 mesh 等), 避免"为了跑管道而先落一个临时 .obj"。
///
/// **注意 `skeleton_id` 仍然会变**: `derive_skeleton_id` (内部函数) 的散列输入包含
/// `mesh.name`, 而 [`Mesh::parse`] 会把来源文件名写进 `name`, `Mesh::new`
/// 则留 `None`。因此几何完全相同但来源不同的两个 mesh 会得到不同的
/// `skeleton_id` —— `evidence` / `skeleton.joints` / `confidence` 仍逐字段
/// 相同。这是基线既有行为 (UAI-UT-CASE-018 只比较同一输入的两次运行)。
///
/// 输出与 [`run_pipeline`] 逐字段等价 (在同样的 `config` / `options` 下)。
#[instrument(name = "run_pipeline_on_mesh", skip(mesh, config), fields(seed = config.seed))]
pub fn run_pipeline_on_mesh(mesh: &Mesh, config: &PipelineConfig) -> Result<RigOutput> {
    run_pipeline_on_mesh_with_providers(mesh, config, &ProviderBundle::none())
}

/// [`run_pipeline_on_mesh`] 的 Provider 接入版本
#[instrument(name = "run_pipeline_on_mesh_with_providers", skip(mesh, config, providers), fields(seed = config.seed, llm = providers.llm.is_some(), physics = providers.physics.is_some()))]
pub fn run_pipeline_on_mesh_with_providers(
    mesh: &Mesh,
    config: &PipelineConfig,
    providers: &ProviderBundle<'_>,
) -> Result<RigOutput> {
    run_pipeline_core(mesh, config, &GeometryOptionsBundle::new(), providers)
}

/// 几何路径主体 (步骤 2-11); 解析与配置选择由调用方负责
fn run_pipeline_core(
    mesh: &Mesh,
    config: &PipelineConfig,
    options: &GeometryOptionsBundle,
    providers: &ProviderBundle<'_>,
) -> Result<RigOutput> {
    info!(
        vertices = mesh.vertex_count(),
        triangles = mesh.triangle_count(),
        name = mesh.name.as_deref().unwrap_or("<memory>"),
        llm = providers.llm.is_some(),
        physics = providers.physics.is_some(),
        "pipeline: mesh parsed"
    );

    // 2. 拓扑构建 + 3. 区域划分 + 5. Bottleneck 检测
    let (graph, regions, analysis) = build_topology(mesh, &options.topology)?;

    // 4. 证据提取 (Partial Result)
    let report = extract_geometry(
        mesh,
        &graph,
        &regions,
        &analysis.candidates,
        &options.geometry,
    )?;
    if !report.failures.is_empty() {
        tracing::warn!(
            failures = report.failures.len(),
            "pipeline: partial geometry evidence"
        );
    }

    // 6. 关节假设生成 (纯几何路径)
    let joints = infer_joints(
        &graph,
        &regions,
        &analysis.candidates,
        &report.evidences,
        &options.joint,
    )?;

    // 6b. LLM 半边: 取假设并与几何关节交叉核对 (G-15)。**不替换 joints** ——
    //     UAI-FR-TOP-006 要求假设与证据分离。未接 provider 时全为默认值。
    let llm_check = consult_llm(providers.llm, mesh, config, &joints);

    // 7. 层级验证
    validate_joint_hierarchy(&joints)?;

    // 8. 骨架组装 (skeleton_id 由输入名 + seed 确定性派生, 保证幂等 QA-20)
    let skeleton_id = derive_skeleton_id(mesh, config);
    let mut skeleton = build_skeleton(&joints, skeleton_id)?;

    // 9. 物理验证 (G-15)。未接 provider 时整步跳过, 报告保持默认值。
    let physics_report = validate_poses_with_physics(providers.physics, mesh, &joints);

    // 10. 置信度计算
    let evidences: Vec<GeometryEvidence> = report.evidences.values().cloned().collect();
    let confidence = compute_confidence(&evidences, 0.5);
    skeleton.confidence = confidence.clone();

    // 11. 输出组装
    let mut metadata: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    meta_usize(&mut metadata, "vertex_count", mesh.vertex_count());
    meta_usize(&mut metadata, "triangle_count", mesh.triangle_count());
    meta_usize(&mut metadata, "node_count", graph.node_count());
    meta_usize(&mut metadata, "edge_count", graph.edge_count());
    meta_usize(&mut metadata, "region_count", regions.len());
    meta_usize(&mut metadata, "joint_count", joints.len());
    meta_usize(&mut metadata, "bone_count", skeleton.bone_count());
    meta_usize(
        &mut metadata,
        "connected_component_count",
        find_connected_components(&graph).len(),
    );
    meta_usize(&mut metadata, "bottleneck_count", analysis.candidates.len());
    meta_usize(&mut metadata, "partial_region_count", report.failures.len());
    meta_f32(&mut metadata, "confidence", confidence.value);
    metadata.insert("seed".to_string(), serde_json::json!(config.seed));
    metadata.insert(
        "schema_version".to_string(),
        serde_json::json!(GEOMETRY_EVIDENCE_SCHEMA_VERSION),
    );
    metadata.insert(
        "format_version".to_string(),
        serde_json::json!(RIG_OUTPUT_FORMAT_VERSION),
    );

    // 降级标记: 逐项按"实际发生了什么"生成, 而非固定数组。
    // **push 顺序即数组顺序**, 且物理标记排在 LLM 之前 —— 两个 provider 都缺席
    // 时结果恰是接线前的 `["PhysicsSkipped", "LlmSeamPending"]` (逐字节相同,
    // 既有测试也锁了这个顺序)。
    let mut flags: Vec<&str> = Vec::new();
    if providers.physics.is_none() {
        flags.push(DEGRADED_PHYSICS_SKIPPED);
    } else if physics_report.error.is_some() {
        flags.push(DEGRADED_PHYSICS_PROVIDER_FAILED);
    } else if physics_report.rejected > 0 {
        flags.push(DEGRADED_PHYSICS_REJECTED);
    }
    if providers.llm.is_none() {
        flags.push(DEGRADED_LLM_SEAM_PENDING);
    } else if llm_check.error.is_some() {
        flags.push(DEGRADED_LLM_PROVIDER_FAILED);
    }
    metadata.insert("degraded_mode_flags".to_string(), serde_json::json!(flags));

    // Provider 明细**仅在接了 provider 时写入** —— 不接时 metadata 键集合不变,
    // 这是"缺席即保持原样"能兑现到字节级的前提。
    if providers.llm.is_some() {
        metadata.insert(
            "llm_provider".to_string(),
            serde_json::json!(llm_check.provider),
        );
        metadata.insert(
            "llm_model_id".to_string(),
            serde_json::json!(llm_check.model_id),
        );
        meta_usize(&mut metadata, "llm_proposal_count", llm_check.proposals);
        meta_usize(&mut metadata, "llm_agreed_count", llm_check.agreed);
        if let Some(error) = &llm_check.error {
            metadata.insert("llm_error".to_string(), serde_json::json!(error));
        }
    }
    if providers.physics.is_some() {
        metadata.insert(
            "physics_provider".to_string(),
            serde_json::json!(providers.physics.map_or("", |p| p.name())),
        );
        meta_usize(
            &mut metadata,
            "physics_checked_count",
            physics_report.checked,
        );
        meta_usize(
            &mut metadata,
            "physics_rejected_count",
            physics_report.rejected,
        );
        meta_f32(
            &mut metadata,
            "physics_max_penetration",
            physics_report.max_penetration,
        );
        if let Some(error) = &physics_report.error {
            metadata.insert("physics_error".to_string(), serde_json::json!(error));
        }
    }

    let output = to_rig_output(skeleton, evidences, confidence, metadata)?;
    info!(
        joints = output.joint_count(),
        bones = output.bone_count(),
        confidence = output.confidence.value,
        flags = ?output.degraded_flags(),
        "pipeline: rig output assembled"
    );
    Ok(output)
}

/// 拓扑阶段 (步骤 2/3/5)
fn build_topology(
    mesh: &Mesh,
    options: &TopologyOptions,
) -> Result<(
    TopologyGraph,
    Vec<crate::topology::Region>,
    BottleneckAnalysis,
)> {
    let graph = build_topology_graph(mesh, options)?;
    let analysis = detect_bottlenecks(&graph, options);
    let regions = partition_regions(&graph, &analysis, options)?;
    Ok((graph, regions, analysis))
}

/// 骨架 ID 的确定性派生 (相同输入 + 相同 seed ⇒ 相同 ID, QA-20 幂等)
///
/// 用 FNV-1a 64 位散列, 不引入 `DefaultHasher` (其输出不保证跨版本稳定)。
fn derive_skeleton_id(mesh: &Mesh, config: &PipelineConfig) -> SkeletonId {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut absorb = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    absorb(&config.seed.to_le_bytes());
    absorb(mesh.name.as_deref().unwrap_or("").as_bytes());
    absorb(&mesh.vertex_count().to_le_bytes());
    absorb(&mesh.triangle_count().to_le_bytes());
    SkeletonId(hash)
}

#[cfg(test)]
mod tests {
    // 测试里对 f32/f64 用**精确**比较是刻意的, 不是疏漏:
    // ① 确定性断言 (D-43) 要的就是"同输入字节级同输出", 用容差反而看不出漂移;
    // ② 图论量 (介数中心性 0、两条等价路径的中心性相等) 的正确值就是精确 0
    //    或精确相等, 容差会把真正的错误吸收掉;
    // ③ 跨模块同一个量的两份副本 (如 skeleton.confidence vs output.confidence)
    //    必须是同一位模式。
    // 只在测试作用域内关闭, lib 代码仍受 float_cmp 约束。
    #![allow(clippy::float_cmp)]
    use super::*;
    use crate::mesh::MeshFormat;

    const CUBE: &str = "../tests/fixtures/cube.obj";
    const TETRAHEDRON: &str = "../tests/fixtures/tetrahedron.obj";
    const TWO_BOXES: &str = "../tests/fixtures/two_boxes.obj";
    const CYLINDER: &str = "../tests/fixtures/edge_cases/cylinder_long.obj";
    const SPHERE: &str = "../tests/fixtures/edge_cases/unit_sphere.obj";
    const DISCONNECTED: &str = "../tests/fixtures/edge_cases/two_disconnected_components.obj";
    const WEDGE: &str = "../tests/fixtures/edge_cases/wedge.obj";

    /// 变换不变式测试的固定用例表 (平移, 缩放, 种子)。
    ///
    /// 固定枚举取代 proptest 随机输入: `proptest!` 不接受
    /// `proptest!(config, |..| {..})` 这种闭包写法, 且本仓要求 D-43 确定性。
    /// 放在模块作用域而非函数体内 —— 函数体内的 `const` 属于
    /// `clippy::items_after_statements` 报的那种"语句之后又冒出个定义"。
    const CASES: [(f32, f32, u64); 8] = [
        (0.0, 1.0, 1),
        (1.0, 2.0, 2),
        (-1.0, 0.5, 3),
        (2.5, 3.0, 4),
        (-2.0, 10.0, 5),
        (0.5, 0.1, 6),
        (3.0, 100.0, 7),
        (-0.5, 0.01, 8),
    ];

    fn input_for(path: &str) -> MeshInput {
        MeshInput::from_file(path).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// 所有夹具都必须跑通并产出满足不变式的 `RigOutput`
    #[test]
    fn test_pipeline_runs_on_every_fixture() {
        let cfg = PipelineConfig::default();
        for path in [CUBE, CYLINDER, SPHERE, DISCONNECTED, WEDGE] {
            let input = input_for(path);
            let output = run_pipeline(&input, &cfg)
                .unwrap_or_else(|e| panic!("{path}: pipeline must succeed, got {e}"));

            // 骨架不变量
            assert!(output.joint_count() > 0, "{path}: expected >=1 joint");
            assert_eq!(
                output.bone_count(),
                output.joint_count() - 1,
                "{path}: a single-parent tree has n-1 bones"
            );
            output.skeleton.validate().expect("skeleton invariants");

            // 输出契约
            assert_eq!(output.format_version, RIG_OUTPUT_FORMAT_VERSION);
            assert!((0.0..=1.0).contains(&output.confidence.value));
            assert_eq!(output.skeleton.confidence.value, output.confidence.value);
            assert_eq!(
                output.metadata["degraded_mode_flags"]
                    .as_array()
                    .map(Vec::len),
                Some(2)
            );
            // 证据齐备且 schema 一致
            for evidence in &output.evidence {
                assert_eq!(
                    evidence.schema_version, GEOMETRY_EVIDENCE_SCHEMA_VERSION,
                    "{path}: evidence schema_version"
                );
                assert_eq!(evidence.vector.data.len(), crate::evidence::D_VEC_DIM);
            }
        }
    }

    /// 立方体: 无瓶颈 → 降级为单一根关节 (§4.5 + UAI-E-2011)
    #[test]
    fn test_pipeline_cube_degrades_to_single_rigid_root() {
        let output =
            run_pipeline(&input_for(CUBE), &PipelineConfig::default()).expect("cube pipeline");
        assert_eq!(
            output.joint_count(),
            1,
            "cube has no bottleneck; must degrade to one rigid root"
        );
        assert_eq!(output.bone_count(), 0);
        assert_eq!(output.metadata["bottleneck_count"], serde_json::json!(0));
        assert!(output
            .skeleton
            .joints
            .values()
            .next()
            .expect("root joint")
            .rationale
            .contains("UAI-E-2011"));
    }

    /// 空 mesh 必须报错, 而不是产出空骨架
    #[test]
    fn test_pipeline_rejects_empty_mesh() {
        let input = MeshInput {
            source: crate::mesh::MeshSource::Bytes(b"# nothing\n".to_vec()),
            format: MeshFormat::OBJ,
            coord_system: crate::mesh::CoordSystem::YUpZForwardRH,
            length_unit: crate::mesh::LengthUnit::Meter,
        };
        let err = run_pipeline(&input, &PipelineConfig::default()).expect_err("must fail");
        assert_eq!(err.code(), "UAI-E-1002");
    }

    /// 缺失文件必须报 `UAI-E-4001`
    #[test]
    fn test_pipeline_reports_missing_file() {
        let err = run_pipeline(
            &input_for("../tests/fixtures/does_not_exist.obj"),
            &PipelineConfig::default(),
        )
        .expect_err("must fail");
        assert_eq!(err.code(), "UAI-E-4001");
    }

    /// 非 mesh 文件 (有内容但无顶点/面) 必须报 `UAI-E-1002`, 而不是产出空骨架
    ///
    /// 错误路径的另一半: 上一个用例覆盖"文件不存在", 本用例覆盖"文件存在但
    /// 不是 mesh"。两者必须给出**不同**的错误码, 否则调用方无法区分
    /// "路径写错" 与 "格式不对"。
    #[test]
    fn test_pipeline_reports_non_mesh_file() {
        let input = MeshInput {
            source: crate::mesh::MeshSource::Bytes(
                b"this is definitely not a wavefront obj\nkey = value\n".to_vec(),
            ),
            format: MeshFormat::OBJ,
            coord_system: crate::mesh::CoordSystem::YUpZForwardRH,
            length_unit: crate::mesh::LengthUnit::Meter,
        };
        let err = run_pipeline(&input, &PipelineConfig::default())
            .expect_err("a text file with no geometry must fail");
        assert_eq!(err.code(), "UAI-E-1002", "got {err}");
    }

    /// 端到端: 两个不相交的盒子必须产出 2 个区域的 rig
    ///
    /// 单分量夹具 (立方体) 只会走到"降级为单一根关节"分支; 本用例证明
    /// 多区域路径真实存在, 且区域数与夹具的连通分量数一致。
    #[test]
    fn test_pipeline_on_two_boxes_yields_two_regions() {
        let output = run_pipeline(&input_for(TWO_BOXES), &PipelineConfig::default())
            .expect("two_boxes pipeline");

        let stats = output.stats();
        assert_eq!(stats.region_count, 2, "two disjoint boxes => 2 regions");
        assert_eq!(
            stats.total_triangles, 24,
            "quad fan triangulation => 24 triangles"
        );
        assert!(
            stats.joint_count >= 1,
            "must always emit at least a root joint, got {}",
            stats.joint_count
        );
        assert!(
            (0.0..=1.0).contains(&output.confidence.value),
            "confidence {} out of range",
            output.confidence.value
        );
        output.skeleton.validate().expect("skeleton invariants");

        // 与 metadata 原始键一致 (两处数字不得漂移)
        assert_eq!(
            output.metadata["region_count"],
            serde_json::json!(stats.region_count)
        );
        assert_eq!(
            output.metadata["triangle_count"],
            serde_json::json!(stats.total_triangles)
        );
        // 多分量时跨分量不可达, 至少要有 2 个连通分量的记账
        assert_eq!(
            output.metadata["connected_component_count"],
            serde_json::json!(2)
        );
    }

    /// 立方体与四面体都必须端到端跑通 (基线夹具冒烟)
    #[test]
    fn test_pipeline_runs_on_baseline_fixtures() {
        // 只带三角面数: 管线统计没有顶点数这一项, 往表里塞一个永远断言不到的
        // 数字只会诱使后人以为它被检查过 (并且在 `-D warnings` 下变成 unused)。
        for (path, tris) in [(CUBE, 12usize), (TETRAHEDRON, 4)] {
            let output = run_pipeline(&input_for(path), &PipelineConfig::default())
                .unwrap_or_else(|e| panic!("{path}: {e}"));

            let stats = output.stats();
            assert_eq!(stats.total_triangles, tris, "{path}: triangle count");
            assert_eq!(
                stats.joint_count, 1,
                "{path}: no bottleneck => 1 root joint"
            );
            assert_eq!(stats.bone_count, 0, "{path}: a lone root has no bones");
            assert_eq!(stats.region_count, 1, "{path}: a cube/tetra is one region");
            assert!(stats.joint_count > 0, "{path}: must emit a root joint");
            assert_eq!(output.skeleton.bone_count(), stats.bone_count);
            assert_eq!(output.skeleton.joint_count(), stats.joint_count);
            assert!(output.skeleton.validate().is_ok(), "{path}");
        }
    }

    /// [`run_pipeline_on_mesh`] 必须与 [`run_pipeline`] 在几何上完全一致
    ///
    /// 两者唯一的差别是跳过 OBJ 解析, 因此 `evidence` / `skeleton.joints` /
    /// `confidence` 必须逐字段相同。`skeleton_id` 会不同 (见该函数文档:
    /// 散列输入含 `mesh.name`), 故此处不比 id。
    #[test]
    fn test_run_pipeline_on_mesh_matches_run_pipeline_geometrically() {
        let input = input_for(CUBE);
        let cfg = PipelineConfig::default();

        let from_input = run_pipeline(&input, &cfg).expect("run_pipeline");
        let mesh = Mesh::parse(&input).expect("parse");
        let from_mesh = run_pipeline_on_mesh(&mesh, &cfg).expect("run_pipeline_on_mesh");

        assert_eq!(
            from_input.evidence, from_mesh.evidence,
            "evidence must match"
        );
        assert_eq!(
            from_input.skeleton.joints, from_mesh.skeleton.joints,
            "joints must match"
        );
        assert_eq!(
            from_input.confidence, from_mesh.confidence,
            "confidence must match"
        );
        assert_eq!(from_input.stats(), from_mesh.stats(), "stats must match");
        assert_eq!(
            from_input.skeleton.bones, from_mesh.skeleton.bones,
            "bones must match"
        );
        // 确定性: 同一 mesh 走两次内存路径也必须一致
        assert_eq!(
            from_mesh,
            run_pipeline_on_mesh(&mesh, &cfg).expect("second on_mesh run"),
            "run_pipeline_on_mesh must be deterministic"
        );
    }

    /// `RigStats` 必须与产物内部计数自洽, 且不泄漏 `elapsed_ms`
    ///
    /// `elapsed_ms` 被刻意排除在 [`RigStats`] 之外 (壁钟会破坏 D-43 字节级
    /// 幂等), 本用例把这条约定钉死: 产物里不得出现任何耗时字段。
    #[test]
    fn test_rig_stats_are_self_consistent_and_carry_no_timing() {
        let output = run_pipeline(&input_for(CYLINDER), &PipelineConfig::default())
            .expect("cylinder pipeline");
        let stats = output.stats();

        assert_eq!(stats.joint_count, output.joint_count());
        assert_eq!(stats.bone_count, output.bone_count());
        assert_eq!(
            stats.joint_count,
            stats.bone_count + 1,
            "single-parent tree: n-1 bones"
        );
        assert_eq!(
            stats.region_count,
            output.evidence.len(),
            "one evidence per region"
        );
        assert!(stats.total_triangles > 0);

        // 产物中不得含任何壁钟/耗时键 (否则两次运行不再字节相同)
        for key in output.metadata.keys() {
            assert!(
                !key.contains("elapsed") && !key.contains("ms") && !key.contains("duration"),
                "metadata must not carry wall-clock field {key:?}"
            );
        }
        let json = output.to_json_pretty();
        assert!(
            !json.contains("elapsed_ms"),
            "JSON must not contain elapsed_ms"
        );
        assert!(
            json.contains(RIG_OUTPUT_FORMAT_VERSION),
            "JSON must carry format_version"
        );
    }

    /// `RigOutput::degraded_flags()` 必须如实报告降级标记
    #[test]
    fn test_degraded_flags_reported_for_pure_geometry_path() {
        let output =
            run_pipeline(&input_for(CUBE), &PipelineConfig::default()).expect("cube pipeline");
        let flags = output.degraded_flags();
        assert!(
            flags.contains(&DEGRADED_PHYSICS_SKIPPED),
            "physics is skipped on the pure-geometry path, got {flags:?}"
        );
        assert!(
            flags.contains(&"LlmSeamPending"),
            "the LLM provider seam is not wired, got {flags:?}"
        );
    }

    // ============================================================
    // UAI-UT-001 (UAI-Unit-Test-Design.md v0.1) §MOD-002 CASE-018
    //   基线版本断言 "run_pipeline 恒返回 stub Err" —— 该断言锁定的正是
    //   本任务要消灭的 stub 行为, 故重写为真实不变式断言。
    // ============================================================

    /// UAI-UT-CASE-018: 并行执行与串行结果一致 (contract)
    ///
    /// per UAI-UT-CASE-018 §MOD-002 (期望: `Map<RegionId, GeometryEvidence>`
    /// 在忽略 field 顺序与浮点末位误差后等价)。
    ///
    /// **实现说明**: `uai-core` 依赖表中没有 rayon (`lib.rs` 文档提到的
    /// "rayon 局部并行" 至今未落地, V1+ 才有并行), 因此当前无法真的并行。
    /// 本测试验证该不变式的**可测代理**: (a) 重复调用字节级幂等 (D-43);
    /// (b) 显式改变 `min_degree` 阈值不改变已有几何量, 只改变瓶颈数量;
    /// (c) 证据内容与"是否并行"无关, 只依赖输入 —— 未来引入 rayon 后
    /// 这三条断言继续成立, 可直接作为并行回归基线。
    #[test]
    fn test_case_018_repeated_runs_are_identical() {
        let input = input_for(CYLINDER);
        let cfg = PipelineConfig::default();

        let first = run_pipeline(&input, &cfg).expect("first run");
        let second = run_pipeline(&input, &cfg).expect("second run");
        let first_json = serde_json::to_string(&first).expect("serialize");
        let second_json = serde_json::to_string(&second).expect("serialize");
        assert_eq!(
            first_json, second_json,
            "repeated runs must be byte-identical (D-43 / QA-20)"
        );

        // 不同 seed 不得改变几何结果 (seed 只用于 skeleton_id 派生)
        let other = run_pipeline(&input, &PipelineConfig { seed: 0x1234_5678 }).expect("third run");
        assert_eq!(
            first.evidence, other.evidence,
            "geometry evidence must not depend on the seed"
        );
        assert_eq!(first.skeleton.joints, other.skeleton.joints);
        assert_ne!(
            first.skeleton.id, other.skeleton.id,
            "skeleton_id is derived from the seed and must differ"
        );

        // 阈值只影响瓶颈数量, 不影响已有几何量
        let mut options = GeometryOptionsBundle::new();
        options.topology.min_degree = 6;
        let tuned = run_pipeline_with_options(&input, &cfg, &options).expect("tuned run");
        assert_eq!(
            tuned.evidence, first.evidence,
            "evidence must be independent of bottleneck thresholds"
        );
    }

    // ============================================================
    // proptest 性质测试
    // ============================================================

    /// 性质: 任何合法 mesh 的管道输出都满足骨架/置信度不变式
    ///
    /// 对夹具的镜像、缩放、平移变体做性质验证 —— 变换不应破坏任何
    /// 结构不变式 (但会改变具体数值, 故只断言不变式)。
    #[test]
    fn test_property_pipeline_invariants_under_transform() {
        // 单次 run 成本较高 (球面 ≈130 关节), 因此显式收敛用例数
        let base = std::fs::read(SPHERE).expect("sphere fixture");
        for (offset, scale, seed) in CASES {
            let scale = if scale.is_finite() && scale.abs() > 1e-2 && scale.abs() < 1e6 {
                scale
            } else {
                1.0
            };
            let offset = if offset.is_finite() && offset.abs() < 1e6 {
                offset
            } else {
                0.0
            };
            let text = String::from_utf8(base.clone()).expect("utf-8 fixture");
            let transformed: String = text
                .lines()
                .map(|line| match line.split_whitespace().next() {
                    Some("v") => {
                        let coords: Vec<f32> = line
                            .split_whitespace()
                            .skip(1)
                            .take(3)
                            .filter_map(|c| c.parse::<f32>().ok())
                            .collect();
                        if coords.len() == 3 {
                            format!(
                                "v {} {} {}",
                                coords[0] * scale + offset,
                                coords[1] * scale + offset,
                                coords[2] * scale + offset
                            )
                        } else {
                            line.to_string()
                        }
                    }
                    _ => line.to_string(),
                })
                .collect::<Vec<String>>()
                .join("\n");

            let input = MeshInput {
                source: crate::mesh::MeshSource::Bytes(transformed.into_bytes()),
                format: MeshFormat::OBJ,
                coord_system: crate::mesh::CoordSystem::YUpZForwardRH,
                length_unit: crate::mesh::LengthUnit::Meter,
            };
            let output = run_pipeline(&input, &PipelineConfig { seed }).expect("pipeline");
            assert!(output.joint_count() > 0);
            assert_eq!(output.bone_count(), output.joint_count() - 1);
            assert!(output.skeleton.validate().is_ok());
            assert!((0.0..=1.0).contains(&output.confidence.value));
            assert_eq!(output.format_version.as_str(), RIG_OUTPUT_FORMAT_VERSION);
            for evidence in &output.evidence {
                assert!(evidence.volume.is_finite());
                assert!((0.0..=1.0).contains(&evidence.elongation));
                assert!(evidence.elongation.is_finite());
            }
        }
    }

    /// 性质: `PipelineConfig::default()` 恒定 (D-26 固定种子)
    #[test]
    fn test_property_pipeline_config_default_is_stable() {
        let cfg = PipelineConfig::default();
        assert_eq!(cfg.seed, 0xDEAD_BEEF);
        let json = serde_json::to_string(&cfg).expect("serialize");
        assert!(json.contains("0xdeadbeef") || json.contains("3735928559"));
    }

    // ============================================================
    // G-15: Provider 接缝
    // ============================================================

    use crate::providers::{
        InferenceResponse, JointProposal, PoseValidation, ProviderError, ProviderResult,
    };

    /// 测试用 LLM stub —— 可注入固定假设列表或固定故障
    struct StubLlm {
        proposals: Vec<JointProposal>,
        failure: Option<ProviderError>,
    }

    impl StubLlm {
        fn with_proposals(proposals: Vec<JointProposal>) -> Self {
            Self {
                proposals,
                failure: None,
            }
        }

        fn failing() -> Self {
            Self {
                proposals: Vec::new(),
                failure: Some(ProviderError::Unavailable {
                    provider: "stub-llm",
                    reason: "injected failure".to_string(),
                }),
            }
        }
    }

    // 与 `uai-mock-providers` 里同名豁免同因: `LlmProvider::name` /
    // `PhysicsProvider::name` 声明为 `fn name(&self) -> &str` (生命周期绑定
    // `self`), trait 实现的签名不能收窄为 `&'static str`, 而返回字面量时
    // clippy 会报 `unnecessary_literal_bound`。这是本仓既有的处理方式。
    #[allow(clippy::unnecessary_literal_bound)]
    impl LlmProvider for StubLlm {
        fn name(&self) -> &str {
            "stub-llm"
        }

        fn infer_joints(&self, _req: &InferenceRequest) -> ProviderResult<InferenceResponse> {
            match &self.failure {
                Some(err) => Err(err.clone()),
                None => Ok(InferenceResponse::new(
                    self.proposals.clone(),
                    "stub-model-v1",
                )),
            }
        }
    }

    /// 测试用物理 stub —— 可注入"全通过 / 全拒绝 / 中途故障"
    struct StubPhysics {
        reject: bool,
        failure: bool,
    }

    impl StubPhysics {
        fn accepting() -> Self {
            Self {
                reject: false,
                failure: false,
            }
        }

        fn rejecting() -> Self {
            Self {
                reject: true,
                failure: false,
            }
        }

        fn failing() -> Self {
            Self {
                reject: false,
                failure: true,
            }
        }
    }

    #[allow(clippy::unnecessary_literal_bound)]
    impl PhysicsProvider for StubPhysics {
        fn name(&self) -> &str {
            "stub-physics"
        }

        fn validate_pose(
            &self,
            _pose: &Pose,
            _world_bounds: &AabbLike,
        ) -> ProviderResult<PoseValidation> {
            if self.failure {
                return Err(ProviderError::Timeout {
                    provider: "stub-physics",
                    elapsed_ms: 42,
                });
            }
            if self.reject {
                Ok(PoseValidation::new(
                    false,
                    0.25,
                    vec!["injected: outside world bounds".to_string()],
                ))
            } else {
                Ok(PoseValidation::new(true, 0.0, Vec::new()))
            }
        }
    }

    fn meta_usize_of(output: &RigOutput, key: &str) -> usize {
        // 走 `try_from` 而不是 `as usize`: 后者会触发 `cast_possible_truncation`,
        // 且真发生截断时是无声的。计数本来就是 u64 序列化出来的, 这里显式转换。
        output.metadata[key]
            .as_u64()
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or_else(|| {
                panic!(
                    "metadata[{key:?}] must be a usize, got {:?}",
                    output.metadata[key]
                )
            })
    }

    /// G-15 首要契约: 空集合必须与老入口产出**同一份**结果
    ///
    /// **这条断言能证明什么 / 不能证明什么** (变异检验得出, 不是读代码猜的):
    ///
    /// - 能: 新入口在 provider 全缺席时没有偷偷改配置、改默认值或加 metadata
    ///   键 —— 序列化字符串会捕捉到任何一个键的增删与顺序。
    /// - **不能**: 它抓不到 `run_pipeline_core` 自身的任何变化。两个入口共用
    ///   同一个 core, 所以对 core 的任何改动会同时改掉两边, 断言恒成立。
    ///   实测: 把 `degraded_mode_flags` 的 push 顺序对调, 本测试依然绿。
    ///
    /// 因此"与接线前逐字节相同"这句话的真正约束力在下面那条
    /// [`test_g15_no_provider_degraded_flags_are_exact`] —— 它把降级标记钉成
    /// 精确值, 对调顺序即失败; 跨 commit 的历史一致性由 `git log` 承担。
    #[test]
    fn test_g15_empty_bundle_matches_legacy_entry_exactly() {
        let cfg = PipelineConfig::default();
        for path in [CUBE, CYLINDER, WEDGE, DISCONNECTED] {
            let input = input_for(path);
            let legacy = run_pipeline(&input, &cfg).expect("legacy entry");
            let empty = run_pipeline_with_providers(&input, &cfg, &ProviderBundle::none())
                .expect("empty bundle entry");
            assert_eq!(
                serde_json::to_string(&legacy).expect("serialize"),
                serde_json::to_string(&empty).expect("serialize"),
                "{path}: ProviderBundle::none() must take the same path as the legacy entry"
            );
        }
    }

    /// 降级标记必须是**精确**的两项, 且顺序固定
    ///
    /// 既有测试只断言"长度 == 2"且两项都 `contains`; 那样的断言无法发现两项
    /// 被对调。这里锁精确值, 让"逐字节相同"这个说法有实际约束力。
    #[test]
    fn test_g15_no_provider_degraded_flags_are_exact() {
        let output =
            run_pipeline(&input_for(CUBE), &PipelineConfig::default()).expect("cube pipeline");
        assert_eq!(
            output.metadata["degraded_mode_flags"],
            serde_json::json!([DEGRADED_PHYSICS_SKIPPED, DEGRADED_LLM_SEAM_PENDING])
        );
        assert_eq!(
            output.degraded_flags(),
            vec![DEGRADED_PHYSICS_SKIPPED, DEGRADED_LLM_SEAM_PENDING]
        );
    }

    /// LLM 假设被记入产物, 并与几何关节交叉核对
    #[test]
    fn test_g15_llm_proposals_are_recorded_and_cross_checked() {
        let cfg = PipelineConfig::default();
        let input = input_for(WEDGE);

        // 先跑一次纯几何路径, 拿到真实关节位置 —— 假设就照着这些位置发,
        // 因此"是否吻合"是已知答案, 不用猜容差。
        let baseline = run_pipeline(&input, &cfg).expect("baseline");
        let proposals: Vec<JointProposal> = baseline
            .skeleton
            .joints
            .values()
            .enumerate()
            .map(|(i, j)| {
                JointProposal::new(
                    format!("hypothesis_{i}"),
                    [j.position.x, j.position.y, j.position.z],
                    0.9,
                    "test fixture",
                )
            })
            .collect();
        let expected_agreed = proposals.len();
        assert!(expected_agreed > 0, "wedge must yield at least one joint");

        // 全部落在关节上 ⇒ agreed 必须等于总数 (这不是"大概一致", 是逐条吻合)
        let aligned = StubLlm::with_proposals(proposals.clone());
        let output = run_pipeline_with_providers(&input, &cfg, &ProviderBundle::with_llm(&aligned))
            .expect("llm wired");
        assert_eq!(
            meta_usize_of(&output, "llm_proposal_count"),
            expected_agreed
        );
        assert_eq!(meta_usize_of(&output, "llm_agreed_count"), expected_agreed);
        assert_eq!(
            output.metadata["llm_provider"],
            serde_json::json!("stub-llm")
        );
        assert_eq!(
            output.metadata["llm_model_id"],
            serde_json::json!("stub-model-v1")
        );
        // 接了 LLM 就不该再报"接缝未启用"
        assert!(
            !output.degraded_flags().contains(&DEGRADED_LLM_SEAM_PENDING),
            "seam is wired, got {:?}",
            output.degraded_flags()
        );
        // 但物理仍未接, 该报的降级照报
        assert!(
            output.degraded_flags().contains(&DEGRADED_PHYSICS_SKIPPED),
            "physics was not supplied, got {:?}",
            output.degraded_flags()
        );

        // 全部挪到远离网格的位置 ⇒ agreed 必须掉到 0。
        // 容差取包围盒对角线的 1%, 故偏移 100 倍对角线必定出界。
        let mesh = Mesh::parse(&input).expect("wedge mesh");
        let aabb = mesh.bounds();
        let offset = (aabb.max - aabb.min).norm() * 100.0;
        let far = StubLlm::with_proposals(
            proposals
                .iter()
                .map(|p| {
                    JointProposal::new(
                        p.label.clone(),
                        [p.position[0] + offset, p.position[1], p.position[2]],
                        p.confidence,
                        p.rationale.clone(),
                    )
                })
                .collect(),
        );
        let far_output = run_pipeline_with_providers(&input, &cfg, &ProviderBundle::with_llm(&far))
            .expect("llm wired (far)");
        assert_eq!(
            meta_usize_of(&far_output, "llm_proposal_count"),
            expected_agreed
        );
        assert_eq!(
            meta_usize_of(&far_output, "llm_agreed_count"),
            0,
            "proposals displaced far outside the mesh must not agree with any joint"
        );
    }

    /// UAI-FR-TOP-006: LLM 假设**不得**改写骨架 —— 假设与证据必须分离
    ///
    /// LLM 报一个"不存在于任何夹具里"的关节, 骨架必须原样不变。
    /// 只比较 metadata 计数不够: 这里比较的是整份 `skeleton.joints`。
    #[test]
    fn test_g15_llm_cannot_rewrite_the_skeleton() {
        let cfg = PipelineConfig::default();
        let input = input_for(WEDGE);
        let baseline = run_pipeline(&input, &cfg).expect("baseline");

        let invented = StubLlm::with_proposals(vec![JointProposal::new(
            "totally_made_up_joint",
            [1.0e6, -1.0e6, 1.0e6],
            1.0,
            "an LLM assertion with no geometric support",
        )]);
        let output =
            run_pipeline_with_providers(&input, &cfg, &ProviderBundle::with_llm(&invented))
                .expect("llm wired");

        assert_eq!(
            baseline.skeleton.joints, output.skeleton.joints,
            "LLM proposals are hypotheses, not evidence: they must not alter the skeleton"
        );
        assert_eq!(baseline.skeleton.bones, output.skeleton.bones);
        assert_eq!(baseline.joint_count(), output.joint_count());
        assert_eq!(meta_usize_of(&output, "llm_agreed_count"), 0);
        // 假设确实被收到了 —— 排除"根本没调用 provider"这种假绿
        assert_eq!(meta_usize_of(&output, "llm_proposal_count"), 1);
    }

    /// LLM provider 故障: 降级记录, **不**让整条管线失败
    #[test]
    fn test_g15_llm_failure_degrades_without_failing() {
        let cfg = PipelineConfig::default();
        let input = input_for(WEDGE);
        let broken = StubLlm::failing();

        let output = run_pipeline_with_providers(&input, &cfg, &ProviderBundle::with_llm(&broken))
            .expect("a provider outage must not fail the pipeline");

        assert!(
            output
                .degraded_flags()
                .contains(&DEGRADED_LLM_PROVIDER_FAILED),
            "got {:?}",
            output.degraded_flags()
        );
        assert!(!output.degraded_flags().contains(&DEGRADED_LLM_SEAM_PENDING));
        let error = output.metadata["llm_error"]
            .as_str()
            .expect("llm_error must be recorded");
        assert!(
            error.contains("UAI-E-3001") && error.contains("injected failure"),
            "error text must carry the code and reason, got {error:?}"
        );
        // 骨架仍应完整 —— 几何路径不依赖 LLM
        assert!(output.joint_count() > 0);
        output.skeleton.validate().expect("skeleton invariants");
    }

    /// 物理 provider 跑通: 清掉跳过标记, 记录计数, 且不改骨架
    #[test]
    fn test_g15_physics_clears_skipped_flag_and_reports_counts() {
        let cfg = PipelineConfig::default();
        let input = input_for(WEDGE);
        let baseline = run_pipeline(&input, &cfg).expect("baseline");
        let physics = StubPhysics::accepting();

        let output =
            run_pipeline_with_providers(&input, &cfg, &ProviderBundle::with_physics(&physics))
                .expect("physics wired");
        let joint_count = baseline.joint_count();

        assert_eq!(meta_usize_of(&output, "physics_checked_count"), joint_count);
        assert_eq!(meta_usize_of(&output, "physics_rejected_count"), 0);
        assert_eq!(
            output.metadata["physics_provider"],
            serde_json::json!("stub-physics")
        );
        assert_eq!(
            output.metadata["physics_max_penetration"],
            serde_json::json!(0.0)
        );

        let flags = output.degraded_flags();
        assert!(
            !flags.contains(&DEGRADED_PHYSICS_SKIPPED),
            "physics ran, so the skipped marker must be gone, got {flags:?}"
        );
        assert!(!flags.contains(&DEGRADED_PHYSICS_REJECTED));
        assert!(flags.contains(&DEGRADED_LLM_SEAM_PENDING));
        assert_eq!(flags, vec![DEGRADED_LLM_SEAM_PENDING]);

        // 校验是**只读**的: 骨架与纯几何路径逐字段相同
        assert_eq!(baseline.skeleton.joints, output.skeleton.joints);
        assert_eq!(baseline.evidence, output.evidence);
    }

    /// 关节被物理校验拒绝: 如实上报, **不**静默丢弃
    ///
    /// 丢关节会让父子层级出现悬挂指针, 比留一个"已标记越界"的关节更难排查。
    /// 所以这里断言 `joint_count` **不变**, 同时拒绝计数等于关节总数。
    #[test]
    fn test_g15_rejected_joints_are_reported_not_dropped() {
        let cfg = PipelineConfig::default();
        let input = input_for(WEDGE);
        let baseline = run_pipeline(&input, &cfg).expect("baseline");
        let physics = StubPhysics::rejecting();

        let output =
            run_pipeline_with_providers(&input, &cfg, &ProviderBundle::with_physics(&physics))
                .expect("physics wired");

        assert_eq!(
            meta_usize_of(&output, "physics_rejected_count"),
            baseline.joint_count()
        );
        assert_eq!(output.joint_count(), baseline.joint_count());
        assert_eq!(output.bone_count(), baseline.bone_count());
        assert_eq!(
            output.metadata["physics_max_penetration"],
            serde_json::json!(0.25)
        );
        assert!(
            output.degraded_flags().contains(&DEGRADED_PHYSICS_REJECTED),
            "got {:?}",
            output.degraded_flags()
        );
        // 层级仍然自洽 —— 这是"不丢关节"这个决定的直接收益
        output.skeleton.validate().expect("skeleton invariants");
    }

    /// 物理 provider 中途故障: `physics_checked_count` 必须等于**实际校验过的条数**
    ///
    /// 若实现图省事写 `checked = joints.len()`, 这条会红: 未送校验的关节会被
    /// 记成"通过", 那是一个会掩盖缺口的记账 bug。
    #[test]
    fn test_g15_physics_failure_reports_actual_checked_count() {
        let cfg = PipelineConfig::default();
        let input = input_for(WEDGE);
        let baseline = run_pipeline(&input, &cfg).expect("baseline");
        let broken = StubPhysics::failing();

        let output =
            run_pipeline_with_providers(&input, &cfg, &ProviderBundle::with_physics(&broken))
                .expect("a provider outage must not fail the pipeline");

        assert_eq!(
            meta_usize_of(&output, "physics_checked_count"),
            0,
            "the stub fails on the very first joint, so zero joints were validated"
        );
        assert_eq!(meta_usize_of(&output, "physics_rejected_count"), 0);
        assert_eq!(
            meta_usize_of(&output, "joint_count"),
            baseline.joint_count()
        );
        let flags = output.degraded_flags();
        assert!(
            flags.contains(&DEGRADED_PHYSICS_PROVIDER_FAILED),
            "got {flags:?}"
        );
        assert!(!flags.contains(&DEGRADED_PHYSICS_SKIPPED));
        let error = output.metadata["physics_error"]
            .as_str()
            .expect("physics_error must be recorded");
        assert!(
            error.contains("UAI-E-3003"),
            "error text must carry the timeout code, got {error:?}"
        );
    }

    /// D-43: 接上 provider 之后仍然必须字节级可复现
    #[test]
    fn test_g15_provider_path_is_deterministic() {
        let cfg = PipelineConfig::default();
        let input = input_for(CYLINDER);
        let joint_count = run_pipeline(&input, &cfg).expect("baseline").joint_count();
        let proposals: Vec<JointProposal> = (0..3)
            .map(|i| JointProposal::new(format!("h{i}"), [0.0, 0.0, 0.0], 0.5, "r"))
            .collect();
        let llm = StubLlm::with_proposals(proposals);
        let physics = StubPhysics::accepting();
        let bundle = ProviderBundle::new(&llm, &physics);

        let first = run_pipeline_with_providers(&input, &cfg, &bundle).expect("first");
        let second = run_pipeline_with_providers(&input, &cfg, &bundle).expect("second");
        assert_eq!(
            serde_json::to_string(&first).expect("serialize"),
            serde_json::to_string(&second).expect("serialize"),
            "provider-backed runs must be byte-identical (D-43)"
        );
        assert_eq!(first.joint_count(), joint_count);
        assert_eq!(meta_usize_of(&first, "physics_checked_count"), joint_count);
    }

    /// 缩放不变性: 交叉核对容差取包围盒对角线的 1%, 因此判定结果不随尺度改变
    #[test]
    fn test_g15_agreement_tolerance_is_scale_invariant() {
        let cfg = PipelineConfig::default();
        let llm = StubLlm::with_proposals(vec![JointProposal::new(
            "centre",
            [0.0, 0.0, 0.0],
            0.5,
            "mesh centre hypothesis",
        )]);
        let input = input_for(WEDGE);
        let base = run_pipeline_with_providers(&input, &cfg, &ProviderBundle::with_llm(&llm))
            .expect("scale 1.0");
        let base_agreed = meta_usize_of(&base, "llm_agreed_count");

        // 同一假设, 网格整体放大 50 倍。容差同步放大 ⇒ 判定不变。
        let scaled_text: String = std::fs::read_to_string(WEDGE)
            .expect("wedge fixture")
            .lines()
            .map(|line| match line.split_whitespace().next() {
                Some("v") => {
                    let c: Vec<f32> = line
                        .split_whitespace()
                        .skip(1)
                        .take(3)
                        .filter_map(|t| t.parse::<f32>().ok())
                        .collect();
                    if c.len() == 3 {
                        format!("v {} {} {}", c[0] * 50.0, c[1] * 50.0, c[2] * 50.0)
                    } else {
                        line.to_string()
                    }
                }
                _ => line.to_string(),
            })
            .collect::<Vec<String>>()
            .join("\n");
        let scaled_input = MeshInput {
            source: crate::mesh::MeshSource::Bytes(scaled_text.into_bytes()),
            format: MeshFormat::OBJ,
            coord_system: crate::mesh::CoordSystem::YUpZForwardRH,
            length_unit: crate::mesh::LengthUnit::Meter,
        };
        let scaled =
            run_pipeline_with_providers(&scaled_input, &cfg, &ProviderBundle::with_llm(&llm))
                .expect("scale 50.0");

        assert_eq!(
            meta_usize_of(&scaled, "llm_agreed_count"),
            base_agreed,
            "agreement must not change when the mesh is scaled 50x (tolerance is a ratio)"
        );
    }
}
