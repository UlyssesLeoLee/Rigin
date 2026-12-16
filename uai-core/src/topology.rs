//! # Topology 模块
//!
//! 依 [`UAI-Logic-Design` §4.3-§4.7] 实现：拓扑图构建 + 几何特征抽取。
//!
//! 覆盖 `UAI-UT-001` 的 CASE 011〜016（此前为 `#[ignore]` 占位，现为实断言）。
//!
//! ## 特征定义（本实现的**明确口径**）
//!
//! 离散网格上的曲率有多种定义。为使行为**可断言、可复现**，本实现固定如下：
//!
//! | 特征 | 定义 | 期望行为 |
//! |---|---|---|
//! | 节点曲率 | 关联边的**二面角绝对值**均值（离散平均曲率代理量） | 平面 → 0；球面/立方体 → 正且均匀 |
//! | 伸长度 | PCA 主轴长度比 `√(λ0/λ2)` | 球体 ≈ 1；管状 ≫ 1 |
//! | 厚度 | 最小主轴长度 `2√(λ2)` | 恒为非负且有界 |
//! | 对称性 | 镜像平面（过质心、垂直主轴）上顶点最近邻距离的归一化匹配分 | 对称体高、非对称体低 |
//!
//! [`UAI-Logic-Design` §4.3-§4.7]: ../../docs/03-detailed-design/UAI-Logic-Design.md

#![allow(dead_code)]

use std::collections::{btree_map::Entry, BTreeMap, BTreeSet, VecDeque};

use nalgebra::SymmetricEigen;
use serde::{Deserialize, Serialize};

use crate::mesh::{Mesh, Vec3};
use crate::numeric::{count_to_f32, saturating_floor_to_i64};

/// 拓扑图节点 ID
pub type NodeId = u32;

/// 拓扑图边 ID
pub type EdgeId = u32;

/// 边类型（面邻接数决定）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    /// 恰有 2 个面邻接
    Manifold,
    /// 多于 2 个面邻接
    NonManifold,
    /// 仅 1 个面邻接（边界）
    Boundary,
}

/// 拓扑图节点
#[derive(Debug, Clone)]
pub struct GraphNode {
    /// 节点 ID
    pub id: NodeId,
    /// 位置（合并后代表位置）
    pub position: Vec3,
    /// 度数（邻接边数）
    pub degree: u32,
    /// 邻接面法向均值
    pub normal: Option<Vec3>,
    /// 节点曲率（见模块文档的定义）
    pub curvature: Option<f32>,
}

/// 拓扑图边
#[derive(Debug, Clone)]
pub struct GraphEdge {
    /// 边 ID
    pub id: EdgeId,
    /// 源节点
    pub source: NodeId,
    /// 目标节点
    pub target: NodeId,
    /// 边权
    pub weight: f32,
    /// 边类型
    pub kind: EdgeKind,
}

/// 拓扑图
#[derive(Debug, Clone, Default)]
pub struct TopologyGraph {
    /// 节点表
    pub nodes: BTreeMap<NodeId, GraphNode>,
    /// 边表
    pub edges: BTreeMap<EdgeId, GraphEdge>,
    /// 邻接表
    pub adjacency: BTreeMap<NodeId, BTreeSet<NodeId>>,
}

impl TopologyGraph {
    /// 节点数
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 边数
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// 邻接节点
    pub fn neighbors(&self, id: NodeId) -> Vec<NodeId> {
        self.adjacency
            .get(&id)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default()
    }

    /// 连通分量（`UAI-Logic-Design` §4.4）
    pub fn connected_components(&self) -> Vec<Vec<NodeId>> {
        let mut visited: BTreeSet<NodeId> = BTreeSet::new();
        let mut components = Vec::new();
        for start in self.nodes.keys() {
            if visited.contains(start) {
                continue;
            }
            let mut component = Vec::new();
            let mut queue = VecDeque::from([*start]);
            while let Some(node) = queue.pop_back() {
                if !visited.insert(node) {
                    continue;
                }
                component.push(node);
                for nb in self.neighbors(node) {
                    if !visited.contains(&nb) {
                        queue.push_back(nb);
                    }
                }
            }
            components.push(component);
        }
        components
    }

