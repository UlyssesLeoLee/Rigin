//! # UAI Mock Providers
//!
//! 4 类外部 Provider 的 Mock 实现 (`PoC` 阶段):
//! - [`MockLlmProvider`] — LLM 推理 (YAML 驱动)
//! - [`MockPhysicsProvider`] — 物理验证 (位姿检查)
//! - [`InMemoryVectorProvider`] — 向量检索 (brute-force L2)
//! - [`PetgraphGraphProvider`] — 图查询 (petgraph 后端)
//!
//! 详见 [`UAI-MOCK-001`](../UAI-Mock-Test-Project-Design.md) 和 [`UAI-Tech-001 §9-§10`](../UAI-Technology-Selection.md).

#![warn(missing_docs)]
#![deny(rust_2018_idioms)]
#![forbid(unsafe_code)]

// PoC 阶段: 占位模块, 后续按需实装
