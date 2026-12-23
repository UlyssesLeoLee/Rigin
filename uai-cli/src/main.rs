//! # UAI CLI
//!
//! 命令行入口, `PoC` 阶段提供 parse / validate / rig / export 子命令.
//!
//! ## 用法
//!
//! ```bash
//! uai-cli parse tests/fixtures/cube.obj
//! uai-cli validate tests/fixtures/cube.obj
//! uai-cli rig tests/fixtures/cube.obj
//! uai-cli rig tests/fixtures/cube.obj --json
//! uai-cli rig tests/fixtures/cube.obj --seed 42
//! uai-cli export tests/fixtures/cube.obj --format skeleton --out skeleton.json
//! uai-cli export tests/fixtures/cube.obj --format json
//! ```
//!
//! `export --format` 的两种取值**语义不同**：
//! - `skeleton` → **Universal Rig 子集**（骨架 / 关节 / 骨骼 / DOF），即 CASE-125 期望的导出物
//! - `json` → **完整流水线产物**（骨架 ＋ 假设 ＋ 置信度 ＋ 分区图）
//!
//! `rig` 子命令运行**自动绑定主流程**（`uai_core::pipeline::run_pipeline_with`），
//! 输出骨架（关节 / 轴 / DOF / 骨骼层级）与置信度解释。
//!
//! `--seed` 只影响 `skeleton_id`（骨架内容哈希的盐），**不影响**几何结果
//! （D-26）；缺省取 `PipelineConfig::default()` 的 `0xDEAD_BEEF`。
//! `rig` 与 `export` 走同一条流水线，故两者都接受 `--seed` —— 否则同一份
//! 输入在两条子命令下会得到不同的 `skeleton_id`。
//!
//! ## 响应封装（`UAI-DD-MOD-013` / CASE-127）
//!
//! `--json` 输出**三段式**封装：`{ status, data, error }`：
//!
//! - 成功 → `status = "success"`，`data` 有值，`error = null`
//! - 失败 → `status = "error"`，`data = null`，`error = { code, message, stage }`
//!
//! 错误**不 panic**、不打印栈（CASE-129）。

#![warn(missing_docs)]
#![deny(rust_2018_idioms)]
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use clap::{Parser, Subcommand};
use serde::Serialize;
use uai_core::api::{
    AssetType, CorrectRequest, RunStore, StatusRequest, SubmitRequest, SubmitStatus,
};
use uai_core::error::UaiError;
use uai_core::experience::{CorrectionRecord, CorrectionTarget};
use uai_core::fbx::skeleton_to_fbx;
use uai_core::observability;
use uai_core::pipeline::{run_pipeline_with, PipelineConfig, PipelineOutput, PipelineProviders};
use uai_core::{Mesh, MeshInput};

/// run 存储的缺省根目录（相对当前工作目录）
const DEFAULT_STORE: &str = ".uai";

/// `--format fbx` 且未给 `--out` 时的缺省输出文件（`UAI-UT-CASE-125` 期望 `skeleton.fbx`）
const DEFAULT_FBX_OUT: &str = "skeleton.fbx";

