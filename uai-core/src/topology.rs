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
//! | 节点曲率 | 离散 Laplace–Beltrami 平均曲率 `H(v) = ‖Σ_j (cot α + cot β)·(x_v − x_j)‖ / (4·A_v)`（余切 Laplacian） | 平面内部 → 0；球面 → `1/r`；立方体 → 正且均匀 |
//! | 伸长度 | PCA 主轴长度比 `√(λ0/λ2)` | 球体 ≈ 1；管状 ≫ 1 |
//! | 厚度 | 最小主轴长度 `2√(λ2)` | 恒为非负且有界 |
//! | 对称性 | 镜像平面（过质心、垂直主轴）把**整个**顶点集映满自身时为 1，否则为 0 | 对称体高、非对称体低 |
//!
//! ## 边类型
//!
//! [`EdgeKind::Coplanar`] 标记**三角化共面缝**（如四边形面拆成两个三角形时
//! 引入的对角线）：它参与连通性，但**不**计入节点度数与结构邻接。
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
    /// 共面缝（恰有 2 个面邻接，但二面角 ≈ 0）
    ///
    /// 这类边**不是**真实拓扑特征，而是三角化表示的产物：例如把立方体的
    /// 一个四边形面拆成两个三角形时引入的对角线。它必须参与连通性
    /// （否则同一个平面上的两个三角形会被判成两个互不相连的区域），
    /// 但**不得**计入节点 `degree`，也不得计入结构邻接 ——
    /// 否则一个标准立方体会得到 18 条边、且角点度不再是 3。
    ///
    /// 移植自 dev 7d3011d：区分三角化共面缝与真实结构边。
    Coplanar,
}

/// 拓扑图节点
#[derive(Debug, Clone)]
pub struct GraphNode {
    /// 节点 ID
    pub id: NodeId,
    /// 位置（合并后代表位置）
    pub position: Vec3,
    /// 度数（**结构边数**：排除三角化共面缝，与 [`TopologyGraph::neighbors`] 同口径）
    pub degree: u32,
    /// 邻接面法向均值
    pub normal: Option<Vec3>,
    /// 节点曲率（见模块文档的定义）
    pub curvature: Option<f32>,
    /// **折角**：该节点处相邻两面法向的**最大夹角**（弧度，`[0, π]`）
    ///
    /// 口径：节点每条**恰有 2 个相邻面**的边，取该边两侧面法向的夹角
    /// （`acos(n₁·n₂)`），节点取其最大值。
    ///
    /// - 平滑曲面（球 / 柱 / 圆环）：相邻面法向夹角很小 ⇒ 折角 ≈ 0；
    /// - 锐边（立方体的棱、铰接处的 90° 折角）：夹角 ≈ 90° ⇒ 折角显著；
    /// - **共面缝**（三角化产物）夹角 ≈ 0，不抬高折角 ⇒ 与结构边口径一致。
    ///
    /// 该量是**角度**（无量纲），与 [`Self::curvature`] 的曲率幅值
    /// （量纲 1/长度）不同：折角**不随网格尺度变化**，
    /// 因此可直接用作阈值判据（见 [`crate::joint`] 的关节性证据）。
    ///
    /// 已知局限：相邻两面若**缠绕方向相反**（网格法向不一致），
    /// 夹角会趋近 π 而被误读为折角 —— 这属于网格质量问题，
    /// 不是几何上的真实折角。
    pub crease_angle: Option<f32>,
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
    /// 邻接表（**全量**：含共面缝，用于连通性）
    ///
    /// 共面缝是三角化产物、不是真实结构连接，但它**必须**参与连通性 ——
    /// 否则同一个平面上的两个三角形会被判成两个互不相连的区域。
    /// 真实结构邻接见 [`TopologyGraph::neighbors`]。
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

    /// 邻接节点（**结构邻接**：排除共面缝）
    ///
    /// 与 [`GraphNode::degree`] 的口径保持一致（不变式 `degree == neighbors().len()`）。
    /// 共面缝只用于连通性（见 [`Self::adjacency`]），不代表真实拓扑连接。
    ///
    /// 移植自 dev 7d3011d：共面缝不计入结构邻接。
    pub fn neighbors(&self, id: NodeId) -> Vec<NodeId> {
        let mut out: BTreeSet<NodeId> = BTreeSet::new();
        for edge in self.edges.values() {
            if edge.kind == EdgeKind::Coplanar {
                continue;
            }
            if edge.source == id {
                out.insert(edge.target);
            } else if edge.target == id {
                out.insert(edge.source);
            }
        }
        out.into_iter().collect()
    }

    /// 结构邻接表（排除共面缝，升序去重）
    fn structural_adjacency(&self) -> BTreeMap<NodeId, BTreeSet<NodeId>> {
        let mut out: BTreeMap<NodeId, BTreeSet<NodeId>> = BTreeMap::new();
        for edge in self.edges.values() {
            if edge.kind == EdgeKind::Coplanar {
                continue;
            }
            out.entry(edge.source).or_default().insert(edge.target);
            out.entry(edge.target).or_default().insert(edge.source);
        }
        out
    }

