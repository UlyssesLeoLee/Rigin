//! # UAI Core: Universal Articulation Intelligence
//!
//! 核心域逻辑 (Core Domain Logic) — 13 个模块的根命名空间。
//!
//! ## 模块清单 (Phase 42-52 程序结构)
//!
//! - [`mesh`]        — 输入解析 + 几何计算 (Phase 13)
//! - [`topology`]    — 拓扑图构建 + 区域划分 (Phase 16-17)
//! - [`topology_features`] — Topology Feature Engine（`UAI-DD-MOD-003` / CASE-021~030）
//! - [`evidence`]    — 结构证据生成 + 特征提取 (Phase 19-20)
//! - [`joint`]       — 关节假设生成 + DOF 表达 (Phase 23)
//! - [`partition`]   — 层级化结构拆分（Structural Grammar）(FUNC-003)
//! - [`retrieval`]   — 向量 + 图联合检索 (FUNC-004)
//! - [`hypothesis`]  — LLM 结构假设生成 + 规则降级 (FUNC-005)
//! - [`dsl`]         — Structural DSL 编译 (FUNC-006)
//! - [`validation`]  — 物理验证编排 (FUNC-007)
//! - [`confidence`]  — 置信度与解释汇总 (FUNC-008)
//! - [`experience`]  — 人工修正录入 + 规律挖掘 (FUNC-009/010)
//! - [`rig`]         — Rig 骨架导出 (FUNC-011)
//! - [`rig_compiler`] — Rig 编译器四段式 + Skeleton/Skinning/Constraint 导出（`UAI-DD-MOD-008` / CASE-071~079）
//! - [`fbx`]         — ASCII FBX 7.4 写出器（`UAI-UT-CASE-125` / B-24）
//! - [`skeleton`]    — 骨架摘要 DTO
//! - [`pipeline`]    — 主流程编排 (Phase 53-58)
//! - [`providers`]   — 4 Provider trait 定义 (Phase 51-58)
//! - [`error`]       — 统一错误类型 `UaiError` (Phase 50)
//! - [`observability`] — 日志 / 追踪初始化 (Phase 51)
//! - [`rig_types`]   — 跨模块共享词表（角色 / 关节类型 / DOF）
//! - [`numeric`]     — 跨模块共享数值转换（饱和转换 / 量化取整）
//! - [`api`]         — MOD-013 API Gateway 域层（请求校验 / 1:1 路由 / run 存储）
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

pub mod api;
pub mod confidence;
pub mod dsl;
pub mod error;
pub mod evidence;
pub mod experience;
pub mod fbx;
pub mod hypothesis;
pub mod joint;
pub mod mesh;
pub mod numeric;
pub mod observability;
pub mod partition;
pub mod pipeline;
pub mod providers;
pub mod retrieval;
pub mod rig;
pub mod rig_compiler;
pub mod rig_types;
pub mod skeleton;
pub mod topology;
pub mod topology_features;
pub mod validation;

// 预留 (PoC 后续实现)
// 注意: 各模块文件内部已带 `#![allow(dead_code)]`,
// 此处**不再**重复标注 (clippy::duplicated_attributes)

pub use error::{ErrorCategory, UaiError};
pub use mesh::{Aabb, Mesh, MeshFormat, MeshInput, MeshSource, Triangle, Vec3};
pub use pipeline::{
    run_pipeline, run_pipeline_with, PipelineConfig, PipelineOutput, PipelineProviders,
    StageRecord, StageStatus,
};
pub use providers::{
    DslCandidate, GraphProvider, LlmError, LlmProvider, MotionProbe, PhysicsError, PhysicsProvider,
    RigHypothesis, ScoredRef, SubgraphQuery, ValidationMetrics, VectorProvider,
};
pub use rig_types::{Dof, JointType, PartRole};
pub use skeleton::RigOutput;