#[derive(Parser, Debug)]
#[command(
    name = "uai-cli",
    version,
    about = "Universal Articulation Intelligence CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// 解析 mesh 文件并打印统计
    Parse {
        /// 输入文件路径 (OBJ 格式)
        path: String,
    },
    /// 验证 mesh 完整性 (打印警告)
    Validate {
        /// 输入文件路径
        path: String,
    },
    /// 运行自动绑定流水线并输出骨架
    Rig {
        /// 输入文件路径 (OBJ 格式)
        path: String,
        /// 以 JSON（三段式响应封装）输出完整流水线产物
        #[arg(long)]
        json: bool,
        /// 随机种子（只影响 `skeleton_id`；默认 `0xDEADBEEF`，见 D-26）
        #[arg(long, value_name = "N")]
        seed: Option<u64>,
    },
    /// 导出 Rig 结果（Universal Rig 子集）
    Export {
        /// 输入文件路径 (OBJ 格式)
        path: String,
        /// 导出格式：`skeleton` = Universal Rig 子集（CASE-125）；`json` = 完整流水线产物
        #[arg(long, default_value = "skeleton")]
        format: String,
        /// 输出文件路径（缺省时打印到 stdout）
        #[arg(long)]
        out: Option<PathBuf>,
        /// 随机种子（只影响 `skeleton_id`；默认 `0xDEADBEEF`，见 D-26）
        #[arg(long, value_name = "N")]
        seed: Option<u64>,
    },
    /// 提交资产并受理（`UAI-DD-IF-001` / CASE-121）
    Submit {
        /// 输入文件路径 (OBJ 格式)
        path: String,
        /// 资产类型（MVP 仅 `static_mesh`）
        #[arg(long = "type", default_value = "static_mesh")]
        asset_type: String,
        /// run 存储根目录
        #[arg(long, default_value = DEFAULT_STORE)]
        store: PathBuf,
        /// 以 JSON（三段式响应封装）输出
        #[arg(long)]
        json: bool,
    },
    /// 查询 run 结果（`UAI-DD-IF-002` / CASE-122）
    Status {
        /// run 标识
        run_id: String,
        /// run 存储根目录
        #[arg(long, default_value = DEFAULT_STORE)]
        store: PathBuf,
        /// 以 JSON（三段式响应封装）输出
        #[arg(long)]
        json: bool,
    },
    /// 查询 run 结果（`UAI-DD-IF-004`：`uai status <run_id>` / `uai result <run_id>` 同映 IF-002）
    Result {
        /// run 标识
        run_id: String,
        /// run 存储根目录
        #[arg(long, default_value = DEFAULT_STORE)]
        store: PathBuf,
        /// 以 JSON（三段式响应封装）输出
        #[arg(long)]
        json: bool,
    },
    /// 提交人工修正（`UAI-DD-IF-003` / CASE-123）
    Correct {
        /// 被修正的假设 ID
        hypothesis_id: String,
        /// 修正值
        #[arg(long)]
        value: String,
        /// 结构化原因标签（可重复；作为成功案例时至少要有一个非空标签）
        #[arg(long = "reason-tag")]
        reason_tags: Vec<String>,
        /// 自由文本原因
        #[arg(long)]
        reason_text: Option<String>,
        /// 标记为**非**成功案例（缺省作为成功案例参与规律挖掘统计）
        #[arg(long)]
        rejected: bool,
        /// 标记为最终采纳
        #[arg(long = "final")]
        final_accepted: bool,
        /// 提交者标识（入库前脱敏）
        #[arg(long)]
        by: Option<String>,
        /// 覆盖时间戳（Unix 秒）；缺省取系统时间
        #[arg(long)]
        now: Option<u64>,
        /// run 存储根目录
        #[arg(long, default_value = DEFAULT_STORE)]
        store: PathBuf,
        /// 以 JSON（三段式响应封装）输出
        #[arg(long)]
        json: bool,
    },
    /// 批量提交目录下全部 `.obj`（循环 `UAI-DD-IF-001` / CASE-124）
    BatchSubmit {
        /// 目录路径
        dir: PathBuf,
        /// 资产类型（MVP 仅 `static_mesh`）
        #[arg(long = "type", default_value = "static_mesh")]
        asset_type: String,
        /// run 存储根目录
        #[arg(long, default_value = DEFAULT_STORE)]
        store: PathBuf,
        /// 以 JSON（三段式响应封装）输出
        #[arg(long)]
        json: bool,
    },
    /// 列出人工修正记录（IF-003 的**查询侧**；`AC-05` 的 CLI 入口）
    Corrections {
        /// run 存储根目录
        #[arg(long, default_value = DEFAULT_STORE)]
        store: PathBuf,
        /// 只列出目标类别为 `joint` 或 `region` 的记录
        #[arg(long, value_name = "KIND")]
        kind: Option<String>,
        /// 只列出被接受（成功案例）的记录
        #[arg(long, conflicts_with = "rejected")]
        accepted: bool,
        /// 只列出被拒绝（失败案例）的记录
        #[arg(long)]
        rejected: bool,
        /// 只列出目标标识等于该值的记录（Joint Candidate ID / Region ID）
        #[arg(long, value_name = "ID")]
        target_id: Option<String>,
        /// 只列出记录 ID 等于该值的记录
        #[arg(long, value_name = "ID")]
        id: Option<u64>,
        /// 以 JSON（三段式响应封装）输出
        #[arg(long)]
        json: bool,
    },
}

/// 响应状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ResponseStatus {
    /// 成功
    Success,
    /// 被拒绝（输入不合法）
    Rejected,
    /// 错误
    Error,
}

/// 结构化错误
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ApiError {
    /// 错误码
    pub code: String,
    /// 错误信息
    pub message: String,
    /// 发生阶段
    pub stage: String,
    /// 出错字段名（**仅**字段级校验错误 `UAI-E-1021` 有值）
    ///
    /// 机器消费方不应靠解析 `message` 文本来定位字段 —— 故单独结构化。
    /// 非字段级错误不输出该键（`skip_serializing_if`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
}

/// 三段式响应封装（CASE-127）
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ApiResponse<T> {
    /// 状态
    pub status: ResponseStatus,
    /// 数据
    pub data: Option<T>,
    /// 错误
    pub error: Option<ApiError>,
}

