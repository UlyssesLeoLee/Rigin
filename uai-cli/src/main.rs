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

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use serde::Serialize;
use uai_core::error::UaiError;
use uai_core::observability;
use uai_core::pipeline::{run_pipeline_with, PipelineConfig, PipelineOutput, PipelineProviders};
use uai_core::{Mesh, MeshInput};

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
fn run_pipeline(input: &MeshInput, stage: &str) -> Result<PipelineOutput, ApiResponse<()>> {
    let config = PipelineConfig::default();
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
        Commands::Parse { path } => {
            let input = MeshInput::from_file(&path)?;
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
        }
        Commands::Validate { path } => {
            let input = MeshInput::from_file(&path)?;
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
        }
        Commands::Rig { path, json } => {
            let input = MeshInput::from_file(&path)?;
            let out = match run_pipeline(&input, "rig") {
                Ok(out) => out,
                Err(response) => return exit_with_error(&response),
            };

            if json {
                let response = ApiResponse::success(&out);
                let json = serde_json::to_string_pretty(&response)?;
                println!("{json}");
                return Ok(());
            }

            print_rig_report(&path, &out);
        }
        Commands::Export { path, format, out } => {
            if format != "skeleton" && format != "json" {
                let response: ApiResponse<()> =
                    ApiResponse::error("UAI-E-5002", "unsupported export format", "export");
                eprintln!("Error: unsupported format '{format}' (supported: skeleton, json)");
                eprintln!("{}", serde_json::to_string(&response)?);
                std::process::exit(2);
            }
            let input = MeshInput::from_file(&path)?;
            let out_value = match run_pipeline(&input, "export") {
                Ok(v) => v,
                Err(response) => return exit_with_error(&response),
            };
            // 两种格式**语义不同**（不得产出同一份东西）：
            // - `skeleton` = Universal Rig 子集（CASE-125 期望的导出物）
            // - `json`     = 完整流水线产物（骨架 + 假设 + 置信度 + 分区图）
            let payload = if format == "skeleton" {
                serde_json::to_string_pretty(&out_value.skeleton)?
            } else {
                serde_json::to_string_pretty(&out_value)?
            };
            match out {
                Some(target) => {
                    std::fs::write(&target, payload)?;
                    println!("exported {format} → {}", target.display());
                }
                None => println!("{payload}"),
            }
        }
    }

    Ok(())
}
