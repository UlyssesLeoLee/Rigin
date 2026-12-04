//! # Joint 模块
//!
//! 依 [`UAI-Logic-Design` §4.10] 实现关节假设生成，并提供
//! §4.10 依赖的**中轴结构**抽取（`MedialStructureExtractor`）。
//!
//! 覆盖 `UAI-UT-001` 的 CASE-017（此前为 `#[ignore]` 占位，现为实断言）。
//!
//! [`UAI-Logic-Design` §4.10]: ../../docs/03-detailed-design/UAI-Logic-Design.md

#![allow(dead_code)]

use crate::mesh::Vec3;
use crate::topology::{self, MedialSummary, NodeId, TopologyGraph};

/// 中轴结构（沿主轴的半径剖面）
#[derive(Debug, Clone, PartialEq)]
pub struct MedialStructure {
    /// 中轴方向
    pub axis: Vec3,
    /// 各切片的中轴半径
    pub radii: Vec<f32>,
    /// 摘要统计
    pub summary: MedialSummary,
}

/// 中轴结构抽取器（`UAI-UT-001` CASE-017）
#[derive(Debug, Clone, Copy, Default)]
pub struct MedialStructureExtractor {
    /// 切片数
    pub slices: usize,
}

impl MedialStructureExtractor {
    /// 新建（默认 8 个切片）
    pub fn new() -> Self {
        Self { slices: 8 }
    }

    /// 指定切片数
    pub fn with_slices(slices: usize) -> Self {
        Self { slices }
    }

    /// 抽取中轴结构
    ///
    /// # Errors
    /// 顶点不足以做主轴分析时返回 `UAI-E-9001` 不变量违反。
    pub fn extract(&self, vertices: &[Vec3]) -> crate::error::Result<MedialStructure> {
        let summary = topology::medial_summary(vertices, self.slices).ok_or(
            crate::error::UaiError::InvariantViolation {
                msg: "medial structure requires a non-degenerate vertex set".into(),
            },
        )?;
        let axes = topology::principal_axes(vertices).ok_or(
            crate::error::UaiError::InvariantViolation {
                msg: "medial structure requires principal axes".into(),
            },
        )?;
        Ok(MedialStructure {
            axis: axes.directions[0],
            radii: summary.radii.clone(),
            summary,
        })
    }
}

/// 关节假设
#[derive(Debug, Clone, PartialEq)]
pub struct JointHypothesis {
    /// 关节 ID
    pub id: u64,
    /// 关节位置
    pub position: Vec3,
    /// 关节轴方向
    pub axis: Vec3,
    /// 自由度
    pub dof: u32,
    /// 置信度
    pub confidence: f32,
}

/// 关节候选（**非 LLM 启发式路径**）
///
/// 依据 `UAI-Logic-Design` §4.5 的瓶颈启发式：局部曲率高且度数高的节点
/// 视为关节候选。`UAI-MOCK-001` 的 LLM 增强路径（§4.10 的 DSL 解析）
/// 依赖尚不存在的 DSL 编译器（`UAI-BD-FUNC-006`），故本函数**明确不含** LLM 环节。
pub fn infer_joint_candidates(graph: &TopologyGraph, min_curvature: f32) -> Vec<JointHypothesis> {
    let positions = graph.nodes.values().map(|n| n.position).collect::<Vec<_>>();
    let principal = topology::principal_axes(&positions);
    let axis = principal.map_or(Vec3::z(), |p| p.directions[0]);

    let mut out: Vec<JointHypothesis> = Vec::new();
    for node in graph.nodes.values() {
        let curvature = node.curvature.unwrap_or(0.0);
        if curvature < min_curvature {
            continue;
        }
        out.push(JointHypothesis {
            id: u64::from(node.id),
            position: node.position,
            axis,
            dof: 1,
            confidence: (curvature / (curvature + 1.0)).clamp(0.0, 1.0),
        });
    }
    out.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.id.cmp(&b.id))
    });
    out
}

/// 与某节点邻接的节点（供关节邻域查询）
pub fn neighborhood(graph: &TopologyGraph, id: NodeId) -> Vec<NodeId> {
    graph.neighbors(id)
}

/// 模块实现状态标记
///
/// 业务实现落地时**必须**同步更新本常量与
/// [`test_module_joint_status_marker`] 中的期望值——两处不一致即测试失败。
pub(crate) const MODULE_STATUS: &str = "implemented: 中轴结构抽取与关节候选已实装 (CASE 017)";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Mesh, Triangle};
    use crate::numeric::count_to_f32;

    /// 管状网格：**沿长度多环**，保证每个轴向切片内有足够顶点（中轴半径才稳定）
    fn tube_mesh(length: f32, radius: f32) -> Mesh {
        let seg = 24;
        let rings = 8;
        let mut vertices = Vec::new();
        for r in 0..rings {
            let z = length * count_to_f32(r) / count_to_f32(rings - 1);
            for i in 0..seg {
                let a = std::f32::consts::TAU * count_to_f32(i) / count_to_f32(seg);
                vertices.push(Vec3::new(a.cos() * radius, a.sin() * radius, z));
            }
        }
        let mut triangles = Vec::new();
        for r in 0..(rings - 1) {
            for i in 0..seg {
                let j = (i + 1) % seg;
                let b0 = r * seg + i;
                let b1 = r * seg + j;
                let t0 = (r + 1) * seg + i;
                let t1 = (r + 1) * seg + j;
                triangles.push(Triangle::new(vertices[b0], vertices[b1], vertices[t1]));
                triangles.push(Triangle::new(vertices[b0], vertices[t1], vertices[t0]));
            }
        }
        Mesh::new(vertices, triangles).expect("tube mesh")
    }

    /// CASE-017: 中轴提取对**管状结构有效**（半径近似恒定、长度大）
    #[test]
    fn test_case_017_medial_extraction_is_effective_for_tube() {
        let mesh = tube_mesh(10.0, 0.5);
        let extractor = MedialStructureExtractor::with_slices(6);
        let medial = extractor.extract(&mesh.vertices).expect("medial");
        assert!(medial.summary.length > 5.0);
        assert!(medial.radii.len() >= 4, "must produce a radius profile");
        assert!(
            medial.summary.std_radius < medial.summary.mean_radius * 0.5,
            "tube medial radius must be near-constant: std={} mean={}",
            medial.summary.std_radius,
            medial.summary.mean_radius
        );
        assert!(medial.summary.mean_radius > 0.0);
    }

    /// 关节候选：曲率高的节点才成为候选
    #[test]
    fn test_joint_candidates_require_high_curvature() {
        let mesh = tube_mesh(10.0, 0.5);
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");
        let strict = infer_joint_candidates(&graph, 10.0);
        let loose = infer_joint_candidates(&graph, 0.0);
        assert!(
            loose.len() >= strict.len(),
            "lower threshold must not shrink set"
        );
        for j in &loose {
            assert!(j.confidence >= 0.0 && j.confidence <= 1.0);
        }
    }

    /// 守卫测试：本模块**已实装**
    #[test]
    fn test_module_joint_status_marker() {
        assert!(
            crate::joint::MODULE_STATUS.starts_with("implemented: "),
            "已实装特征的模块必须自称 implemented: got {:?}",
            crate::joint::MODULE_STATUS
        );
    }
}
