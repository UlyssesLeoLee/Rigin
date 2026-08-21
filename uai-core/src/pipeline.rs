//! # Pipeline 主流程 (PoC stub)
//!
//! PoC 阶段仅定义 trait 和配置, 实际编排逻辑在路径 C 启动后实装.

#![allow(dead_code)]

use crate::error::Result;
use crate::mesh::MeshInput;
use serde::{Deserialize, Serialize};

/// Pipeline 配置 (PoC stub)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    /// 随机种子 (默认 0xDEADBEEF, 见 D-26)
    pub seed: u64,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self { seed: 0xDEADBEEF }
    }
}

/// PoC stub: 当前返回 EmptyMesh 错误
pub fn run_pipeline(_input: &MeshInput, _config: &PipelineConfig) -> Result<crate::skeleton::RigOutput> {
    Err(crate::error::UaiError::EmptyMesh {
        reason: "pipeline not yet implemented (PoC stub)".into(),
    })
}