    /// 连通分量（`UAI-Logic-Design` §4.4）
    ///
    /// **按全量边计算**（含共面缝）：同一平面上的两个三角形必须落在同一个分量里，
    /// 否则三角化缝会把一个平面切碎成若干"互不相连"的区域。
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
                if let Some(neighbors) = self.adjacency.get(&node) {
                    for nb in neighbors {
                        if !visited.contains(nb) {
                            queue.push_back(*nb);
                        }
                    }
                }
            }
            components.push(component);
        }
        components
    }

    /// 测地距离（无权 BFS，`UAI-Logic-Design` §4.3 的 `geodesic_adjacency`）
    ///
    /// 走**结构邻接**（排除共面缝）：测地距离度量的是"真实拓扑上相隔几步"，
    /// 与 [`Self::neighbors`] 的口径一致。
    pub fn geodesic_adjacency(&self) -> BTreeMap<NodeId, BTreeMap<NodeId, u32>> {
        let adjacency = self.structural_adjacency();
        let mut result: BTreeMap<NodeId, BTreeMap<NodeId, u32>> = BTreeMap::new();
        for start in self.nodes.keys() {
            let mut dist: BTreeMap<NodeId, u32> = BTreeMap::new();
            let mut queue = VecDeque::from([*start]);
            dist.insert(*start, 0);
            while let Some(node) = queue.pop_front() {
                let d = dist[&node];
                if let Some(neighbors) = adjacency.get(&node) {
                    for nb in neighbors {
                        if let Entry::Vacant(slot) = dist.entry(*nb) {
                            slot.insert(d + 1);
                            queue.push_back(*nb);
                        }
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

/// 共面判定阈值（弧度）：二面角小于该值即视为三角化缝
///
/// 取 1e-3 rad（~0.057°）：远大于 f32 在该量级下的舍入噪声，又远小于任何
/// 真实结构折角（立方体 90° = 1.5708 rad）。
///
/// 移植自 dev 7d3011d。
pub const COPLANAR_ANGLE_EPS: f32 = 1e-3;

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
    let (edges, node_normals, crease_angles) = build_edges(mesh, merge_eps, &position_to_id);
    let (adjacency, structural) = build_adjacency(&edges);
    assign_node_attributes(&mut nodes, &structural, &node_normals, &crease_angles);

    let mut graph = TopologyGraph {
        nodes,
        edges,
        adjacency,
    };
    compute_node_curvature(&mut graph, mesh, merge_eps, &position_to_id);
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
                crease_angle: None,
            },
        );
    }
    (nodes, position_to_id)
}

/// 边构建 + 面邻接计数
///
/// 返回 `(边表, 节点 → 邻接面法向列表, 节点 → 折角)`。
///
/// **共面缝判定（移植自 dev 7d3011d）**：边表记录每条边相邻的**面下标**（而非仅计数），
/// 只有拿到具体面才能算二面角，进而把"三角化共面缝"与"真实结构边"区分开。
///
/// **折角**：每条恰有 2 个相邻面的边，其两侧面法向的夹角即该边的二面角；
/// 节点取其所有边的最大值。共面缝的二面角 ≈ 0，不抬高折角。
/// `build_edges` 的返回类型
///
/// 三元组：`(边表, 节点邻面法向表, 节点折角表)`。
type EdgeBuildOutput = (
    BTreeMap<EdgeId, GraphEdge>,
    BTreeMap<NodeId, Vec<Vec3>>,
    BTreeMap<NodeId, f32>,
);

fn build_edges(
    mesh: &Mesh,
    merge_eps: f32,
    position_to_id: &BTreeMap<PositionKey, NodeId>,
) -> EdgeBuildOutput {
    let mut edges: BTreeMap<EdgeId, GraphEdge> = BTreeMap::new();
    let mut edge_key_to_id: BTreeMap<(NodeId, NodeId), EdgeId> = BTreeMap::new();
    let mut edge_faces: BTreeMap<EdgeId, Vec<usize>> = BTreeMap::new();
    let mut node_normals: BTreeMap<NodeId, Vec<Vec3>> = BTreeMap::new();
    let mut next_edge = 0u32;

    // 预计算单位面法向（按三角形下标），供二面角判定使用
    let unit_normals: Vec<Option<Vec3>> = mesh
        .triangles
        .iter()
        .map(crate::mesh::Triangle::unit_normal)
        .collect();

    for (face_index, tri) in mesh.triangles.iter().enumerate() {
        let Some(n) = unit_normals[face_index] else {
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
            edge_faces.entry(edge_id).or_default().push(face_index);
            node_normals.entry(na).or_default().push(n);
            node_normals.entry(nb).or_default().push(n);
        }
    }

    // 边类型判定
    for (eid, faces) in &edge_faces {
        let Some(edge) = edges.get_mut(eid) else {
            continue;
        };
        edge.kind = match faces.len() {
            1 => EdgeKind::Boundary,
            2 => {
                // 两个相邻面共面 ⇒ 该边只是三角化缝，不是结构边
                let coplanar = match (unit_normals[faces[0]], unit_normals[faces[1]]) {
                    (Some(a), Some(b)) => a.dot(&b).clamp(-1.0, 1.0).acos() <= COPLANAR_ANGLE_EPS,
                    // 法向缺失 ⇒ 退化面，不可能共面 ⇒ 判为结构边
                    _ => false,
                };
                if coplanar {
                    EdgeKind::Coplanar
                } else {
                    EdgeKind::Manifold
                }
            }
            _ => EdgeKind::NonManifold,
        };
    }
    // 折角：节点处相邻两面法向的最大夹角
    let mut crease_angles: BTreeMap<NodeId, f32> = BTreeMap::new();
    for (eid, faces) in &edge_faces {
        if faces.len() != 2 {
            continue; // 边界边（1 面）/ 非流形边（>2 面）不参与折角
        }
        let (Some(a), Some(b)) = (unit_normals[faces[0]], unit_normals[faces[1]]) else {
            continue; // 退化面无向
        };
        let angle = a.dot(&b).clamp(-1.0, 1.0).acos();
        let Some(edge) = edges.get(eid) else {
            continue;
        };
        for node in [edge.source, edge.target] {
            let slot = crease_angles.entry(node).or_insert(0.0);
            if angle > *slot {
                *slot = angle;
            }
        }
    }
    (edges, node_normals, crease_angles)
}

/// 由边表导出邻接表
///
/// 返回 `(全量邻接表, 结构邻接表)`：
///
/// - **全量邻接表含共面缝**，用于连通性 —— 同一个平面上的两个三角形必须连通，
///   否则三角化缝会把一个平面切碎成若干"互不相连"的区域；
/// - **结构邻接表排除共面缝**，用于节点度数与结构邻接
///   （不变式 `degree == neighbors().len()`）。
///
/// 移植自 dev 7d3011d。
fn build_adjacency(
    edges: &BTreeMap<EdgeId, GraphEdge>,
) -> (
    BTreeMap<NodeId, BTreeSet<NodeId>>,
    BTreeMap<NodeId, BTreeSet<NodeId>>,
) {
    let mut full: BTreeMap<NodeId, BTreeSet<NodeId>> = BTreeMap::new();
    let mut structural: BTreeMap<NodeId, BTreeSet<NodeId>> = BTreeMap::new();
    for edge in edges.values() {
        full.entry(edge.source).or_default().insert(edge.target);
        full.entry(edge.target).or_default().insert(edge.source);
        if edge.kind != EdgeKind::Coplanar {
            structural
                .entry(edge.source)
                .or_default()
                .insert(edge.target);
            structural
                .entry(edge.target)
                .or_default()
                .insert(edge.source);
        }
    }
    (full, structural)
}

/// 回填节点度数与邻接面法向均值
///
/// `degree` 取**结构邻接**的大小：共面缝是三角化产物，计入会虚高角点度
/// （移植自 dev 7d3011d）。
fn assign_node_attributes(
    nodes: &mut BTreeMap<NodeId, GraphNode>,
    structural: &BTreeMap<NodeId, BTreeSet<NodeId>>,
    node_normals: &BTreeMap<NodeId, Vec<Vec3>>,
    crease_angles: &BTreeMap<NodeId, f32>,
) {
    for (id, node) in &mut *nodes {
        node.degree = structural
            .get(id)
            .map_or(0u32, |s| u32::try_from(s.len()).unwrap_or(u32::MAX));
        node.crease_angle = crease_angles.get(id).copied();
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

/// 节点曲率 = 离散 Laplace–Beltrami 平均曲率（余切 Laplacian，见模块文档定义）
///
/// 移植自 dev 2ce33ea：算子改为离散 Laplace–Beltrami 平均曲率（余切 Laplacian）。
///
/// `H(v) = ‖Σ_{j∈N(v)} (cot α_vj + cot β_vj)·(x_v − x_j)‖ / (4·A_v)`
///
/// - `α_vj` / `β_vj` = 边 (v,j) 两侧三角形里**位于对角**的那个角；
/// - `A_v` = 关联三角面面积之和的 1/3（重心坐标面积）。
///
/// **为什么不用二面角代理量。** 旧实现取"边两端点邻接面法向的夹角"作代理，
/// 它（连同 dev 原来的 `½‖Σ_e θ_e·t̂_e‖/A_v` 形式）测的是**角度**而不是曲率：
/// 弦向相对外法向的径向分量本身是 `−sin(ψ/2) = O(h)`（ψ = 相邻顶点的球心角），
/// 再乘上 `θ_e·l_e = O(h²)`，分子是 `O(h³)`、除以 `O(h²)` 的面积后剩 `O(h)` ——
/// 网格越细结果越趋于 0，而不是收敛到 `1/r`。
///
/// 余切形式没有这个问题：`Σ_j c_j·(x_v−x_j)` 的切向分量在对称价数下相消，
/// 径向分量与 `A_v ∝ l²` 同阶，两者相除给常数 `1/r`。可解析验算：
///
/// - 正八面体（外接球半径 `r`）：`H = 1/r`；
/// - 正四面体（棱长 `a`）：`H = 2√6 / (3a)`。
///
/// 边界边只有 1 个相邻面，只取该面的余切（Neumann 型处理）。
/// 已知局限：`A_v` 用重心面积，严格做法是 Voronoi / 混合面积；
/// 对价数远离 6 的顶点偏差较大；无关联面时曲率为 `None`。
fn compute_node_curvature(
    graph: &mut TopologyGraph,
    mesh: &Mesh,
    merge_eps: f32,
    position_to_id: &BTreeMap<PositionKey, NodeId>,
) {
    // 三角面 → 拓扑节点三元组（跳过退化面与合并后自环的面）
    let mut faces: Vec<[NodeId; 3]> = Vec::with_capacity(mesh.triangles.len());
    let mut face_areas: Vec<f32> = Vec::with_capacity(mesh.triangles.len());
    for tri in &mesh.triangles {
        if tri.unit_normal().is_none() {
            continue; // 退化面不参与曲率
        }
        let ids = [
            position_to_id.get(&quantize(tri.v0, merge_eps)).copied(),
            position_to_id.get(&quantize(tri.v1, merge_eps)).copied(),
            position_to_id.get(&quantize(tri.v2, merge_eps)).copied(),
        ];
        let (Some(n0), Some(n1), Some(n2)) = (ids[0], ids[1], ids[2]) else {
            continue;
        };
        if n0 == n1 || n1 == n2 || n0 == n2 {
            continue; // 合并后自环的面
        }
        faces.push([n0, n1, n2]);
        face_areas.push(tri.area());
    }

    let curvature = mean_curvature_per_node(&faces, &face_areas, &graph.nodes);
    for (id, node) in &mut graph.nodes {
        node.curvature = curvature.get(id).copied();
    }
}

/// 逐节点平均曲率幅值（离散 Laplace–Beltrami 算子）
///
/// 见 [`compute_node_curvature`] 的公式与推导。
fn mean_curvature_per_node(
    faces: &[[NodeId; 3]],
    face_areas: &[f32],
    nodes: &BTreeMap<NodeId, GraphNode>,
) -> BTreeMap<NodeId, f32> {
    // 边 → (相邻面下标, 该面中位于对角的顶点)
    let mut edge_faces: BTreeMap<(NodeId, NodeId), Vec<(usize, NodeId)>> = BTreeMap::new();
    for (face_index, ids) in faces.iter().enumerate() {
        for (p, q, opposite) in [
            (ids[0], ids[1], ids[2]),
            (ids[1], ids[2], ids[0]),
            (ids[2], ids[0], ids[1]),
        ] {
            if p == q {
                continue;
            }
            let key = if p <= q { (p, q) } else { (q, p) };
            edge_faces
                .entry(key)
                .or_default()
                .push((face_index, opposite));
        }
    }

    // 重心面积：A_v = Σ(area_i / 3)
    let mut area_sum: BTreeMap<NodeId, f32> = BTreeMap::new();
    for (face_index, ids) in faces.iter().enumerate() {
        let share = face_areas.get(face_index).copied().unwrap_or(0.0) / 3.0;
        for id in ids {
            *area_sum.entry(*id).or_insert(0.0) += share;
        }
    }

    // 曲率向量：Σ_j c_j·(x_v − x_j)
    let mut curvature_vector: BTreeMap<NodeId, Vec3> = BTreeMap::new();
    for ((a, b), incident) in &edge_faces {
        // 非流形边（多于 2 个相邻面）不参与累加
        if incident.len() > 2 {
            continue;
        }
        let weight: f32 = incident
            .iter()
            .filter_map(|(face_index, opposite)| cotangent_at(faces, nodes, *face_index, *opposite))
            .sum();
        if weight == 0.0 {
            continue;
        }
        let (Some(pa), Some(pb)) = (
            nodes.get(a).map(|n| n.position),
            nodes.get(b).map(|n| n.position),
        ) else {
            continue;
        };
        let delta = pa - pb; // 指向 a
        for (id, dir) in [(*a, delta), (*b, -delta)] {
            let acc = curvature_vector.entry(id).or_insert_with(Vec3::zeros);
            *acc += weight * dir;
        }
    }

    let mut out = BTreeMap::new();
    for id in faces.iter().flatten().copied().collect::<BTreeSet<_>>() {
        let area = area_sum.get(&id).copied().unwrap_or(0.0);
        let magnitude = if area > 0.0 {
            curvature_vector
                .get(&id)
                .map_or(0.0, |v| v.norm() / (4.0 * area))
        } else {
            0.0
        };
        out.insert(
            id,
            if magnitude.is_finite() {
                magnitude
            } else {
                0.0
            },
        );
    }
    out
}

/// 三角形在指定顶点处的余切 `cot(角)`
///
/// 退化三角形（零长邻边或零面积）返回 `None`。
fn cotangent_at(
    faces: &[[NodeId; 3]],
    nodes: &BTreeMap<NodeId, GraphNode>,
    face_index: usize,
    corner: NodeId,
) -> Option<f32> {
    let ids = faces.get(face_index)?;
    let position = |id: NodeId| nodes.get(&id).map(|n| n.position);
    let (p, q) = (ids[0], ids[1]);
    let (a, b) = if corner == p {
        (q, ids[2])
    } else if corner == q {
        (p, ids[2])
    } else {
        (p, q)
    };
    let (Some(va), Some(vb), Some(vc)) = (position(a), position(b), position(corner)) else {
        return None;
    };
    // 角在 vc 处，两条邻边为 vc→va 与 vc→vb
    let e1 = va - vc;
    let e2 = vb - vc;
    let (n1, n2) = (e1.norm(), e2.norm());
    if !(n1 > 0.0) || !(n2 > 0.0) {
        return None;
    }
    let cos_v = (e1.dot(&e2) / (n1 * n2)).clamp(-1.0, 1.0);
    let sin_v = e1.cross(&e2).norm() / (n1 * n2);
    if sin_v <= 1e-9 {
        return None; // 退化三角形
    }
    Some(cos_v / sin_v)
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

/// 主轴方向的**符号规范化**（B-42）
///
/// `SymmetricEigen` 返回的特征向量满足 `v` 与 `-v` 等价（符号任意），直接使用
/// 会让下游关节轴方向**不可复现**。本函数把每个方向映射到**唯一**的符号代表：
///
/// - 判定分量 = **绝对值最大**的分量；若多个分量的绝对值并列且为最大，
///   取**索引最小**者（`x` → `y` → `z`）；
/// - 判定分量为负 ⇒ 整个向量取反；为正 ⇒ 原样返回；
/// - 零向量原样返回（不 panic）。
///
/// 判定只依赖向量自身的三个分量 ⇒ **纯函数**：同一向量恒得同一结果，与顶点
/// 输入顺序无关（`principal_axes` 已按字典序预排序，满足 D-43 要求）。
///
/// 取反是 IEEE-754 的精确运算，不改变向量的模长，故特征向量的正交性与单位性
/// 均不受影响。
fn normalize_axis_sign(dir: Vec3) -> Vec3 {
    let (ax, ay, az) = (dir.x.abs(), dir.y.abs(), dir.z.abs());
    // 判定分量：绝对值最大者；并列时取**索引最小**者（`>=` 保证并列不覆盖先者）
    let judge = if ax >= ay && ax >= az {
        dir.x
    } else if ay >= az {
        dir.y
    } else {
        dir.z
    };
    if judge < 0.0 {
        -dir
    } else {
        dir
    }
}

/// 顶点集的 PCA 主轴
///
/// **先按坐标字典序排序再累加（D-43 确定性要求）。** 协方差是浮点逐项累加，
/// 求和顺序改变会带来 `1e-8` 量级的差异；而近似共线的点云（一主两小）里两个
/// 小特征值近乎简并，对应主轴的条件数极差，上述差异足以把它转出一个可见的
/// 角度差。于是特征值本身仍然一致（谱对扰动稳健），但**沿简并轴的支撑区间会变**。
/// 排序把"任意输入排列"映射到唯一的累加顺序，于是结果逐位可复现，
/// 而不是"误差在容差内"。
///
/// **特征向量的符号被规范化（B-42）。** `SymmetricEigen` 的特征向量满足 `v` 与
/// `-v` 等价，符号任意 ⇒ 直接输出会让下游关节轴方向不可复现。故在按特征值
/// 降序排好序之后，每个方向统一经 `normalize_axis_sign` 处理：判定分量
/// （绝对值最大、并列取首个索引）为正。规范化是纯函数，不影响上面的
/// 输入序无关性。
///
/// 移植自 dev eb5fae4。
pub fn principal_axes(vertices: &[Vec3]) -> Option<PrincipalAxes> {
    if vertices.len() < 3 {
        return None;
    }
    let mut sorted = vertices.to_vec();
    // `partial_cmp` 遇 NaN 返回 None；用 `total_cmp` 保证全序且不 panic。
    sorted.sort_by(|a, b| {
        a.x.total_cmp(&b.x)
            .then_with(|| a.y.total_cmp(&b.y))
            .then_with(|| a.z.total_cmp(&b.z))
    });
    let vertices = sorted.as_slice();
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
        directions: [
            normalize_axis_sign(pairs[0].1),
            normalize_axis_sign(pairs[1].1),
            normalize_axis_sign(pairs[2].1),
        ],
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

/// 对称性匹配的**相对**容差（相对平均半径）
///
/// 镜像匹配是"反射点落在容差内"的判定，而网格坐标的量级不固定，
/// 故用相对容差：容差 = 平均半径 × 本系数。
///
/// 移植自 dev eb5fae4（dev 用的是绝对容差 `1e-4`）。
pub const SYMMETRY_MATCH_TOLERANCE_RATIO: f32 = 1e-3;

/// 对称性分数（`UAI-UT-001` CASE-015）
///
/// 定义：过质心、垂直于三个主轴的镜像平面，只有在把**整个**顶点集合映满自身时
/// 才被采纳（分数 `1.0`）；没有任何平面满足则记 `0.0`。
///
/// **判据：全匹配才算对称。** 移植自 dev eb5fae4 —— 镜像对称是物体的**整体性质**：
/// 把不对称的物体沿某平面翻过来，得到的不是它自己，也就无法据此派生出一套
/// 合理的手脚。只按"匹配比例"计分会制造**产品级假阳性**：把立方体的一个顶点
/// 拉偏后，其余 7 个顶点仍然两两镜像匹配，比例计分给出 `7/8 ≈ 0.88` ——
/// 一个明显不对称的物体会拿到接近满分的对称分，并据此生成错误的镜像骨架。
///
/// 落在平面上的顶点反射后仍是自身，天然匹配，故无需另作剔除。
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
    let tolerance = scale * SYMMETRY_MATCH_TOLERANCE_RATIO;

    // 逐个候选镜像平面判定：**全部**顶点都必须镜像命中，才认定该平面对称
    for dir in &axes.directions {
        let mut all_matched = true;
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
            if best_dist > tolerance {
                all_matched = false;
                break;
            }
        }
        if all_matched {
            return Some(1.0);
        }
    }
    Some(0.0)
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

/// 中轴主轴的**主导性**门槛：最长支撑区间必须超过中位支撑区间的该倍数，
/// 否则点云被视为各向同性、中轴直线无从谈起（摘要返回 `None`）。
///
/// 取 2.0 与伸长度的定义对齐：2:1 的主次区间比对应伸长度 0.5，
/// 即"人眼已能明确辨认为杆状"。
///
/// 移植自 dev eb5fae4。
pub const MEDIAL_AXIS_DOMINANCE_RATIO: f32 = 2.0;

/// 计算中轴摘要
///
/// **各向同性的点云会被拒绝（返回 `None`）。** 本实现只建模**一根直线**，
/// 所以它只对"杆状"点云成立。球体/立方体的三向支撑区间完全相等，PCA 会
/// **任意**挑一条直径 —— 由此算出的"半径"是点到任意过心直线的平均距离，
/// 与真实半径毫无关系；"长度"则恒等于直径。两个数字单独看都像合理输出，
/// 合起来自相矛盾（线的半径不可能等于球的半径），却足以让下游据此生成一条
/// **纯属虚构**的骨架主轴。故此处在无主导轴时明确返回 `None`，
/// 由调用方按"无中轴"处理。
pub fn medial_summary(vertices: &[Vec3], slices: usize) -> Option<MedialSummary> {
    let axes = principal_axes(vertices)?;
    // 移植自 dev eb5fae4：无主导轴则拒绝编造中轴
    let extents = support_extents(vertices, &axes.directions);
    let mut ranked = extents;
    ranked.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    let (longest, median) = (ranked[0], ranked[1]);
    // 写成 `!(a > b)` 而非 `a <= b` 是**故意的**：若某个投影是 NaN，前者为真
    // （视为"无主导轴" → 拒绝出轴），后者为假（会误判为有主导轴并编造一条轴）。
    // 保守方向必须是"不给结果"，所以保留取反写法。
    if !(longest > median * MEDIAL_AXIS_DOMINANCE_RATIO) {
        return None;
    }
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

/// 各主轴方向上的**支撑区间**（投影极差）
///
/// 与主轴**同序**（第 `i` 项对应 `axes[i]`）。
fn support_extents(vertices: &[Vec3], axes: &[Vec3; 3]) -> [f32; 3] {
    let mut extents = [0.0f32; 3];
    for (slot, axis) in extents.iter_mut().zip(axes.iter()) {
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for v in vertices {
            let projection = v.dot(axis);
            lo = lo.min(projection);
            hi = hi.max(projection);
        }
        *slot = if lo.is_finite() && hi.is_finite() {
            hi - lo
        } else {
            0.0
        };
    }
    extents
}

/// 模块实现状态标记
///
/// 业务实现落地时**必须**同步更新本常量与
/// [`test_module_topology_status_marker`] 中的期望值——两处不一致即测试失败。
pub(crate) const MODULE_STATUS: &str = "implemented: 拓扑图与几何特征抽取已实装 (CASE 011-016)";

#[cfg(test)]
mod tests {
    // 测试里对 f32 用**精确**比较是刻意的，不是疏漏：
    // 确定性断言（D-43）要的就是"同输入字节级同输出"，用容差反而看不出漂移。
    // 只在测试作用域内关闭，lib 代码仍受 float_cmp 约束。
    #![allow(clippy::float_cmp)]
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
        // 节点度 = 结构邻接数
        for (id, node) in &graph.nodes {
            assert_eq!(node.degree as usize, graph.neighbors(*id).len());
        }
        // 连通分量：立方体应为 1
        assert_eq!(graph.connected_components().len(), 1);
    }

    // ============================================================
    // 移植自 dev 的几何正确性回归测试（见 RGS-SPEC-P0P1-FIX §5.3）
    // ============================================================

    /// 三角化共面缝必须与真实结构边区分开（移植自 dev 7d3011d / 2afff8f）
    ///
    /// 立方体的每个四边形面都被拆成两个三角形，两者共享一条**共面**对角线 ——
    /// 那是三角化表示的产物，不是真实拓扑。标准立方体因此是
    /// 12 条真实结构边 + 6 条共面缝，角点度数必须全为 3（而不是被缝虚高成 4）。
    #[test]
    fn test_coplanar_seams_are_not_structural_edges() {
        let mesh = cube_mesh();
        let graph = build_topology_graph(&mesh, 1e-6).expect("graph");
        let structural = graph
            .edges
            .values()
            .filter(|e| e.kind != EdgeKind::Coplanar)
            .count();
        let seams = graph
            .edges
            .values()
            .filter(|e| e.kind == EdgeKind::Coplanar)
            .count();
        assert_eq!(
            structural, 12,
            "a cube has exactly 12 real structural edges, got {structural}"
        );
        assert_eq!(
            seams, 6,
            "6 quad faces each contribute one coplanar triangulation seam, got {seams}"
        );
        assert!(
            graph.nodes.values().all(|n| n.degree == 3),
            "every cube corner has degree 3, got {:?}",
            graph
                .nodes
                .values()
                .map(|n| (n.id, n.degree))
                .collect::<Vec<_>>()
        );
        // 共面缝仍参与连通性：立方体必须是一个连通分量
        assert_eq!(
            graph.connected_components().len(),
            1,
            "coplanar seams must not split a flat face into two components"
        );
    }

    /// 平均曲率必须收敛到 `1/r`，而不是随网格加密趋于 0（移植自 dev 2ce33ea）
    ///
    /// 正八面体（外接球半径 `r`）的离散平均曲率可解析验得 `H = 1/r`。
    /// 旧实现（二面角代理量）给出的是**角度**，与尺度无关 —— 所以下面的
    /// **尺度协变性**断言才是本测试真正的牙齿：半径翻倍 ⇒ 曲率必须减半。
    #[test]
    fn test_mean_curvature_is_analytic_and_scale_covariant() {
        let unit = build_topology_graph(&octahedron_mesh(1.0), 1e-6).expect("graph");
        let stats = curvature_stats(&unit);
        assert!(
            (stats.mean - 1.0).abs() < 1e-3,
            "unit octahedron must have mean curvature 1/r = 1.0, got {}",
            stats.mean
        );
        assert!(
            stats.std < stats.mean,
            "curvature must be uniform on a regular solid: {stats:?}"
        );

        // 尺度协变性：H ∝ 1/长度 ⇒ 半径翻倍 ⇒ 曲率减半
        let scaled = build_topology_graph(&octahedron_mesh(2.0), 1e-6).expect("graph");
        let scaled_stats = curvature_stats(&scaled);
        assert!(
            (scaled_stats.mean - 0.5).abs() < 1e-3,
            "scaled octahedron must have mean curvature 0.5, got {}",
            scaled_stats.mean
        );
    }

    /// PCA 必须与输入顺序无关（移植自 dev eb5fae4）
    ///
    /// 协方差是浮点逐项累加：若不先把点排序，同一批点的不同排列会给出
    /// `1e-8` 量级的协方差差异；而近似共线的点云里两个小特征值近乎简并，
    /// 对应主轴的条件数极差 —— 特征值本身仍一致，**沿简并轴的支撑区间**却会变。
    #[test]
    fn test_principal_axes_is_invariant_to_input_order() {
        let vertices = near_collinear_cloud();
        let forward = principal_axes(&vertices).expect("axes");
        let mut reversed = vertices.clone();
        reversed.reverse();
        let backward = principal_axes(&reversed).expect("axes");
        assert_eq!(
            forward.eigenvalues, backward.eigenvalues,
            "eigenvalues must be bit-identical regardless of input order"
        );
        for i in 0..3 {
            let a = forward.directions[i];
            let b = backward.directions[i];
            assert!(
                a.x == b.x && a.y == b.y && a.z == b.z,
                "principal axis {i} must be bit-identical regardless of input order: \
                 ({}, {}, {}) vs ({}, {}, {})",
                a.x,
                a.y,
                a.z,
                b.x,
                b.y,
                b.z
            );
        }
    }

    /// 主轴方向的**符号**必须规范化（B-42）
    ///
    /// `SymmetricEigen` 的特征向量 `v` 与 `-v` 等价（符号任意）⇒ 下游关节轴方向
    /// **不可复现**。本测试断言两件事：
    /// ① 每个主轴方向的判定分量（绝对值最大、并列取**首个索引**）为正；
    /// ② 同一输入两次调用**逐位相等**（规范化是纯函数，无随机性）。
    #[test]
    fn test_principal_axes_sign_is_canonical() {
        // 各向异性点云：沿 x 轴明显拉长（y / z 方向窄）
        let vertices = vec![
            Vec3::new(-4.0, -0.4, 0.2),
            Vec3::new(-2.0, 0.3, -0.3),
            Vec3::new(-0.5, -0.2, 0.5),
            Vec3::new(1.0, 0.5, -0.4),
            Vec3::new(3.0, -0.3, 0.1),
            Vec3::new(5.0, 0.1, 0.3),
        ];
        let axes = principal_axes(&vertices).expect("axes");

        // ① 判定分量为正（绝对值最大者，并列时取首个索引）
        for (i, dir) in axes.directions.iter().enumerate() {
            let comps = [dir.x, dir.y, dir.z];
            // 严格 `>` ⇒ 并列时保留**索引最小**者（与 `normalize_axis_sign` 同口径）
            let idx = comps.iter().enumerate().fold(0usize, |best, (j, c)| {
                if c.abs() > comps[best].abs() {
                    j
                } else {
                    best
                }
            });
            assert!(
                comps[idx] > 0.0,
                "principal axis {i} must have a positive dominant component: {dir:?}"
            );
        }

        // 主轴确实沿 +x（各向异性方向被正确认出），而不是任意的镜像方向
        assert!(
            axes.directions[0].x > 0.5,
            "the major axis must point along +x, got {:?}",
            axes.directions[0]
        );

        // ② 确定性：同一输入两次调用必须逐位相等
        let again = principal_axes(&vertices).expect("axes");
        for i in 0..3 {
            let a = axes.directions[i];
            let b = again.directions[i];
            assert!(
                a.x == b.x && a.y == b.y && a.z == b.z,
                "principal axis {i} must be bit-identical across calls: \
                 ({}, {}, {}) vs ({}, {}, {})",
                a.x,
                a.y,
                a.z,
                b.x,
                b.y,
                b.z
            );
        }
    }

    /// 对称性必须**全有或全无**（移植自 dev eb5fae4）
    ///
    /// 把立方体的一个顶点拉偏后，其余 7 个顶点仍然两两镜像匹配 —— 按"匹配比例"
    /// 计分会给出 `7/8 ≈ 0.88` 的高分，一个明显不对称的物体会被当成对称体
    /// 并据此生成错误的镜像骨架。故镜像平面只有在把整个点集映满自身时才被采纳。
    #[test]
    fn test_symmetry_score_requires_full_mirror_match() {
        let cube = cube_vertices();
        let s_cube = symmetry_score(&cube).expect("symmetry");
        assert!(s_cube > 0.7, "cube symmetry must be high, got {s_cube}");

        let mut skewed = cube.clone();
        skewed[6] = Vec3::new(1.4, 1.2, 0.8);
        let s_skewed = symmetry_score(&skewed).expect("symmetry");
        assert!(
            s_skewed < 0.2,
            "a partially symmetric cloud must score low, got {s_skewed}"
        );
    }

    /// 各向同性点云**不得**编造中轴（移植自 dev eb5fae4）
    ///
    /// 立方体/球体的三向支撑区间完全相等，PCA 会任意挑一条直径 —— 由此算出的
    /// "半径"是点到任意过心直线的平均距离，与真实半径毫无关系；"长度"则恒等于
    /// 直径。两个数字单独看都像合理输出，合起来自相矛盾（线的半径不可能等于
    /// 球的半径）。
    #[test]
    fn test_medial_summary_declines_isotropic_cloud() {
        let cube = cube_vertices();
        assert!(
            medial_summary(&cube, 8).is_none(),
            "a cube has no dominant axis ⇒ no medial axis"
        );
        let sphere = octahedron_mesh(1.0).vertices;
        assert!(
            medial_summary(&sphere, 8).is_none(),
            "a sphere-like cloud has no dominant axis ⇒ no medial axis"
        );
        // 正例对照：管状结构仍然给出中轴（否则 `is_none()` 也可能来自函数坏了）
        let tube = tube_mesh(10.0, 0.5);
        assert!(
            medial_summary(&tube.vertices, 8).is_some(),
            "a tube must still yield a medial axis"
        );
    }

    /// 近似共线的点云（两个小特征值近乎简并 ⇒ 主轴条件数极差）
    fn near_collinear_cloud() -> Vec<Vec3> {
        (0..12)
            .map(|i| {
                let t = count_to_f32(i) * 0.37;
                Vec3::new(t, 0.02 * t.sin(), 0.015 * t.cos())
            })
            .collect()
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
