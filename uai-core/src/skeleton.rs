//! # Skeleton 模块
//!
//! Universal Rig 骨架组装 (Phase 23)。
//!
//! 依 `UAI-Logic-Design` §4.3-§4.10 串联后的**骨架输出契约**。
//! 字段语义由 [`crate::pipeline::run_pipeline`] 填充：
//! - `skeleton_id`：由 mesh 名称与规模派生的**稳定**标识（FNV-1a）
//! - `joint_count`：满足 §4.5 瓶颈启发式（度数 ≥ 4 且曲率 ≥ 均值）的节点数
//! - `confidence`：曲率分布一致性（`1 - std/mean`），落在 `[0, 1]`
//!
//! 依据 [`UAI-Data-Dictionary` §9.5]。

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

/// 骨架输出
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigOutput {
    /// 骨架 ID（稳定标识）
    pub skeleton_id: u64,
    /// 关节数（瓶颈候选数）
    pub joint_count: u32,
    /// 置信度 `[0, 1]`（曲率分布一致性）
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
