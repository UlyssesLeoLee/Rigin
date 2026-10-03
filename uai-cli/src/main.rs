//! # UAI CLI
//!
//! 命令行入口: `parse` / `validate` 走单 mesh 工具, `rig` 走完整几何管道
//! (`run_pipeline`), 输出 regions / bones / joints / confidence / bbox 摘要。
//!
//! ## 用法
//!
//! ```bash
//! # 单 mesh 工具
//! uai-cli parse tests/fixtures/cube.obj
//! uai-cli validate tests/fixtures/cube.obj
//!
//! # 完整推理管道 (人读摘要)
//! uai-cli rig tests/fixtures/cube.obj
//! uai-cli rig tests/fixtures/two_boxes.obj
//!
//! # JSON 产物 (可直接 `| jq`)
//! uai-cli rig tests/fixtures/cube.obj --json
//!
//! # 换随机种子 (只影响 skeleton_id, 不影响几何, 见 D-26)
//! uai-cli rig tests/fixtures/cube.obj --seed 42
//!
//! # 调高日志级别看各阶段 span
//! uai-cli --log-level debug rig tests/fixtures/cube.obj
//! ```
//!
//! ## 确定性
//!
//! `rig` 同一输入 + 同一 `--seed` ⇒ 逐字节相同输出 (D-43 / QA-20)。

#![warn(missing_docs)]
#![deny(rust_2018_idioms)]
#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};
use uai_core::observability;
use uai_core::pipeline::run_pipeline;
use uai_core::{Mesh, MeshInput, PipelineConfig};

#[derive(Parser, Debug)]
#[command(
    name = "uai-cli",
    version,
    about = "Universal Articulation Intelligence CLI"
)]
struct Cli {
    /// 日志级别 (error | warn | info | debug | trace); 默认 info
    #[arg(long, global = true, value_name = "LEVEL")]
    log_level: Option<String>,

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
    /// 跑完整推理管道, 从 mesh 推断骨架
    Rig {
        /// 输入文件路径 (OBJ 格式)
        path: String,
        /// 以 JSON 输出完整产物 (默认人读摘要)
        #[arg(long)]
        json: bool,
        /// 随机种子 (只影响 skeleton_id; 默认 0xDEADBEEF, 见 D-26)
        #[arg(long, value_name = "N")]
        seed: Option<u64>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    // `--log-level` 必须在 init 之前落进 RUST_LOG: `observability::init` 用
    // `try_init`, 二次调用会被静默忽略, 补初始化不会改变已生效的级别。
    if let Some(level) = &cli.log_level {
        std::env::set_var("RUST_LOG", level);
    }
    observability::init();

    match cli.command {
        Commands::Parse { path } => {
            let input = MeshInput::from_file(&path)?;
            let mut mesh = Mesh::parse(&input)?;
            let aabb = mesh.aabb();
            println!("Mesh: {}", path);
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
                    println!("  - {:?}", w);
                }
            }
        }
        Commands::Rig { path, json, seed } => {
            let config = PipelineConfig {
                seed: seed.unwrap_or(PipelineConfig::default().seed),
            };
            let input = MeshInput::from_file(&path)?;
            let output = run_pipeline(&input, &config)?;

            if json {
                println!("{}", output.to_json_pretty());
                return Ok(());
            }
            print_rig_summary(&path, &output);
        }
    }

    Ok(())
}

/// 打印人读 rig 摘要
///
/// 计数全部取自 [`RigOutput::stats`](uai_core::skeleton::RigOutput::stats),
/// 与 `--json` 产物同源, 不会出现两套数字。
fn print_rig_summary(path: &str, output: &uai_core::skeleton::RigOutput) {
    let stats = output.stats();
    let skeleton = &output.skeleton;

    println!("Rig: {}", path);
    println!("  skeleton id:  {}", skeleton.id);
    println!("  regions:      {}", stats.region_count);
    println!("  bones:        {}", stats.bone_count);
    println!("  joints:       {}", stats.joint_count);
    println!("  triangles:    {}", stats.total_triangles);
    println!("  confidence:   {:.4}", output.confidence.value);
    println!("  format:       {}", output.format_version);

    let degraded = output.degraded_flags();
    if !degraded.is_empty() {
        println!(
            "  degraded:     {} ({})",
            degraded.len(),
            degraded.join(", ")
        );
    }

    if !skeleton.bones.is_empty() {
        println!("  bone tree:");
        for bone in &skeleton.bones {
            println!(
                "    {} -> {}  len={:.4}",
                bone.name, bone.tail_joint, bone.length
            );
        }
    } else {
        println!("  bone tree:    (empty: mesh inferred as a single rigid region)");
    }
}
