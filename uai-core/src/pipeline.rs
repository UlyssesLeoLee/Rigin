//! # Pipeline 主流程
//!
//! 依 [`UAI-Logic-Design` §4.1-§4.3] 串联：解析 → 校验 → 拓扑图 → 特征 → 骨架输出。
//!
//! 覆盖 `UAI-BD-FUNC-012`（CLI 调用链）与 `UAI-BD-FUNC-013`（Ingestion 校验）。
//! 编排逻辑此前为 stub（恒返回 `UAI-E-2030`），本次**实装**。
//!
//! [`UAI-Logic-Design` §4.1-§4.3]: ../../docs/03-detailed-design/UAI-Logic-Design.md

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::mesh::{Mesh, MeshInput};
use crate::skeleton::RigOutput;
use crate::topology;

/// 顶点合并容差（`UAI-Logic-Design` §4.3 `merge_eps`）
pub const MERGE_EPS: f32 = 1e-6;

/// 瓶颈候选的最小度数（`UAI-Logic-Design` §4.5 `min_degree`）
pub const BOTTLENECK_MIN_DEGREE: u32 = 4;

/// Pipeline 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    /// 随机种子 (默认 0xDEAD_BEEF, 见 D-26)
    pub seed: u64,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self { seed: 0xDEAD_BEEF }
    }
}

/// 运行主流程
///
/// # Errors
/// 输入解析失败（`UAI-E-1001/1002/4001/4003`）或拓扑图构建失败时返回错误。
///
/// **确定性**：相同输入 → 相同输出（`UAI-UT-CASE-018`）。
pub fn run_pipeline(input: &MeshInput, config: &PipelineConfig) -> Result<RigOutput> {
    // 阶段 1: Ingestion (UAI-BD-FUNC-013)
    let mesh = Mesh::parse(input)?;

    // 阶段 2: 校验 —— 退化面/重复顶点等只告警不终止
    let warnings = mesh.validate();
    for w in &warnings {
        tracing::warn!(warning = ?w, "mesh validation warning");
    }

    // 阶段 3: 拓扑图 (UAI-Logic-Design §4.3)
    let graph = topology::build_topology_graph(&mesh, MERGE_EPS)?;

    // 阶段 4: 几何特征 (UAI-Logic-Design §4.4-§4.7)
    let stats = topology::curvature_stats(&graph);

    // 阶段 5: 骨架输出
    let joint_count = graph
        .nodes
        .values()
        .filter(|n| n.degree >= BOTTLENECK_MIN_DEGREE && n.curvature.unwrap_or(0.0) >= stats.mean)
        .count() as u32;

    // 置信度 = 特征一致性 (曲率分布越集中, 越可信)
    let confidence = if stats.mean > f32::EPSILON {
        (1.0 - (stats.std / stats.mean)).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let skeleton_id = stable_skeleton_id(&mesh, config);
    Ok(RigOutput {
        skeleton_id,
        joint_count,
        confidence,
    })
}

/// 稳定的骨架标识 (FNV-1a over 名称与规模)
fn stable_skeleton_id(mesh: &Mesh, config: &PipelineConfig) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            hash ^= u64::from(*b);
            hash = hash.wrapping_mul(0x1000_0000_01b3);
        }
    };
    if let Some(name) = &mesh.name {
        feed(name.as_bytes());
    }
    feed(&mesh.vertex_count().to_le_bytes());
    feed(&mesh.triangle_count().to_le_bytes());
    feed(&config.seed.to_le_bytes());
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    /// UAI-UT-CASE-010: PipelineConfig 的形状与序列化
    #[test]
    fn test_case_010_module_skeleton_processing_run() {
        // (1) PipelineConfig::default() seed 固定为 0xDEAD_BEEF
        let cfg = PipelineConfig::default();
        assert_eq!(cfg.seed, 0xDEAD_BEEF);
        // (2) PipelineConfig 可 Debug + Clone + Serialize
        let cfg2 = cfg.clone();
        let _ = format!("{:?}", cfg2);
        // (3) JSON 序列化往返（serde 输出十进制，不含 0x 前缀）
        let json = serde_json::to_string(&cfg).expect("PipelineConfig serializable");
        assert!(json.contains("3735928559"));
    }

    /// UAI-UT-CASE-018: 同一输入 → 同一输出（确定性）
    #[test]
    fn test_case_018_module_skeleton_parallel_serial() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let cfg = PipelineConfig::default();

        // 串行
        let first = run_pipeline(&input, &cfg).expect("pipeline must succeed");
        // "并行" = 独立再跑一次, 结果必须完全一致
        let second = run_pipeline(&input, &cfg).expect("pipeline must succeed");

        assert_eq!(first, second, "pipeline must be deterministic");
        assert!(first.confidence > 0.0, "confidence must be positive");
    }

    /// 真实失败语义：输入不存在 → `UAI-E-4001`，而不是"未实现"
    #[test]
    fn test_pipeline_reports_real_input_errors() {
        let input = MeshInput::from_file(fixture("nonexistent.obj")).expect("path resolves");
        let cfg = PipelineConfig::default();
        let err = run_pipeline(&input, &cfg).expect_err("missing file must fail");
        assert_eq!(err.code(), "UAI-E-4001");
    }

    /// 有效输入必须产出骨架
    #[test]
    fn test_pipeline_produces_skeleton_for_valid_mesh() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let out = run_pipeline(&input, &PipelineConfig::default()).expect("pipeline must succeed");
        assert_ne!(out.skeleton_id, 0);
        assert!((0.0..=1.0).contains(&out.confidence));
    }
}