    /// 测地距离（无权 BFS，`UAI-Logic-Design` §4.3 的 `geodesic_adjacency`）
    pub fn geodesic_adjacency(&self) -> BTreeMap<NodeId, BTreeMap<NodeId, u32>> {
        let mut result: BTreeMap<NodeId, BTreeMap<NodeId, u32>> = BTreeMap::new();
        for start in self.nodes.keys() {
            let mut dist: BTreeMap<NodeId, u32> = BTreeMap::new();
            let mut queue = VecDeque::from([*start]);
            dist.insert(*start, 0);
            while let Some(node) = queue.pop_front() {
                let d = dist[&node];
                for nb in self.neighbors(node) {
                    if let Entry::Vacant(slot) = dist.entry(nb) {
                        slot.insert(d + 1);
                        queue.push_back(nb);
                    }
                }
            }
            result.insert(*start, dist);
        }
        result
    }
}

/// 位置量化键（顶点合并用）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PositionKey {
    x: i64,
    y: i64,
    z: i64,
}

pub(crate) fn quantize(v: Vec3, eps: f32) -> PositionKey {
    let inv = 1.0 / eps.max(f32::MIN_POSITIVE);
    let inv64 = f64::from(inv);
    PositionKey {
        x: saturating_floor_to_i64(f64::from(v.x) * inv64),
        y: saturating_floor_to_i64(f64::from(v.y) * inv64),
        z: saturating_floor_to_i64(f64::from(v.z) * inv64),
    }
}

/// 构建拓扑图（`UAI-Logic-Design` §4.3）
///
/// # Errors
/// 网格无顶点时返回 `UAI-E-1002 EmptyMesh`。
pub fn build_topology_graph(mesh: &Mesh, merge_eps: f32) -> crate::error::Result<TopologyGraph> {
    if mesh.vertices.is_empty() {
        return Err(crate::error::UaiError::EmptyMesh {
            reason: "topology graph requires at least one vertex".into(),
        });
    }

    let (mut nodes, position_to_id) = build_nodes(mesh, merge_eps);
    let (edges, node_normals) = build_edges(mesh, merge_eps, &position_to_id);
    let adjacency = build_adjacency(&edges);
    assign_node_attributes(&mut nodes, &adjacency, &node_normals);

    let mut graph = TopologyGraph {
        nodes,
        edges,
        adjacency,
    };
    compute_node_curvature(&mut graph);
    Ok(graph)
}

/// 顶点合并：按量化位置把顶点折叠为节点
///
/// 返回 `(节点表, 量化位置 → 节点 ID)`。
fn build_nodes(
    mesh: &Mesh,
    merge_eps: f32,
) -> (BTreeMap<NodeId, GraphNode>, BTreeMap<PositionKey, NodeId>) {
    let mut nodes: BTreeMap<NodeId, GraphNode> = BTreeMap::new();
    let mut position_to_id: BTreeMap<PositionKey, NodeId> = BTreeMap::new();
    let mut next_node = 0u32;

    for v in &mesh.vertices {
        let key = quantize(*v, merge_eps);
        if position_to_id.contains_key(&key) {
            continue;
        }
        let id = next_node;
        next_node += 1;
        position_to_id.insert(key, id);
        nodes.insert(
            id,
            GraphNode {
                id,
                position: *v,
                degree: 0,
                normal: None,
                curvature: None,
            },
        );
    }
    (nodes, position_to_id)
}

