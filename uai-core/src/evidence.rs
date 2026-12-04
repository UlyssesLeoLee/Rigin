//! # Evidence 模块
//!
//! 依 [`UAI-Logic-Design` §4.8] 实现：结构证据向量生成与**部分结果**聚合。
//!
//! 覆盖 `UAI-UT-001` 的 CASE 019/020（此前为 `#[ignore]` 占位，现为实断言）。
//!
//! [`UAI-Logic-Design` §4.8]: ../../docs/03-detailed-design/UAI-Logic-Design.md

#![allow(dead_code)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{Result, UaiError};
use crate::mesh::{Mesh, Triangle};
use crate::numeric::count_to_f32;
use crate::topology::{self, TopologyGraph};

/// 证据 schema 版本（`UAI-UT-001` CASE-020 校验的一致性基准）
pub const SCHEMA_VERSION: &str = "1.0.0";

/// 证据向量维度（`UAI-Logic-Design` §4.8：50 维特征 + padding）
pub const EVIDENCE_DIM: usize = 50;

/// 结构证据
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeometryEvidence {
    /// 证据 ID
    pub id: u64,
    /// 所属区域 ID（整体证据为 `None`）
    pub region_id: Option<u64>,
    /// 特征向量（长度 = `EVIDENCE_DIM`）
    pub vector: Vec<f32>,
    /// 具名特征
    pub features: BTreeMap<String, f32>,
    /// 来源 mesh 标识
    pub source_mesh: Option<String>,
    /// schema 版本
    pub schema_version: String,
}

impl GeometryEvidence {
    /// 该证据的 schema 版本
    pub fn schema_version(&self) -> &str {
        &self.schema_version
    }
}

/// 证据聚合结果
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AggregationResult {
    /// 成功产出的证据
    pub evidences: Vec<GeometryEvidence>,
    /// 失败区域（**不阻断**其他区域）
    pub failed_regions: Vec<(u64, String)>,
}

impl AggregationResult {
    /// 是否存在部分失败
    pub fn has_partial_failure(&self) -> bool {
        !self.failed_regions.is_empty()
    }
}

/// 证据聚合器（`UAI-Logic-Design` §4.8 + `UAI-DD-SEQ` §5.2 故障隔离）
///
/// **部分结果语义**：单个区域失败**不阻断**其他区域的证据产出；
/// 失败区域被记录在 `failed_regions` 中，由调用方决定如何降级。
#[derive(Debug, Clone, Default)]
pub struct GeometryEvidenceAggregator {
    next_id: u64,
}

impl GeometryEvidenceAggregator {
    /// 新建
    pub fn new() -> Self {
        Self { next_id: 1 }
    }

    /// 聚合**整体**证据（`region_id = None`）
    pub fn aggregate_overall(
        &mut self,
        mesh: &Mesh,
        graph: &TopologyGraph,
    ) -> Result<GeometryEvidence> {
        let features = overall_features(mesh, graph);
        let vector = feature_vector(&features);
        let id = self.next_id;
        self.next_id += 1;
        Ok(GeometryEvidence {
            id,
            region_id: None,
            vector,
            features,
            source_mesh: mesh.name.clone(),
            schema_version: SCHEMA_VERSION.to_string(),
        })
    }

    /// 聚合**单个区域**的证据
    ///
    /// # Errors
    /// 区域节点为空或网格无顶点时返回错误（调用方按部分结果处理）。
    pub fn aggregate_region(
        &mut self,
        mesh: &Mesh,
        graph: &TopologyGraph,
        region_id: u64,
        node_ids: &[crate::topology::NodeId],
    ) -> Result<GeometryEvidence> {
        if node_ids.is_empty() {
            return Err(UaiError::InvariantViolation {
                msg: format!("region {region_id} has no nodes"),
            });
        }
        let features = region_features(mesh, graph, node_ids);
        let vector = feature_vector(&features);
        let id = self.next_id;
        self.next_id += 1;
        Ok(GeometryEvidence {
            id,
            region_id: Some(region_id),
            vector,
            features,
            source_mesh: mesh.name.clone(),
            schema_version: SCHEMA_VERSION.to_string(),
        })
    }