impl<T> ApiResponse<T> {
    /// 成功响应
    pub fn success(data: T) -> Self {
        Self {
            status: ResponseStatus::Success,
            data: Some(data),
            error: None,
        }
    }

    /// 错误响应
    pub fn error(code: &str, message: &str, stage: &str) -> Self {
        Self {
            status: ResponseStatus::Error,
            data: None,
            error: Some(ApiError {
                code: code.to_string(),
                message: message.to_string(),
                stage: stage.to_string(),
                field: None,
            }),
        }
    }
}

/// 把 `UaiError` 映射为结构化错误
fn to_api_error(err: &UaiError, stage: &str) -> ApiError {
    ApiError {
        code: err.code().to_string(),
        message: err.to_string(),
        stage: stage.to_string(),
        // 字段级校验错误必须把 `field` 结构化带出（CASE-126）
        field: match err {
            UaiError::JsonSchemaError { field, .. } => Some(field.clone()),
            _ => None,
        },
    }
}

/// 把 `UaiError` 包装成三段式错误响应（`data = null`，`error` 有值）
fn error_response(err: &UaiError, stage: &str) -> ApiResponse<()> {
    ApiResponse {
        status: ResponseStatus::Error,
        data: None,
        error: Some(to_api_error(err, stage)),
    }
}

/// 打印错误响应并以退出码 2 结束（**不 panic、不打栈**，CASE-129）
fn exit_with_error(response: &ApiResponse<()>) -> anyhow::Result<()> {
    eprintln!("{}", serde_json::to_string(response)?);
    std::process::exit(2);
}

/// 运行主自动绑定流水线（不注入任何 Provider ⇒ 规则驱动降级路径）
///
/// `seed` 只影响 `skeleton_id`（骨架内容哈希的盐），**不影响**几何结果
/// （D-26）；缺省用 `PipelineConfig::default()` 的 `0xDEAD_BEEF`。
fn run_pipeline(
    input: &MeshInput,
    stage: &str,
    seed: Option<u64>,
) -> Result<PipelineOutput, ApiResponse<()>> {
    let mut config = PipelineConfig::default();
    if let Some(seed) = seed {
        config.seed = seed;
    }
    // uai-cli 只依赖 uai-core（域层），不注入任何 Provider：
    // 流水线走**规则驱动降级路径**（无 LLM / 无物理验证）。
    run_pipeline_with(input, &config, &PipelineProviders::default())
        .map_err(|err| error_response(&err, stage))
}

/// 人类可读的骨架摘要
fn print_rig_report(path: &str, out: &PipelineOutput) {
    println!("Rig: {path}");
    println!("  skeleton_id:   {:#018x}", out.skeleton.id);
    println!("  joints:        {}", out.skeleton.joint_count());
    println!("  bones:         {}", out.skeleton.bone_count());
    println!("  total DOF:     {}", out.skeleton.total_dof());
    println!("  regions:       {}", out.part_graph.regions.len());
    println!("  hypotheses:    {}", out.hypotheses.len());
    println!("  confidence:    {:.4}", out.confidence.confidence);
    println!("  reason:        {}", out.confidence.reason);
    for e in &out.confidence.positive_evidence {
        println!("    + {e}");
    }
    for e in &out.confidence.negative_evidence {
        println!("    - {e}");
    }
    if !out.degraded_modes.is_empty() {
        let flags: Vec<&str> = out
            .degraded_modes
            .iter()
            .map(uai_core::rig_types::DegradedMode::as_str)
            .collect();
        println!("  degraded:      {}", flags.join(", "));
    }
    if !out.warnings.is_empty() {
        println!("  warnings:");
        for w in &out.warnings {
            println!("    - {w}");
        }
    }
    for joint in &out.skeleton.joints {
        println!(
            "  joint {:>4}  pos=({:.3}, {:.3}, {:.3})  dof={}  region={:?}",
            joint.id,
            joint.position.x,
            joint.position.y,
            joint.position.z,
            joint.dof.total(),
            joint.region_id
        );
    }
}

fn main() -> anyhow::Result<()> {
    observability::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Parse { path } => cmd_parse(&path),
        Commands::Validate { path } => cmd_validate(&path),
        Commands::Rig { path, json, seed } => cmd_rig(&path, json, seed),
        Commands::Export {
            path,
            format,
            out,
            seed,
        } => cmd_export(&path, &format, out, seed),
        Commands::Submit {
            path,
            asset_type,
            store,
            json,
        } => cmd_submit(&path, &asset_type, &store, json),
        Commands::Status {
            run_id,
            store,
            json,
        } => cmd_status(&run_id, &store, json),
        Commands::Result {
            run_id,
            store,
            json,
        } => cmd_result(&run_id, &store, json),
        Commands::Correct {
            hypothesis_id,
            value,
            reason_tags,
            reason_text,
            rejected,
            final_accepted,
            by,
            now,
            store,
            json,
        } => cmd_correct(CorrectArgs {
            hypothesis_id,
            value,
            reason_tags,
            reason_text,
            rejected,
            final_accepted,
            by,
            now,
            store,
            json,
        }),
        Commands::BatchSubmit {
            dir,
            asset_type,
            store,
            json,
        } => cmd_batch_submit(&dir, &asset_type, &store, json),
        Commands::Corrections {
            store,
            kind,
            accepted,
            rejected,
            target_id,
            id,
            json,
        } => cmd_corrections(CorrectionsArgs {
            store,
            kind,
            accepted,
            rejected,
            target_id,
            id,
            json,
        }),
    }
}