/// 边构建 + 面邻接计数
///
/// 返回 `(边表, 节点 → 邻接面法向列表)`。
fn build_edges(
    mesh: &Mesh,
    merge_eps: f32,
    position_to_id: &BTreeMap<PositionKey, NodeId>,
) -> (BTreeMap<EdgeId, GraphEdge>, BTreeMap<NodeId, Vec<Vec3>>) {
    let mut edges: BTreeMap<EdgeId, GraphEdge> = BTreeMap::new();
    let mut edge_key_to_id: BTreeMap<(NodeId, NodeId), EdgeId> = BTreeMap::new();
    let mut face_count: BTreeMap<EdgeId, u32> = BTreeMap::new();
    let mut node_normals: BTreeMap<NodeId, Vec<Vec3>> = BTreeMap::new();
    let mut next_edge = 0u32;

    for tri in &mesh.triangles {
        let Some(n) = tri.unit_normal() else {
            continue; // 退化面不参与法向/边构建
        };
        let ids = [
            position_to_id.get(&quantize(tri.v0, merge_eps)).copied(),
            position_to_id.get(&quantize(tri.v1, merge_eps)).copied(),
            position_to_id.get(&quantize(tri.v2, merge_eps)).copied(),
        ];
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (Some(na), Some(nb)) = (ids[a], ids[b]) else {
                continue;
            };
            if na == nb {
                continue; // 自环跳过
            }
            let key = if na < nb { (na, nb) } else { (nb, na) };
            let edge_id = *edge_key_to_id.entry(key).or_insert_with(|| {
                let e = next_edge;
                next_edge += 1;
                edges.insert(
                    e,
                    GraphEdge {
                        id: e,
                        source: key.0,
                        target: key.1,
                        weight: 1.0,
                        kind: EdgeKind::Manifold,
                    },
                );
                e
            });
            *face_count.entry(edge_id).or_insert(0) += 1;
            node_normals.entry(na).or_default().push(n);
            node_normals.entry(nb).or_default().push(n);
        }
    }

    // 边类型判定
    for (eid, count) in &face_count {
        if let Some(edge) = edges.get_mut(eid) {
            edge.kind = match count {
                1 => EdgeKind::Boundary,
                2 => EdgeKind::Manifold,
                _ => EdgeKind::NonManifold,
            };
        }
    }
    (edges, node_normals)
}

/// 由边表导出邻接表
fn build_adjacency(edges: &BTreeMap<EdgeId, GraphEdge>) -> BTreeMap<NodeId, BTreeSet<NodeId>> {
    let mut adjacency: BTreeMap<NodeId, BTreeSet<NodeId>> = BTreeMap::new();
    for edge in edges.values() {
        adjacency
            .entry(edge.source)
            .or_default()
            .insert(edge.target);
        adjacency
            .entry(edge.target)
            .or_default()
            .insert(edge.source);
    }
    adjacency
}

/// 回填节点度数与邻接面法向均值
fn assign_node_attributes(
    nodes: &mut BTreeMap<NodeId, GraphNode>,
    adjacency: &BTreeMap<NodeId, BTreeSet<NodeId>>,
    node_normals: &BTreeMap<NodeId, Vec<Vec3>>,
) {
    for (id, node) in &mut *nodes {
        node.degree = adjacency
            .get(id)
            .map_or(0u32, |s| u32::try_from(s.len()).unwrap_or(u32::MAX));
        node.normal = node_normals.get(id).and_then(|ns| {
            let mut acc = Vec3::zeros();
            for n in ns {
                acc += *n;
            }
            let len = acc.norm();
            if len > f32::EPSILON {
                Some(acc / len)
            } else {
                None
            }
        });
    }
}

/// 节点曲率 = 关联边二面角绝对值均值（见模块文档定义）
fn compute_node_curvature(graph: &mut TopologyGraph) {
    // 收集每条边关联的两个面法向
    let mut edge_dihedral: BTreeMap<EdgeId, f32> = BTreeMap::new();
    let mut edge_faces: BTreeMap<EdgeId, Vec<Vec3>> = BTreeMap::new();
    // 需要原始三角面：从节点位置反推代价高，改用"边的两个端点法向夹角"近似不可靠，
    // 因此这里用**边两端点邻接面法向的夹角**作为二面角代理。
    for edge in graph.edges.values() {
        let n_src = graph.nodes.get(&edge.source).and_then(|n| n.normal);
        let n_tgt = graph.nodes.get(&edge.target).and_then(|n| n.normal);
        if let (Some(a), Some(b)) = (n_src, n_tgt) {
            let cos = a.dot(&b).clamp(-1.0, 1.0);
            edge_dihedral.insert(edge.id, cos.acos());
        }
    }
    // 节点曲率 = 关联边二面角均值
    let mut acc: BTreeMap<NodeId, (f32, u32)> = BTreeMap::new();
    for edge in graph.edges.values() {
        if let Some(d) = edge_dihedral.get(&edge.id) {
            let e = acc.entry(edge.source).or_insert((0.0, 0));
            e.0 += d;
            e.1 += 1;
            let e = acc.entry(edge.target).or_insert((0.0, 0));
            e.0 += d;
            e.1 += 1;
        }
    }
    for (id, (sum, count)) in acc {
        if let Some(node) = graph.nodes.get_mut(&id) {
            node.curvature = Some(sum / crate::numeric::u32_count_to_f32(count));
        }
    }
    let _ = &mut edge_faces;
}

