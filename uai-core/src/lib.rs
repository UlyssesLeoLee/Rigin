//! # UAI Core: Universal Articulation Intelligence
//!
//! 核心域逻辑 (Core Domain Logic) — 13 个模块的根命名空间。
//!
//! ## 模块清单 (Phase 42-52 程序结构)
//!
//! - [`mesh`]        — 输入解析 + 几何计算 (Phase 13)
//! - [`topology`]    — 拓扑图构建 + 区域划分 (Phase 16-17)
//! - [`evidence`]    — 结构证据生成 + 特征提取 (Phase 19-20)
//! - [`joint`]       — 关节假设生成 + DOF 表达 (Phase 23)
//! - [`skeleton`]    — Universal Rig 骨架组装 (Phase 23)
//! - [`pipeline`]    — 主流程编排 (Phase 53-58)
//! - [`providers`]   — 4 Provider trait 定义 (Phase 51-58)
//! - [`error`]       — 统一错误类型 `UaiError` (Phase 50)
//! - [`observability`] — 日志 / 追踪初始化 (Phase 51)
//!
//! ## 设计原则 (ADR-001/005/006)
//!
//! - **Rust 优先**: 仅 `unsafe` 由第三方 crate 内部使用
//! - **thiserror 错误**: 库内用 `UaiError` 枚举 (ADR-005)
//! - **同步执行**: `PoC` 阶段无 tokio (ADR-006); rayon 局部并行
//! - **确定性**: `BTreeMap` 而非 `HashMap` (D-43)
//!
//! ## `PoC` 退出准则
//!
//! AC-01 (结构证据生成) 通过即视为 `PoC` 阶段退出, 详见 `UAI-ST-001 §7`。

#![warn(missing_docs)]
#![deny(rust_2018_idioms)]
#![forbid(unsafe_code)]

pub mod error;
pub mod mesh;
pub mod observability;
pub mod pipeline;
pub mod providers;
pub mod skeleton;
pub mod topology;

pub mod evidence;
pub mod joint;

pub use error::{ErrorCategory, UaiError};
pub use mesh::{Aabb, Mesh, MeshFormat, MeshInput, MeshSource, Triangle, Vec3};
pub use pipeline::{
    run_pipeline, run_pipeline_on_mesh, run_pipeline_on_mesh_with_providers,
    run_pipeline_with_options, run_pipeline_with_options_and_providers,
    run_pipeline_with_providers, GeometryOptionsBundle, PipelineConfig, ProviderBundle,
    DEGRADED_LLM_PROVIDER_FAILED, DEGRADED_LLM_SEAM_PENDING, DEGRADED_PHYSICS_PROVIDER_FAILED,
    DEGRADED_PHYSICS_REJECTED,
};
pub use skeleton::{RigOutput, RigStats, Skeleton};
pub use topology::{Region, RegionId, TopologyGraph, TopologyOptions};