/// `parse` 子命令：解析网格并打印基本统计
fn cmd_parse(path: &str) -> anyhow::Result<()> {
    let input = MeshInput::from_file(path)?;
    let mut mesh = Mesh::parse(&input)?;
    let aabb = mesh.aabb();
    println!("Mesh: {path}");
    println!("  vertices:   {}", mesh.vertex_count());
    println!("  triangles:  {}", mesh.triangle_count());
    println!(
        "  AABB min:   [{:.3}, {:.3}, {:.3}]",
        aabb.min.x, aabb.min.y, aabb.min.z
    );
    println!(
        "  AABB max:   [{:.3}, {:.3}, {:.3}]",
        aabb.max.x, aabb.max.y, aabb.max.z
    );
    println!("  AABB vol:   {:.4}", aabb.volume());
    Ok(())
}

/// `validate` 子命令：打印网格校验警告
fn cmd_validate(path: &str) -> anyhow::Result<()> {
    let input = MeshInput::from_file(path)?;
    let mesh = Mesh::parse(&input)?;
    let warnings = mesh.validate();
    if warnings.is_empty() {
        println!("✓ Mesh clean: no warnings");
    } else {
        println!("⚠ {} warning(s):", warnings.len());
        for w in &warnings {
            println!("  - {w:?}");
        }
    }
    Ok(())
}

/// `rig` 子命令：跑主自动绑定流水线
fn cmd_rig(path: &str, json: bool, seed: Option<u64>) -> anyhow::Result<()> {
    let input = MeshInput::from_file(path)?;
    let out = match run_pipeline(&input, "rig", seed) {
        Ok(out) => out,
        Err(response) => return exit_with_error(&response),
    };

    if json {
        let response = ApiResponse::success(&out);
        let json = serde_json::to_string_pretty(&response)?;
        println!("{json}");
        return Ok(());
    }

    print_rig_report(path, &out);
    Ok(())
}

/// `export` 子命令：`skeleton`（Universal Rig 子集）/ `json`（完整产物）/ `fbx`（ASCII FBX 7.4）
fn cmd_export(
    path: &str,
    format: &str,
    out: Option<PathBuf>,
    seed: Option<u64>,
) -> anyhow::Result<()> {
    if format != "skeleton" && format != "json" && format != "fbx" {
        let response: ApiResponse<()> =
            ApiResponse::error("UAI-E-5002", "unsupported export format", "export");
        eprintln!("Error: unsupported format '{format}' (supported: skeleton, json, fbx)");
        eprintln!("{}", serde_json::to_string(&response)?);
        std::process::exit(2);
    }
    let input = MeshInput::from_file(path)?;
    let out_value = match run_pipeline(&input, "export", seed) {
        Ok(v) => v,
        Err(response) => return exit_with_error(&response),
    };
    // 三种格式**语义不同**（不得产出同一份东西）：
    // - `skeleton` = Universal Rig 子集（JSON）
    // - `json`     = 完整流水线产物（骨架 + 假设 + 置信度 + 分区图）
    // - `fbx`      = ASCII FBX 7.4 骨架文件（CASE-125 期望的 `skeleton.fbx`）
    let payload = match format {
        "skeleton" => serde_json::to_string_pretty(&out_value.skeleton)?,
        "json" => serde_json::to_string_pretty(&out_value)?,
        _ => skeleton_to_fbx(&out_value.skeleton),
    };
    // FBX 是**文件格式**：CASE-125 期望产出本地文件 `skeleton.fbx`，
    // 故未给 `--out` 时默认写当前目录的 `skeleton.fbx`（其余格式仍走 stdout）。
    let default_target = if format == "fbx" {
        Some(PathBuf::from(DEFAULT_FBX_OUT))
    } else {
        None
    };
    match out.or(default_target) {
        Some(target) => {
            std::fs::write(&target, payload)?;
            println!("exported {format} → {}", target.display());
        }
        None => println!("{payload}"),
    }
    Ok(())
}