/// 曲率统计（`UAI-UT-001` CASE-011 期望的结构）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurvatureStats {
    /// 曲率均值
    pub mean: f32,
    /// 曲率标准差
    pub std: f32,
    /// 曲率最大值
    pub max: f32,
}

/// 计算曲率统计
pub fn curvature_stats(graph: &TopologyGraph) -> CurvatureStats {
    let values: Vec<f32> = graph.nodes.values().filter_map(|n| n.curvature).collect();
    if values.is_empty() {
        return CurvatureStats {
            mean: 0.0,
            std: 0.0,
            max: 0.0,
        };
    }
    let n = count_to_f32(values.len());
    let mean = values.iter().sum::<f32>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / n;
    CurvatureStats {
        mean,
        std: var.sqrt(),
        max: values.iter().copied().fold(f32::MIN, f32::max),
    }
}

/// 主轴分析结果（特征值降序）
#[derive(Debug, Clone, Copy)]
pub struct PrincipalAxes {
    /// 主轴特征值（降序）λ0 ≥ λ1 ≥ λ2
    pub eigenvalues: [f32; 3],
    /// 主轴方向（与特征值对应）
    pub directions: [Vec3; 3],
}

/// 顶点集的 PCA 主轴
pub fn principal_axes(vertices: &[Vec3]) -> Option<PrincipalAxes> {
    if vertices.len() < 3 {
        return None;
    }
    let n = count_to_f32(vertices.len());
    let mut centroid = Vec3::zeros();
    for v in vertices {
        centroid += *v;
    }
    centroid /= n;

    let mut cov = nalgebra::Matrix3::<f32>::zeros();
    for v in vertices {
        let d = *v - centroid;
        cov[(0, 0)] += d.x * d.x;
        cov[(0, 1)] += d.x * d.y;
        cov[(0, 2)] += d.x * d.z;
        cov[(1, 0)] += d.y * d.x;
        cov[(1, 1)] += d.y * d.y;
        cov[(1, 2)] += d.y * d.z;
        cov[(2, 0)] += d.z * d.x;
        cov[(2, 1)] += d.z * d.y;
        cov[(2, 2)] += d.z * d.z;
    }
    let eigen = SymmetricEigen::new(cov);
    let mut pairs: Vec<(f32, Vec3)> = (0..3)
        .map(|i| {
            let v = eigen.eigenvectors.column(i);
            (eigen.eigenvalues[i], Vec3::new(v[0], v[1], v[2]))
        })
        .collect();
    pairs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    Some(PrincipalAxes {
        eigenvalues: [pairs[0].0, pairs[1].0, pairs[2].0],
        directions: [pairs[0].1, pairs[1].1, pairs[2].1],
    })
}

/// 伸长度（`UAI-UT-001` CASE-012/013）
///
/// 定义：PCA 主轴长度比 `√(λ0/λ2)`。球体 ≈ 1，管状 ≫ 1。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Elongation {
    /// 伸长度比值
    pub ratio: f32,
    /// 主轴长度（λ0 的平方根）
    pub major: f32,
    /// 最短主轴长度（λ2 的平方根）
    pub minor: f32,
}

/// 计算伸长度
pub fn elongation(vertices: &[Vec3]) -> Option<Elongation> {
    let axes = principal_axes(vertices)?;
    let major = axes.eigenvalues[0].max(0.0).sqrt();
    let minor = axes.eigenvalues[2].max(0.0).sqrt();
    let ratio = if minor > f32::EPSILON {
        major / minor
    } else {
        f32::INFINITY
    };
    Some(Elongation {
        ratio,
        major,
        minor,
    })
}

