//! # Skeleton 模块 (`PoC` stub)
//!
//! Phase 23: Universal Rig 骨架组装.
//! `PoC` 阶段仅定义最小 `RigOutput` 占位, 实际实装见 [`UAI-Data-Dictionary §9.5`].
//!
//! [`UAI-Data-Dictionary §9.5`]: ../../docs/03-detailed-design/UAI-Data-Dictionary.md

#![allow(dead_code)]
use serde::{Deserialize, Serialize};

/// `PoC` stub: `RigOutput`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RigOutput {
    /// 骨架 ID
    pub skeleton_id: u64,
    /// 关节数 (`PoC` stub)
    pub joint_count: u32,
    /// 置信度 (`PoC` stub)
    pub confidence: f32,
}