/// `submit` 子命令（IF-001 资产提交）
fn cmd_submit(path: &str, asset_type: &str, store: &Path, json: bool) -> anyhow::Result<()> {
    let asset_type = match parse_asset_type(asset_type) {
        Ok(v) => v,
        Err(err) => return fail(&error_response(&err, "submit"), json),
    };
    let mut run_store = match RunStore::open(store) {
        Ok(s) => s,
        Err(err) => return fail(&error_response(&err, "submit"), json),
    };
    let request = SubmitRequest {
        asset_content_ref: path.to_string(),
        asset_type: Some(asset_type),
        processing_options: None,
    };
    let response = match run_store.submit(&request, &PipelineProviders::default()) {
        Ok(r) => r,
        Err(err) => return fail(&error_response(&err, "submit"), json),
    };

    if json {
        let envelope = ApiResponse::success(&response);
        println!("{}", serde_json::to_string_pretty(&envelope)?);
        return Ok(());
    }
    println!("Submit: {path}");
    println!("  run_id:  {}", response.run_id);
    println!("  status:  {}", submit_status_str(response.status));
    if let Some(reason) = &response.reject_reason {
        println!("  reason:  {reason}");
    }
    Ok(())
}

/// `status` 子命令（IF-002 结果查询）
fn cmd_status(run_id: &str, store: &Path, json: bool) -> anyhow::Result<()> {
    query_run(run_id, store, json, "status")
}

/// `result` 子命令（`UAI-DD-IF-004`：与 `status` 同映 IF-002）
fn cmd_result(run_id: &str, store: &Path, json: bool) -> anyhow::Result<()> {
    query_run(run_id, store, json, "result")
}

/// 查询 run 结果并输出（`status` / `result` 共用）
fn query_run(run_id: &str, store: &Path, json: bool, command: &str) -> anyhow::Result<()> {
    let run_store = match RunStore::open(store) {
        Ok(s) => s,
        Err(err) => return fail(&error_response(&err, command), json),
    };
    let response = match run_store.status(&StatusRequest {
        run_id: run_id.to_string(),
    }) {
        Ok(r) => r,
        Err(err) => return fail(&error_response(&err, command), json),
    };

    if json {
        let envelope = ApiResponse::success(&response);
        println!("{}", serde_json::to_string_pretty(&envelope)?);
        return Ok(());
    }
    println!("Run: {run_id}");
    println!("  state:        {:?}", response.status);
    println!("  hypotheses:   {}", response.hypotheses.len());
    println!("  validations:  {}", response.validation_reports.len());
    if let Some(confidence) = &response.confidence_data {
        println!("  confidence:   {:.4}", confidence.confidence);
    }
    println!(
        "  stages:       {} (1-10, UAI-POC-EXIT-006)",
        response.processing_run.stage_timeline.len()
    );
    if !response.degraded_mode_flags.is_empty() {
        println!(
            "  degraded:     {}",
            response.degraded_mode_flags.join(", ")
        );
    }
    if let Some(reason) = &response.reject_reason {
        println!("  reason:       {reason}");
    }
    Ok(())
}

/// `correct` 子命令的参数（聚合为结构体，避免 10 参数函数触发 `too_many_arguments`）
struct CorrectArgs {
    /// 目标假设 ID
    hypothesis_id: String,
    /// 修正值
    value: String,
    /// 原因标签（可重复）
    reason_tags: Vec<String>,
    /// 原因自由文本
    reason_text: Option<String>,
    /// 该修正是否被拒绝（`--rejected`）
    rejected: bool,
    /// 是否最终采纳（`--final`）
    final_accepted: bool,
    /// 修正人
    by: Option<String>,
    /// 时间戳覆盖（可复现记录）
    now: Option<u64>,
    /// run 存储根目录
    store: PathBuf,
    /// 是否输出结构化 JSON
    json: bool,
}

/// `correct` 子命令（IF-003 人工修正提交）
fn cmd_correct(args: CorrectArgs) -> anyhow::Result<()> {
    let CorrectArgs {
        hypothesis_id,
        value,
        reason_tags,
        reason_text,
        rejected,
        final_accepted,
        by,
        now,
        store,
        json,
    } = args;
    let mut run_store = match RunStore::open(&store) {
        Ok(s) => s,
        Err(err) => return fail(&error_response(&err, "correct"), json),
    };
    let request = CorrectRequest {
        hypothesis_id: hypothesis_id.clone(),
        corrected_value: value,
        reason_tags,
        reason_text,
        accepted: !rejected,
        final_accepted,
        corrected_by: by,
    };
    let response = match run_store.correct(&request, now.unwrap_or_else(now_unix)) {
        Ok(r) => r,
        Err(err) => return fail(&error_response(&err, "correct"), json),
    };

    if json {
        let envelope = ApiResponse::success(&response);
        println!("{}", serde_json::to_string_pretty(&envelope)?);
        return Ok(());
    }
    println!("Correction: {}", response.correction_id);
    println!("  hypothesis:  {hypothesis_id}");
    println!("  accepted:    {}", response.accepted);
    Ok(())
}