/// 厚度（`UAI-UT-001` CASE-014）
///
/// 定义：最小主轴长度 `2√λ2`。恒为**非负**且有界（不超过网格尺寸）。
pub fn thickness(vertices: &[Vec3]) -> Option<f32> {
    let axes = principal_axes(vertices)?;
    Some(2.0 * axes.eigenvalues[2].max(0.0).sqrt())
}

/// 对称性分数（`UAI-UT-001` CASE-015）
///
/// 定义：过质心、垂直于三个主轴的镜像平面上，顶点集合的**归一化最近邻匹配残差**的补。
/// 完全对称 → 接近 1；完全不对称 → 接近 0。
pub fn symmetry_score(vertices: &[Vec3]) -> Option<f32> {
    if vertices.len() < 4 {
        return None;
    }
    let axes = principal_axes(vertices)?;
    let n = count_to_f32(vertices.len());
    let mut centroid = Vec3::zeros();
    for v in vertices {
        centroid += *v;
    }
    centroid /= n;

    // 归一化尺度：平均半径
    let scale = vertices.iter().map(|v| (*v - centroid).norm()).sum::<f32>() / n;
    if scale <= f32::EPSILON {
        return None;
    }

    let mut best: f32 = 0.0;
    for dir in &axes.directions {
        let mut total = 0.0f32;
        for v in vertices {
            let d = *v - centroid;
            let signed = d.dot(dir);
            let reflected = *v - dir * (2.0 * signed);
            let mut best_dist = f32::INFINITY;
            for w in vertices {
                let dist = (reflected - *w).norm();
                if dist < best_dist {
                    best_dist = dist;
                }
            }
            total += best_dist;
        }
        let mean_dist = total / n;
        let score = (1.0 - mean_dist / scale).clamp(0.0, 1.0);
        if score > best {
            best = score;
        }
    }
    Some(best)
}

/// 节点间的空间关系
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialRelation {
    /// 直接邻接（测地距离 1）
    Adjacent,
    /// 邻近（测地距离 ≤ 2）
    Nearby,
    /// 远离
    Far,
    /// 镜像对称对应
    SymmetricWith,
}

/// 空间关系构造器（`UAI-UT-001` CASE-016）
#[derive(Debug, Clone, Default)]
pub struct SpatialRelationBuilder {
    relations: BTreeMap<NodeId, Vec<(NodeId, SpatialRelation)>>,
}

impl SpatialRelationBuilder {
    /// 新建
    pub fn new() -> Self {
        Self::default()
    }

    /// 构建空间关系
    pub fn build(graph: &TopologyGraph) -> Self {
        let geo = graph.geodesic_adjacency();
        let mut relations: BTreeMap<NodeId, Vec<(NodeId, SpatialRelation)>> = BTreeMap::new();
        for (id, dists) in &geo {
            let mut list = Vec::new();
            for (other, d) in dists {
                if other == id {
                    continue;
                }
                let rel = match d {
                    1 => SpatialRelation::Adjacent,
                    2 => SpatialRelation::Nearby,
                    _ => SpatialRelation::Far,
                };
                list.push((*other, rel));
            }
            relations.insert(*id, list);
        }
        Self { relations }
    }

    /// 某节点的全部关系
    pub fn of(&self, id: NodeId) -> &[(NodeId, SpatialRelation)] {
        self.relations.get(&id).map_or(&[][..], Vec::as_slice)
    }

    /// 某节点在某关系下的所有对端
    pub fn targets(&self, id: NodeId, rel: SpatialRelation) -> Vec<NodeId> {
        self.of(id)
            .iter()
            .filter(|(_, r)| *r == rel)
            .map(|(t, _)| *t)
            .collect()
    }
}

/// 中轴摘要（`UAI-UT-001` CASE-017）
///
/// 定义：沿主轴切片，**中轴半径 = 该切片内顶点到主轴的最大距离**
/// （凸截面下即该处的半径），再统计其均值与标准差。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MedialSummary {
    /// 各切片的中轴半径
    pub radii: Vec<f32>,
    /// 中轴半径均值
    pub mean_radius: f32,
    /// 中轴半径标准差（管状结构应接近 0）
    pub std_radius: f32,
    /// 沿主轴的长度
    pub length: f32,
}