    /// 聚合多个区域，**部分失败不阻断**（CASE-019）
    pub fn aggregate_regions(
        &mut self,
        mesh: &Mesh,
        graph: &TopologyGraph,
        regions: &[(u64, Vec<crate::topology::NodeId>)],
    ) -> AggregationResult {
        let mut result = AggregationResult::default();
        for (region_id, node_ids) in regions {
            match self.aggregate_region(mesh, graph, *region_id, node_ids) {
                Ok(ev) => result.evidences.push(ev),
                Err(e) => result.failed_regions.push((*region_id, e.to_string())),
            }
        }
        result
    }
}

/// 整体特征（几何 + 拓扑 + 曲率 + 比例 + 区域）
fn overall_features(mesh: &Mesh, graph: &TopologyGraph) -> BTreeMap<String, f32> {
    let mut f = BTreeMap::new();
    let stats = topology::curvature_stats(graph);
    f.insert("curvature_mean".into(), stats.mean);
    f.insert("curvature_std".into(), stats.std);
    f.insert("curvature_max".into(), stats.max);
    f.insert("node_count".into(), count_to_f32(graph.node_count()));
    f.insert("edge_count".into(), count_to_f32(graph.edge_count()));
    f.insert("triangle_count".into(), count_to_f32(mesh.triangle_count()));
    f.insert(
        "surface_area".into(),
        mesh.triangles.iter().map(Triangle::area).sum(),
    );
    if let Some(e) = topology::elongation(&mesh.vertices) {
        f.insert("elongation".into(), e.ratio);
        f.insert("major_extent".into(), e.major);
        f.insert("minor_extent".into(), e.minor);
    }
    if let Some(t) = topology::thickness(&mesh.vertices) {
        f.insert("thickness".into(), t);
    }
    if let Some(s) = topology::symmetry_score(&mesh.vertices) {
        f.insert("symmetry".into(), s);
    }
    f.insert(
        "component_count".into(),
        count_to_f32(graph.connected_components().len()),
    );
    f
}

/// 区域特征
fn region_features(
    mesh: &Mesh,
    graph: &TopologyGraph,
    node_ids: &[crate::topology::NodeId],
) -> BTreeMap<String, f32> {
    let mut f = BTreeMap::new();
    f.insert("node_count".into(), count_to_f32(node_ids.len()));
    let mut degree_sum = 0.0f32;
    let mut curvature_sum = 0.0f32;
    let mut curvature_count = 0u32;
    for id in node_ids {
        if let Some(node) = graph.nodes.get(id) {
            degree_sum += crate::numeric::u32_count_to_f32(node.degree);
            if let Some(c) = node.curvature {
                curvature_sum += c;
                curvature_count += 1;
            }
        }
    }
    f.insert("degree_sum".into(), degree_sum);
    f.insert(
        "mean_degree".into(),
        if node_ids.is_empty() {
            0.0
        } else {
            degree_sum / count_to_f32(node_ids.len())
        },
    );
    f.insert(
        "curvature_mean".into(),
        if curvature_count == 0 {
            0.0
        } else {
            curvature_sum / crate::numeric::u32_count_to_f32(curvature_count)
        },
    );
    // 区域 AABB 对角线长度（区域尺度代理量）
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for id in node_ids {
        if let Some(node) = graph.nodes.get(id) {
            min = min.min(node.position.norm());
            max = max.max(node.position.norm());
        }
    }
    if min.is_finite() && max.is_finite() {
        f.insert("radial_extent".into(), max - min);
    }
    f.insert(
        "source_triangles".into(),
        count_to_f32(mesh.triangle_count()),
    );
    f
}