/// `corrections` 子命令的参数（聚合为结构体，仿 `CorrectArgs` 的仓风）
struct CorrectionsArgs {
    /// run 存储根目录
    store: PathBuf,
    /// 目标类别过滤（`joint` / `region`）
    kind: Option<String>,
    /// 只列被接受（成功案例）的记录
    accepted: bool,
    /// 只列被拒绝（失败案例）的记录
    rejected: bool,
    /// 目标标识过滤
    target_id: Option<String>,
    /// 记录 ID 过滤
    id: Option<u64>,
    /// 是否输出结构化 JSON
    json: bool,
}

/// `corrections` 子命令的 JSON 数据体
///
/// `total` 是**过滤后**的条数，`store_total` 是**过滤前**存储内的总条数
/// —— 两者并存可让调用方区分「没有记录」与「被过滤掉了」。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CorrectionsPayload {
    /// 过滤后命中的记录条数
    pub total: usize,
    /// 存储内的记录总条数（过滤前）
    pub store_total: usize,
    /// 命中的修正记录（恒按 `id` 升序）
    pub records: Vec<CorrectionRecord>,
}

/// 解析 `--kind` 取值（`joint` / `region`）
fn parse_correction_kind(raw: &str) -> Result<CorrectionTarget, UaiError> {
    match raw {
        "joint" => Ok(CorrectionTarget::JointCandidate),
        "region" => Ok(CorrectionTarget::Region),
        other => Err(UaiError::JsonSchemaError {
            field: "kind".to_string(),
            reason: format!("unsupported value '{other}' (supported: joint, region)"),
        }),
    }
}

/// `corrections` 子命令（IF-003 的**查询侧**：列出人工修正记录）
///
/// 只读路径：`RunStore::open` → `experience().records()`。
/// **不需要任何 Provider**（列举不跑流水线），故与 `correct` 的写路径互不依赖。
fn cmd_corrections(args: CorrectionsArgs) -> anyhow::Result<()> {
    let CorrectionsArgs {
        store,
        kind,
        accepted,
        rejected,
        target_id,
        id,
        json,
    } = args;

    let target_kind = match kind.as_deref() {
        None => None,
        Some(raw) => match parse_correction_kind(raw) {
            Ok(k) => Some(k),
            Err(err) => return fail(&error_response(&err, "corrections"), json),
        },
    };

    let run_store = match RunStore::open(&store) {
        Ok(s) => s,
        Err(err) => return fail(&error_response(&err, "corrections"), json),
    };
    let all = run_store.experience().records();
    let records: Vec<CorrectionRecord> = all
        .iter()
        .filter(|r| target_kind.is_none_or(|k| r.target_kind == k))
        .filter(|r| !accepted || r.accepted)
        .filter(|r| !rejected || !r.accepted)
        .filter(|r| target_id.as_ref().is_none_or(|t| &r.target_id == t))
        .filter(|r| id.is_none_or(|wanted| r.id == wanted))
        .cloned()
        .collect();
    let payload = CorrectionsPayload {
        total: records.len(),
        store_total: all.len(),
        records,
    };

    if json {
        let envelope = ApiResponse::success(&payload);
        println!("{}", serde_json::to_string_pretty(&envelope)?);
        return Ok(());
    }
    println!("Corrections: {} / {}", payload.total, payload.store_total);
    for record in &payload.records {
        println!(
            "  #{:<4} {:<14} {:<20} accepted={:<5} {}",
            record.id,
            format!("{:?}", record.target_kind),
            record.target_id,
            record.accepted,
            record.condition_signature
        );
    }
    Ok(())
}