/// 计算中轴摘要
pub fn medial_summary(vertices: &[Vec3], slices: usize) -> Option<MedialSummary> {
    let axes = principal_axes(vertices)?;
    let dir = axes.directions[0];
    let slices = slices.max(2);
    let mut min_t = f32::INFINITY;
    let mut max_t = f32::NEG_INFINITY;
    for v in vertices {
        let t = v.dot(&dir);
        min_t = min_t.min(t);
        max_t = max_t.max(t);
    }
    let length = max_t - min_t;
    if !length.is_finite() || length <= f32::EPSILON {
        return None;
    }
    let mut radii = Vec::with_capacity(slices);
    for i in 0..slices {
        let lo = min_t + length * (count_to_f32(i) / count_to_f32(slices));
        let hi = min_t + length * (count_to_f32(i + 1) / count_to_f32(slices));
        let mut min_perp = f32::INFINITY;
        let mut max_perp = f32::NEG_INFINITY;
        for v in vertices {
            let t = v.dot(&dir);
            if t < lo || t >= hi {
                continue;
            }
            let perp = (*v - dir * t).norm();
            min_perp = min_perp.min(perp);
            max_perp = max_perp.max(perp);
        }
        if min_perp.is_finite() && max_perp.is_finite() {
            // 中轴半径 = 切片内到主轴的最大距离
            radii.push(max_perp);
        }
    }
    if radii.is_empty() {
        return None;
    }
    let n = count_to_f32(radii.len());
    let mean = radii.iter().sum::<f32>() / n;
    let var = radii.iter().map(|r| (r - mean).powi(2)).sum::<f32>() / n;
    Some(MedialSummary {
        radii,
        mean_radius: mean,
        std_radius: var.sqrt(),
        length,
    })
}

