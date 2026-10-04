//! # Pipeline 主流程 (`PoC` stub)
//!
//! `PoC` 阶段仅定义 trait 和配置, 实际编排逻辑在路径 C 启动后实装.

#![allow(dead_code)]

use crate::error::Result;
use crate::mesh::MeshInput;
use serde::{Deserialize, Serialize};

/// Pipeline 配置 (`PoC` stub)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    /// 随机种子 (默认 0xDEADBEEF, 见 D-26)
    pub seed: u64,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self { seed: 0xDEAD_BEEF }
    }
}

/// `PoC` stub: 当前返回 `EmptyMesh` 错误
pub fn run_pipeline(
    _input: &MeshInput,
    _config: &PipelineConfig,
) -> Result<crate::skeleton::RigOutput> {
    Err(crate::error::UaiError::EmptyMesh {
        reason: "pipeline not yet implemented (PoC stub)".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::MeshInput;

    // ============================================================
    // UAI-UT-001 (UAI-Unit-Test-Design.md v0.1) module_skeleton 占位
    //   CASE 010, 018 落在 pipeline.rs (MOD-001 Ingestion & MOD-002 Geometry)
    //   业务实装在 V1+ (Phase 53-58), 此处验证 API 形状 + 现有 stub 行为
    // ============================================================

    /// UAI-UT-CASE-010: `IngestResultEmitter` 写入 `ProcessingRun` (`module_skeleton`)
    ///
    /// per UAI-UT-001 §MOD-001 CASE-010 (contract)
    /// 已知缺口: `IngestResultEmitter` / `ProcessingRun` / `ProcessingRunStore` trait
    /// 在 V1+ (UAI-DD-MOD-001 + UAI-DD-DATA-§3.7); `PoC` 阶段 pipeline.rs 仅有
    /// `PipelineConfig` + `run_pipeline` stub, 此处验证 API 形状
    #[test]
    fn test_case_010_module_skeleton_processing_run() {
        // (1) PipelineConfig::default() seed 固定为 0xDEADBEEF
        let cfg = PipelineConfig::default();
        assert_eq!(cfg.seed, 0xDEAD_BEEF);
        // (2) PipelineConfig 可 Debug + Clone + Serialize
        let cfg2 = cfg.clone();
        let _ = format!("{cfg2:?}");
        // (3) JSON 序列化往返
        let json = serde_json::to_string(&cfg).expect("PipelineConfig serializable");
        assert!(json.contains("0xdeadbeef") || json.contains("3735928559"));
    }

    /// UAI-UT-CASE-018: 并行执行与串行结果一致 (`module_skeleton`)
    ///
    /// per UAI-UT-001 §MOD-002 CASE-018 (contract)
    /// 已知缺口: 并行 (rayon) vs 串行一致性验证在 V1+ (UAI-NFR-PERF-003);
    /// `PoC` 阶段 `run_pipeline` 始终返回 stub Err, 验证调用不 panic
    #[test]
    fn test_case_018_module_skeleton_parallel_serial() {
        let input =
            MeshInput::from_file("../tests/fixtures/cube.obj").expect("cube.obj must be present");
        let cfg = PipelineConfig::default();
        // PoC stub: 始终返回 EmptyMesh 错误
        let result = run_pipeline(&input, &cfg);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, crate::error::UaiError::EmptyMesh { .. }));
    }
}