/// `batch-submit` 子命令（循环 IF-001；**单条失败不中断**其余）
fn cmd_batch_submit(dir: &Path, asset_type: &str, store: &Path, json: bool) -> anyhow::Result<()> {
    let asset_type = match parse_asset_type(asset_type) {
        Ok(v) => v,
        Err(err) => return fail(&error_response(&err, "batch-submit"), json),
    };
    let mut run_store = match RunStore::open(store) {
        Ok(s) => s,
        Err(err) => return fail(&error_response(&err, "batch-submit"), json),
    };
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(err) => return fail(&error_response(&UaiError::from(err), "batch-submit"), json),
    };
    // 按路径排序 ⇒ 提交顺序**确定**（规格允许顺序或并行，本实现取顺序）
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("obj"))
        .collect();
    paths.sort();

    let requests: Vec<SubmitRequest> = paths
        .iter()
        .map(|p| SubmitRequest {
            asset_content_ref: p.display().to_string(),
            asset_type: Some(asset_type),
            processing_options: None,
        })
        .collect();
    let results = run_store.batch_submit(&requests, &PipelineProviders::default());

    let items: Vec<BatchItem> = paths
        .iter()
        .zip(results)
        .map(|(path, result)| match result {
            Ok(response) => BatchItem {
                path: path.display().to_string(),
                ok: true,
                run_id: Some(response.run_id),
                status: Some(submit_status_str(response.status).to_string()),
                error: None,
            },
            Err(err) => BatchItem {
                path: path.display().to_string(),
                ok: false,
                run_id: None,
                status: None,
                error: Some(err.to_string()),
            },
        })
        .collect();
    let failed = items.iter().filter(|i| !i.ok).count();

    if json {
        let envelope = ApiResponse::success(&items);
        println!("{}", serde_json::to_string_pretty(&envelope)?);
    } else {
        println!("Batch: {} asset(s) from {}", items.len(), dir.display());
        for item in &items {
            if item.ok {
                println!(
                    "  ✓ {}  run_id={}  status={}",
                    item.path,
                    item.run_id.as_deref().unwrap_or("-"),
                    item.status.as_deref().unwrap_or("-")
                );
            } else {
                println!(
                    "  ✗ {}  {}",
                    item.path,
                    item.error.as_deref().unwrap_or("unknown error")
                );
            }
        }
        if failed > 0 {
            println!("  {failed} of {} failed", items.len());
        }
    }
    // 有失败条目 ⇒ 非零退出（否则"全部失败却退出 0"会误导调用方）
    if failed > 0 {
        std::process::exit(1);
    }
    Ok(())
}

/// 批量提交的逐条结果（`--json` 时序列化）
#[derive(Debug, Clone, Serialize)]
struct BatchItem {
    /// 资产路径
    path: String,
    /// 是否受理成功
    ok: bool,
    /// run 标识（成功时）
    run_id: Option<String>,
    /// 受理状态（成功时）
    status: Option<String>,
    /// 错误信息（失败时）
    error: Option<String>,
}

/// 受理状态的小写字面量
fn submit_status_str(status: SubmitStatus) -> &'static str {
    match status {
        SubmitStatus::Accepted => "accepted",
        SubmitStatus::Rejected => "rejected",
    }
}

/// 解析资产类型字面量（不合法 ⇒ `UAI-E-1021`，**不进入内部模块**）
fn parse_asset_type(raw: &str) -> Result<AssetType, UaiError> {
    AssetType::parse(raw).ok_or_else(|| UaiError::JsonSchemaError {
        field: "asset_type".to_string(),
        reason: format!("unsupported value '{raw}' (supported: static_mesh)"),
    })
}

/// 当前 Unix 秒
///
/// **仅 CLI 层使用**：核心逻辑禁时间源（`lib.rs` 设计原则），
/// 故时间戳由调用方注入；`correct --now` 可覆盖以获得可复现记录。
fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// 按 `--json` 开关选择错误出口
///
/// - `--json` ⇒ 只输出结构化信封（机器可读，不混入散文）
/// - 否则 ⇒ 只输出一行友好提示（CASE-129：非 panic、不打栈）
fn fail(response: &ApiResponse<()>, json: bool) -> anyhow::Result<()> {
    if json {
        exit_with_error(response)
    } else {
        exit_with_friendly_error(response)
    }
}

/// 打印**友好**错误并以退出码 2 结束（CASE-129）
///
/// stderr 只有一行 `Error: <message>`，**不 panic、不打栈**。
fn exit_with_friendly_error(response: &ApiResponse<()>) -> anyhow::Result<()> {
    let message = response
        .error
        .as_ref()
        .map_or("unknown error", |e| e.message.as_str());
    eprintln!("Error: {message}");
    std::process::exit(2);
}

#[cfg(test)]
mod tests {
    //! 三段式响应封装的**单元级**契约（CASE-127）。
    //!
    //! 端到端形态由 `tests/cli_integration.rs` 覆盖；本模块钉住**封装本身**的不变量：
    //! `data` / `error` 互斥、`status` 的序列化字面量、错误码与 stage 的保真映射。

    use super::{error_response, to_api_error, ApiResponse, ResponseStatus};
    use uai_core::error::UaiError;

    /// `status` 必须序列化为**全小写**字面量（`#[serde(rename_all = "lowercase")]`）。
    ///
    /// 契约来自 CASE-127 的 `{status: Success|Error}` 表述；若序列化改成 `Debug` 形态
    /// （`"Success"`），消费方按小写解析会静默失配 —— 本测试即该防线的钉子。
    #[test]
    fn test_response_status_serializes_lowercase() {
        let success = serde_json::to_string(&ResponseStatus::Success).expect("serialize");
        let error = serde_json::to_string(&ResponseStatus::Error).expect("serialize");
        let rejected = serde_json::to_string(&ResponseStatus::Rejected).expect("serialize");
        assert_eq!(success, "\"success\"");
        assert_eq!(error, "\"error\"");
        assert_eq!(rejected, "\"rejected\"");
    }