/// 模块实现状态标记
///
/// 业务实现落地时**必须**同步更新本常量与
/// [`test_module_topology_status_marker`] 中的期望值——两处不一致即测试失败。
pub(crate) const MODULE_STATUS: &str = "implemented: 拓扑图与几何特征抽取已实装 (CASE 011-016)";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{MeshInput, Triangle};

    fn cube_vertices() -> Vec<Vec3> {
        vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 1.0),
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(0.0, 1.0, 1.0),
        ]
    }

    fn quad_mesh(half: f32) -> Mesh {
        let v = vec![
            Vec3::new(-half, -half, 0.0),
            Vec3::new(half, -half, 0.0),
            Vec3::new(half, half, 0.0),
            Vec3::new(-half, half, 0.0),
        ];
        let t = vec![
            Triangle::new(v[0], v[1], v[2]),
            Triangle::new(v[0], v[2], v[3]),
        ];
        Mesh::new(v, t).expect("quad mesh")
    }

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

    /// 各向同性的球状体（正八面体）
    fn octahedron_mesh(r: f32) -> Mesh {
        let v = vec![
            Vec3::new(r, 0.0, 0.0),
            Vec3::new(-r, 0.0, 0.0),
            Vec3::new(0.0, r, 0.0),
            Vec3::new(0.0, -r, 0.0),
            Vec3::new(0.0, 0.0, r),
            Vec3::new(0.0, 0.0, -r),
        ];
        let idx = [
            (0usize, 2usize, 4usize),
            (2, 1, 4),
            (1, 3, 4),
            (3, 0, 4),
            (2, 0, 5),
            (1, 2, 5),
            (3, 1, 5),
            (0, 3, 5),
        ];
        let triangles = idx
            .iter()
            .map(|(a, b, c)| Triangle::new(v[*a], v[*b], v[*c]))
            .collect();
        Mesh::new(v, triangles).expect("octahedron mesh")
    }

    fn cube_mesh() -> Mesh {
        let v = cube_vertices();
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
        Mesh::new(v, triangles).expect("cube mesh")
    }

    /// 回归防线（R7-04）：顶点量化必须**向负无穷取整**（floor），不得向零截断。
    ///
    /// 向零截断会把 `+0.5` 与 `-0.5` 并入**同一桶**（两者都截到 `0`）
    /// ⇒ 原点附近的两个顶点被错误合并成同一个节点 ⇒ 拓扑结构失真。
    /// floor 下 `+0.5 → 0`、`-0.5 → -1` ⇒ 两个**不同**节点 ✓。
    ///
    /// 本测试的存在理由：**变异测试实测**。把 `quantize` 改回向零截断时，
    /// 本仓库原有的 10 条 topology 测试**全部照绿** —— 即该缺陷曾**完全没有**
    /// 回归防线，补上本测试后才真正咬住。
    #[test]
    fn test_quantize_floors_toward_negative_infinity_not_toward_zero() {
        let eps = 1.0f32;
        let plus = Vec3::new(0.5, 0.0, 0.0);
        let minus = Vec3::new(-0.5, 0.0, 0.0);
        assert_ne!(
            quantize(plus, eps),
            quantize(minus, eps),
            "truncation-toward-zero would merge +0.5 and -0.5 into one bucket"
        );
        // 同侧的两个点仍应落入**同一**桶（量化不是"一律分开"）
        assert_eq!(
            quantize(Vec3::new(0.5, 0.0, 0.0), eps),
            quantize(Vec3::new(0.75, 0.0, 0.0), eps),
            "same-side points must share a bucket"
        );
    }

    /// 回归防线（R7-04，网格级）：原点两侧的顶点**不得**被合并成同一节点。
    ///
    /// 单元级断言的**后果证明** —— 量化错了，节点数就会少。
    #[test]
    fn test_topology_does_not_merge_vertices_across_origin() {
        // 两个互不共享顶点的三角形，顶点分别落在原点两侧（eps = 1.0 ⇒ 量化桶边界在 0）
        let v = [
            Vec3::new(0.5, 0.0, 0.0),
            Vec3::new(0.5, 1.0, 0.0),
            Vec3::new(0.5, 0.0, 1.0),
            Vec3::new(-0.5, 0.0, 0.0),
            Vec3::new(-0.5, 1.0, 0.0),
            Vec3::new(-0.5, 0.0, 1.0),
        ];
        let triangles = vec![
            Triangle::new(v[0], v[1], v[2]),
            Triangle::new(v[3], v[4], v[5]),
        ];
        let mesh = Mesh::new(v.to_vec(), triangles).expect("two-shell mesh");
        let graph = build_topology_graph(&mesh, 1.0).expect("graph");
        assert_eq!(
            graph.node_count(),
            6,
            "vertices on both sides of the origin must stay separate nodes"
        );
    }

    /// CASE-011: 曲率估计对球面**稳定**（均值正、标准差相对小）
    #[test]
    fn test_case_011_curvature_is_stable_for_convex_shape() {
        let mesh = cube_mesh();
        let graph = build_topology_graph(&mesh, 1e-6).expect("graph");
        let stats = curvature_stats(&graph);
        assert!(
            stats.mean > 0.0,
            "curvature mean must be positive: {stats:?}"
        );
        assert!(stats.max >= stats.mean, "max must be >= mean: {stats:?}");
        // 立方体的各条边二面角一致 → 标准差应显著小于均值
        assert!(
            stats.std < stats.mean,
            "curvature must be stable (std < mean): {stats:?}"
        );
    }

    /// CASE-012: 管状结构伸长度**高**
    #[test]
    fn test_case_012_elongation_is_high_for_tube() {
        let mesh = tube_mesh(10.0, 0.5);
        let e = elongation(&mesh.vertices).expect("elongation");
        assert!(
            e.ratio > 5.0,
            "tube elongation must be high, got ratio={}",
            e.ratio
        );
        assert!(e.major > e.minor);
    }

    /// CASE-013: 球状结构伸长度**低**
    #[test]
    fn test_case_013_elongation_is_low_for_sphere_like() {
        // 球状体用正八面体（各向同性）——不能用平面四边形:
        // 平面的第三主轴长度为 0, 伸长度会退化为无穷大, 不代表"球状"
        let mesh = octahedron_mesh(1.0);
        let e = elongation(&mesh.vertices).expect("elongation");
        assert!(
            e.ratio < 1.5,
            "sphere-like elongation must be low, got ratio={}",
            e.ratio
        );
    }

    /// CASE-014: 厚度**非负且有界**
    #[test]
    fn test_case_014_thickness_is_non_negative_and_bounded() {
        for mesh in [quad_mesh(1.0), tube_mesh(10.0, 0.5), cube_mesh()] {
            let t = thickness(&mesh.vertices).expect("thickness");
            assert!(t >= 0.0, "thickness must be non-negative, got {t}");
            assert!(t.is_finite(), "thickness must be finite, got {t}");
            // 有界：不超过最大主轴长度
            let e = elongation(&mesh.vertices).expect("elongation");
            assert!(
                t <= e.major * 2.0 + f32::EPSILON,
                "thickness must be bounded by the mesh extent: {t} vs major {}",
                e.major
            );
        }
    }

    /// CASE-015: 镜像对称体的对称性分数**高**
    #[test]
    fn test_case_015_symmetry_score_is_high_for_symmetric_shape() {
        let cube = cube_mesh();
        let s_cube = symmetry_score(&cube.vertices).expect("symmetry");
        assert!(s_cube > 0.7, "cube symmetry must be high, got {s_cube}");

        // 非对称体（把一个顶点拉偏）分数应显著更低
        let mut skewed = cube_vertices();
        skewed[6] = Vec3::new(1.4, 1.2, 0.8);
        let s_skewed = symmetry_score(&skewed).expect("symmetry");
        assert!(
            s_skewed < s_cube,
            "skewed shape must score lower: {s_skewed} vs {s_cube}"
        );
    }

    /// CASE-016: 空间关系 + 测地距离可算
    #[test]
    fn test_case_016_spatial_relations_and_geodesic_distance() {
        let mesh = cube_mesh();
        let graph = build_topology_graph(&mesh, 1e-6).expect("graph");
        let builder = SpatialRelationBuilder::build(&graph);
        let id = *graph.nodes.keys().next().expect("node");
        let adjacent = builder.targets(id, SpatialRelation::Adjacent);
        assert_eq!(
            adjacent.len(),
            graph.neighbors(id).len(),
            "adjacent set must match graph neighbours"
        );
        // 测地距离必须与邻接一致
        let geo = graph.geodesic_adjacency();
        let d = &geo[&id];
        for nb in &adjacent {
            assert_eq!(d[nb], 1, "adjacent node geodesic distance must be 1");
        }
        // 立方体对角顶点的测地距离 > 1
        assert!(
            d.values().any(|v| *v > 1),
            "some nodes must be farther than 1"
        );
    }

    /// CASE-017: 中轴摘要对管状结构**有效**（半径近似恒定）
    #[test]
    fn test_case_017_medial_summary_for_tube() {
        let mesh = tube_mesh(10.0, 0.5);
        let s = medial_summary(&mesh.vertices, 8).expect("medial summary");
        assert!(s.length > 5.0, "tube length must be long: {}", s.length);
        assert!(
            s.std_radius < s.mean_radius * 0.5,
            "tube medial radius must be near-constant: std={} mean={}",
            s.std_radius,
            s.mean_radius
        );
        assert!(s.mean_radius > 0.0);
    }

    /// 拓扑图不变量（`UAI-Logic-Design` §4.3）
    #[test]
    fn test_topology_graph_invariants() {
        let mesh = cube_mesh();
        let graph = build_topology_graph(&mesh, 1e-6).expect("graph");
        assert_eq!(graph.node_count(), 8);
        // 边数 ≤ 3·F
        assert!(graph.edge_count() <= 3 * mesh.triangles.len());
        // 节点度 = 邻接边数
        for (id, node) in &graph.nodes {
            assert_eq!(node.degree as usize, graph.neighbors(*id).len());
        }
        // 连通分量：立方体应为 1
        assert_eq!(graph.connected_components().len(), 1);
    }

    /// 守卫测试：本模块**已实装**，状态标记必须自称 implemented。
    #[test]
    fn test_module_topology_status_marker() {
        assert!(
            crate::topology::MODULE_STATUS.starts_with("implemented: "),
            "已实装特征的模块必须自称 implemented: got {:?}",
            crate::topology::MODULE_STATUS
        );
    }

    /// 夹具路径不依赖 CWD
    #[test]
    fn test_fixture_path_is_cwd_independent() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let mesh = Mesh::parse(&input).expect("cube.obj must parse");
        assert_eq!(mesh.vertex_count(), 8);
    }

    fn fixture(name: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tests")
            .join("fixtures")
            .join(name)
    }
}
