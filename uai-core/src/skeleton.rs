//! # Skeleton 模块
//!
//! Universal Rig 骨架输出的**摘要 DTO**。
//!
//! 完整的骨架产物（关节 / 轴 / DOF / 骨骼层级）在 [`crate::rig::Skeleton`]；
//! 本模块只保留跨阶段传递所需的**最小摘要**。
//!
//! ## 字段语义（由 [`crate::pipeline::run_pipeline_with`] 填充）
//!
//! - `skeleton_id`：**内容寻址**的骨架标识（FNV-1a over 关节位置 / 轴 / DOF / 名称 + 种子）。
//!   它**不**依赖输入文件名或规模 —— 两个同名同规模但几何不同的 mesh
//!   必须得到不同的 ID。
//! - `joint_count`：**导出骨架**的关节数（来自 `Skeleton::joint_count()`）。
//! - `confidence`：最终置信度（来自 [`crate::confidence::Explanation`] 的
//!   `confidence` 字段），落在 `[0, 1]` —— 上游
//!   [`crate::confidence::calculate_confidence`] 已做钳制。
//!
//! 依据 [`UAI-Data-Dictionary` §9.5]。
//!
//! [`UAI-Data-Dictionary` §9.5]: ../../docs/03-detailed-design/UAI-Data-Dictionary.md

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

/// 骨架输出摘要
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigOutput {
    /// 骨架 ID（内容寻址的稳定标识）
    pub skeleton_id: u64,
    /// 关节数（导出骨架的关节总数）
    pub joint_count: u32,
    /// 置信度 `[0, 1]`
    pub confidence: f32,
}

impl RigOutput {
    /// 是否为"高置信"骨架
    pub fn is_high_confidence(&self) -> bool {
        self.confidence >= 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rig_output_high_confidence_threshold() {
        let out = RigOutput {
            skeleton_id: 1,
            joint_count: 2,
            confidence: 0.8,
        };
        assert!(out.is_high_confidence());
        let low = RigOutput {
            skeleton_id: 1,
            joint_count: 0,
            confidence: 0.2,
        };
        assert!(!low.is_high_confidence());
    }

    #[test]
    fn test_rig_output_is_serializable() {
        let out = RigOutput {
            skeleton_id: 42,
            joint_count: 3,
            confidence: 0.5,
        };
        let json = serde_json::to_string(&out).expect("serializable");
        let back: RigOutput = serde_json::from_str(&json).expect("deserializable");
        assert_eq!(out, back);
    }
}