    /// 成功响应：`data` 有值且 `error` 必须为 `None`（互斥性）。
    #[test]
    fn test_success_response_has_data_and_no_error() {
        let response = ApiResponse::success(42_u32);
        assert_eq!(response.status, ResponseStatus::Success);
        assert_eq!(response.data, Some(42));
        assert!(
            response.error.is_none(),
            "success response must not carry an error"
        );
    }

    /// 错误响应：`data` 必须为 `None`，`error` 三字段齐备（互斥性）。
    #[test]
    fn test_error_response_has_no_data_and_structured_error() {
        let response: ApiResponse<u32> = ApiResponse::error("UAI-E-5002", "bad format", "export");
        assert_eq!(response.status, ResponseStatus::Error);
        assert!(
            response.data.is_none(),
            "error response must not carry data"
        );
        let error = response.error.expect("error response must carry an error");
        assert_eq!(error.code, "UAI-E-5002");
        assert_eq!(error.message, "bad format");
        assert_eq!(error.stage, "export");
    }

    /// `to_api_error` 必须**保真**映射 `UaiError` 的错误码与 stage。
    ///
    /// 若实现把 code 写死或丢掉 stage，本测试变红。
    #[test]
    fn test_to_api_error_preserves_code_and_stage() {
        let err = UaiError::EmptyMesh {
            reason: "no vertices".into(),
        };
        let api = to_api_error(&err, "rig");
        assert_eq!(
            api.code,
            err.code(),
            "error code must be taken from the UaiError, not hardcoded"
        );
        assert_eq!(api.stage, "rig");
        assert!(
            api.message.contains(err.code()),
            "message must carry the catalog code for human readers: {}",
            api.message
        );
    }

    /// `error_response` 必须把 `UaiError` 包成 `data = null` 的三段式错误。
    #[test]
    fn test_error_response_wraps_uai_error_into_three_part_envelope() {
        let err = UaiError::EmptyMesh {
            reason: "no vertices".into(),
        };
        let response = error_response(&err, "export");
        assert_eq!(response.status, ResponseStatus::Error);
        assert!(response.data.is_none());
        let api = response.error.expect("must carry an error");
        assert_eq!(api.code, err.code());
        assert_eq!(api.stage, "export");
    }

    /// 序列化后的错误封装必须**恰好**三段，且 `data` 落到 JSON `null`。
    #[test]
    fn test_error_envelope_serializes_to_exactly_three_keys() {
        let err = UaiError::EmptyMesh {
            reason: "no vertices".into(),
        };
        let response = error_response(&err, "rig");
        let value: serde_json::Value =
            serde_json::to_value(&response).expect("envelope must serialize");
        let obj = value.as_object().expect("envelope must be an object");
        assert_eq!(
            obj.len(),
            3,
            "envelope must have exactly status/data/error, got {:?}",
            obj.keys().collect::<Vec<_>>()
        );
        assert!(obj["data"].is_null(), "data must serialize as null");
        assert_eq!(obj["status"], "error");
        assert!(obj["error"].is_object(), "error must serialize as object");
    }

    /// 字段级校验错误必须把 `field` **结构化**带出（CASE-126）。
    ///
    /// 机器消费方不应靠解析 `message` 文本来定位出错字段。
    #[test]
    fn test_field_level_error_exposes_structured_field() {
        let err = UaiError::JsonSchemaError {
            field: "asset_type".into(),
            reason: "required".into(),
        };
        let api = to_api_error(&err, "submit");
        assert_eq!(
            api.field.as_deref(),
            Some("asset_type"),
            "field-level errors must carry a structured field name"
        );
        let value = serde_json::to_value(&api).expect("ApiError must serialize");
        assert_eq!(value["field"], "asset_type");
    }

    /// 非字段级错误**不得**输出 `field` 键。
    ///
    /// 否则消费方会误以为存在可定位的字段（把"文件不存在"读成"某字段不合法"）。
    #[test]
    fn test_non_field_error_omits_field_key() {
        let err = UaiError::FileNotFound {
            path: "x.obj".into(),
        };
        let api = to_api_error(&err, "submit");
        assert!(api.field.is_none(), "non-field errors must not set field");
        let value = serde_json::to_value(&api).expect("ApiError must serialize");
        assert!(
            value.get("field").is_none(),
            "non-field errors must not emit a `field` key, got {value}"
        );
    }
}
