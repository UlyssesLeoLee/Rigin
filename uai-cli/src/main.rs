//! # UAI CLI
//!
//! 命令行入口, PoC 阶段提供最小化的 parse / validate 子命令.
//!
//! ## 用法
//!
//! ```bash
//! uai-cli parse tests/fixtures/cube.obj
//! uai-cli validate tests/fixtures/cube.obj
//! ```

#![warn(missing_docs)]
#![deny(rust_2018_idioms)]
#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};
use uai_core::observability;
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
}

fn main() -> anyhow::Result<()> {
    observability::init();

    let cli = Cli::parse();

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
    }

    Ok(())
}