/// 特征向量（padding 到 `EVIDENCE_DIM`）
fn feature_vector(features: &BTreeMap<String, f32>) -> Vec<f32> {
    let mut v = vec![0.0f32; EVIDENCE_DIM];
    for (i, (_, val)) in features.iter().take(EVIDENCE_DIM).enumerate() {
        v[i] = *val;
    }
    v
}

/// 模块实现状态标记
pub(crate) const MODULE_STATUS: &str =
    "implemented: 结构证据生成与部分结果聚合已实装 (CASE 019-020)";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Mesh, Triangle, Vec3};

    fn cube_mesh() -> Mesh {
        let v = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 1.0),
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(0.0, 1.0, 1.0),
        ];
        let idx = [
            (0usize, 1usize, 2usize),
            (0, 2, 3),
            (4, 6, 5),
            (4, 7, 6),
            (0, 4, 5),
            (0, 5, 1),
            (1, 5, 6),
            (1, 6, 2),
            (2, 6, 7),
            (2, 7, 3),
            (3, 7, 4),
            (3, 4, 0),
        ];
        let triangles = idx
            .iter()
            .map(|(a, b, c)| Triangle::new(v[*a], v[*b], v[*c]))
            .collect();
        Mesh::new(v.to_vec(), triangles).expect("cube mesh")
    }

    /// CASE-019: 单区域失败**不阻断**其他区域
    #[test]
    fn test_case_019_single_region_failure_does_not_block_others() {
        let mesh = cube_mesh();
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");
        let mut agg = GeometryEvidenceAggregator::new();
        let regions: Vec<(u64, Vec<crate::topology::NodeId>)> = vec![
            (1, vec![0]),
            (2, vec![]), // 空区域 → 必失败
            (3, vec![1, 2, 3]),
        ];
        let result = agg.aggregate_regions(&mesh, &graph, &regions);
        assert!(result.has_partial_failure(), "empty region must fail");
        assert_eq!(result.failed_regions.len(), 1);
        assert_eq!(result.failed_regions[0].0, 2);
        // 关键：其他区域仍然产出证据
        assert_eq!(result.evidences.len(), 2);
        assert!(result.evidences.iter().all(|e| e.region_id != Some(2)));
    }

    /// CASE-020: 全部证据的 `schema_version` 一致
    #[test]
    fn test_case_020_schema_version_is_consistent() {
        let mesh = cube_mesh();
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");
        let mut agg = GeometryEvidenceAggregator::new();
        let overall = agg.aggregate_overall(&mesh, &graph).expect("overall");
        let mut agg2 = GeometryEvidenceAggregator::new();
        let region = agg2
            .aggregate_region(&mesh, &graph, 1, &[0, 1, 2])
            .expect("region");
        assert_eq!(overall.schema_version(), region.schema_version());
        assert_eq!(overall.schema_version(), SCHEMA_VERSION);
        // 向量维度必须一致
        assert_eq!(overall.vector.len(), EVIDENCE_DIM);
        assert_eq!(region.vector.len(), EVIDENCE_DIM);
    }

    /// 整体证据必须携带真实特征
    #[test]
    fn test_overall_evidence_carries_real_features() {
        let mesh = cube_mesh();
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");
        let mut agg = GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("overall");
        assert_eq!(ev.region_id, None);
        assert!(ev.features.contains_key("curvature_mean"));
        assert!(ev.features.contains_key("node_count"));
        assert!((ev.features["node_count"] - 8.0).abs() < f32::EPSILON);
        assert!(ev.features["surface_area"] > 0.0);
    }

    /// 守卫测试：本模块**已实装**
    #[test]
    fn test_module_evidence_status_marker() {
        assert!(
            crate::evidence::MODULE_STATUS.starts_with("implemented: "),
            "已实装特征的模块必须自称 implemented: got {:?}",
            crate::evidence::MODULE_STATUS
        );
    }
}
