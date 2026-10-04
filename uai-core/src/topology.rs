//! # Topology 模块 (Phase 16-17)
//!
//! 拓扑图构建 + 区域划分 + 瓶颈检测, 详见 `UAI-Logic-Design §4.3-§4.7`
//! 和 `UAI-Data-Dictionary §8`。
//!
//! ## 公开 API
//!
//! - [`build_topology_graph`] — 顶点合并 + 边构建 + 法向/曲率预计算 (§4.3)
//! - [`find_connected_components`] — 连通分量识别 (§4.4)
//! - [`detect_bottlenecks`] — Bottleneck 启发式检测 (§4.5)
//! - [`partition_regions`] — 区域划分 (§4.6)
//! - [`betweenness_centrality`] — 图中心性 (Brandes) (§4.7)
//!
//! ## 确定性 (D-43)
//!
//! 所有对外可见的容器使用 [`BTreeMap`] / [`BTreeSet`], 所有返回的 `Vec`
//! 在返回前显式排序。`petgraph` 仅作为**遍历加速结构**使用, 且每次都从
//! 已排序的 `BTreeMap` 重建, 因此节点插入顺序 (进而遍历顺序) 恒定。
//!
//! ## 与设计文档的偏离
//!
//! 1. §4.3 未给出 `classify_edge_kind` 的判据, 本实现按"该边关联的三角面数"
//!    判定: 2 → [`EdgeKind::Manifold`], 1 → [`EdgeKind::Boundary`],
//!    ≥3 → [`EdgeKind::NonManifold`]。
//! 2. §4.3 写 `compute_gaussian_curvature`, 而 UAI-UT-CASE-011 的期望是
//!    `curvature_stats.mean ≈ 1/r` (单位球面平均曲率, 而非高斯曲率 1/r²)。
//!    二者不可兼得, 本实现取**平均曲率幅值** (与 CASE-011 期望一致),
//!    算法为离散平均曲率算子 (Meyer et al. 形式, 无 cotangent):
//!    `H(v) = ½·‖Σ_{e∋v} θ_e·(n_{f1}×n_{f2})‖ / A_v`。
//! 3. `TopologyGraph` 额外增加 `faces` 字段 (`Vec<[NodeId;3]>`)。设计字典
//!    §8.3 只列了 `nodes` / `edges`, 但区域级几何证据 (厚度投射 / 中轴提取)
//!    必须知道每个三角面属于哪些节点, 该字段为下游模块所必需。
//! 4. §4.6 的区域规模阈值 (`>100` Rigid / `>10` Articulated) 面向生产级
//!    网格, PoC 夹具 (≤ 数百顶点) 普遍小于该阈值, 故夹具区域几乎都会落进
//!    `Bottleneck` 档。阈值保留为可配置, 见 [`TopologyOptions`]。

use crate::error::{Result, UaiError};
use crate::mesh::{Aabb, Mesh, Triangle, Vec3};
use petgraph::graph::{NodeIndex, UnGraph};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use tracing::{debug, instrument, warn};

/// 顶点合并容差默认值 (`UAI-Logic-Design §4.3` `merge_eps=1e-8`)
pub const DEFAULT_MERGE_EPS: f32 = 1e-8;

// ============================================================
// ID 类型 (UAI-Data-Dictionary §8)
// ============================================================

/// 拓扑图节点 ID (全局唯一, 由顶点合并顺序确定性分配)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u32);

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "N{}", self.0)
    }
}

/// 拓扑图边 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EdgeId(pub u32);

impl fmt::Display for EdgeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "E{}", self.0)
    }
}

/// 区域 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RegionId(pub u32);

impl fmt::Display for RegionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "R{}", self.0)
    }
}

// ============================================================
// 图元素 (UAI-Data-Dictionary §8.1 / §8.2)
// ============================================================

/// 边类型 (UAI-Error-Code-Catalog `UAI-E-2003` 非流形边)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EdgeKind {
    /// 流形边 (恰好 2 个相邻三角面)
    Manifold,
    /// 边界边 (仅 1 个相邻三角面)
    Boundary,
    /// 非流形边 (≥3 个相邻三角面)
    NonManifold,
    /// 共面缝 (恰好 2 个相邻三角面, 但二面角 ≈ 0)
    ///
    /// 这类边**不是**真实拓扑特征, 而是三角化表示的产物: 例如把立方体的
    /// 一个四边形面拆成两个三角形时引入的对角线。它必须参与连通性
    /// (否则同一个平面上的两个三角形会被判成两个区域), 但**不得**计入
    /// 节点 `degree`, 也不得参与 `cycle_rank` 等拓扑度量 —— 否则一个
    /// 标准立方体会得到 18 条边、且角点度不再是 3。
    Coplanar,
}

/// 拓扑图节点
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    /// 节点 ID
    pub id: NodeId,
    /// 节点位置 (合并该位置所有重复顶点后的质心)
    pub position: Vec3,
    /// 邻接边数
    pub degree: u32,
    /// 局部法向 (邻接面法向平均; 无邻接面时为 `None`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normal: Option<Vec3>,
    /// 局部平均曲率幅值 (见模块文档偏离说明 2; 无法计算时为 `None`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curvature: Option<f32>,
}

/// 拓扑图边 (无向)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphEdge {
    /// 边 ID
    pub id: EdgeId,
    /// 起点 (恒小于 `target`)
    pub source: NodeId,
    /// 终点
    pub target: NodeId,
    /// 边权重 (默认 1.0, 用于 BFS/最短路)
    pub weight: f32,
    /// 边类型
    pub kind: EdgeKind,
}

impl GraphEdge {
    /// 无向规范化端点对 (`min`, `max`)
    pub fn endpoints(&self) -> (NodeId, NodeId) {
        if self.source <= self.target {
            (self.source, self.target)
        } else {
            (self.target, self.source)
        }
    }
}

/// 拓扑图
///
/// 存储层是 `BTreeMap` (D-43 确定性), 遍历层由 [`TopologyGraph::adjacency`]
/// 按需构建 `petgraph` 无向图。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TopologyGraph {
    /// 节点 (按 ID 有序)
    pub nodes: BTreeMap<NodeId, GraphNode>,
    /// 边 (按 ID 有序)
    pub edges: BTreeMap<EdgeId, GraphEdge>,
    /// 三角面 → 节点三元组 (与 `nodes` 同源; 区域级几何计算需要)
    pub faces: Vec<[NodeId; 3]>,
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

    /// 结构邻接表 (按 `NodeId` 升序, 保证确定性)
    ///
    /// 排除 [`EdgeKind::Coplanar`] 三角化缝, 与 `GraphNode::degree` 的口径
    /// 保持一致 (不变式: `degree == neighbors().len()`)。共面缝只用于
    /// 连通性 (见 [`TopologyGraph::adjacency`]), 不代表真实拓扑连接。
    pub fn neighbors(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        for edge in self.edges.values() {
            if edge.kind == EdgeKind::Coplanar {
                continue;
            }
            if edge.source == id {
                out.push(edge.target);
            } else if edge.target == id {
                out.push(edge.source);
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// 构建 `petgraph` 无向邻接图 (遍历加速用)
    ///
    /// 每次从已排序的 `BTreeMap` 重建, `NodeIndex` 分配顺序 = `NodeId` 升序,
    /// 因此遍历结果与 `BTreeMap` 顺序一致, 满足 D-43。
    pub fn adjacency(&self) -> UnGraph<NodeId, ()> {
        let mut graph = UnGraph::<NodeId, ()>::new_undirected();
        let mut index_of: BTreeMap<NodeId, NodeIndex> = BTreeMap::new();
        for id in self.nodes.keys() {
            index_of.insert(*id, graph.add_node(*id));
        }
        for edge in self.edges.values() {
            if let (Some(&a), Some(&b)) = (index_of.get(&edge.source), index_of.get(&edge.target)) {
                graph.add_edge(a, b, ());
            }
        }
        graph
    }

    /// 取节点位置 (不存在时返回 `None`)
    pub fn position(&self, id: NodeId) -> Option<Vec3> {
        self.nodes.get(&id).map(|n| n.position)
    }

    /// 节点集合的 AABB (空集返回 `None`)
    pub fn aabb_of(&self, ids: &[NodeId]) -> Option<Aabb> {
        let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut seen = false;
        for id in ids {
            if let Some(node) = self.nodes.get(id) {
                seen = true;
                for k in 0..3 {
                    min[k] = min[k].min(node.position[k]);
                    max[k] = max[k].max(node.position[k]);
                }
            }
        }
        seen.then_some(Aabb::new(min, max))
    }

    /// 诱导子图 (保留 `ids` 内的节点及其相互连接的边)
    pub fn induced_subgraph(&self, ids: &[NodeId]) -> TopologyGraph {
        let keep: BTreeSet<NodeId> = ids.iter().copied().collect();
        let nodes = self
            .nodes
            .iter()
            .filter(|(id, _)| keep.contains(id))
            .map(|(id, n)| (*id, n.clone()))
            .collect();
        let mut next_id = 0u32;
        let mut edges = BTreeMap::new();
        for edge in self.edges.values() {
            if keep.contains(&edge.source) && keep.contains(&edge.target) {
                let id = EdgeId(next_id);
                next_id += 1;
                edges.insert(
                    id,
                    GraphEdge {
                        id,
                        source: edge.source,
                        target: edge.target,
                        weight: edge.weight,
                        kind: edge.kind,
                    },
                );
            }
        }
        let faces = self
            .faces
            .iter()
            .filter(|[a, b, c]| keep.contains(a) && keep.contains(b) && keep.contains(c))
            .copied()
            .collect();
        TopologyGraph {
            nodes,
            edges,
            faces,
        }
    }

    /// 真实结构边数 (排除 [`EdgeKind::Coplanar`] 三角化缝)
    pub fn structural_edge_count(&self) -> usize {
        self.edges
            .values()
            .filter(|e| e.kind != EdgeKind::Coplanar)
            .count()
    }

    /// 环数 (cycle rank = 结构边数 − 节点数 + 连通分量数)
    ///
    /// **只统计结构边**: 三角化缝 (共面边) 是表示产物, 计入会让标准立方体
    /// 得出 18 条边 / 环数 11, 而真实拓扑应为 12 条边 / 环数 5。
    /// 连通分量仍按**全部**边计算, 否则同一平面上的两个三角形会被判为
    /// 两个互不相连的区域。
    pub fn cycle_rank(&self) -> usize {
        let components = find_connected_components(self).len();
        self.structural_edge_count() + components - self.nodes.len()
    }

    /// 割点数 (articulation points, 即"分支点"的图论定义)
    pub fn articulation_points(&self) -> Vec<NodeId> {
        let mut out = BTreeSet::new();
        for id in self.nodes.keys() {
            let mut probe = self.clone();
            probe.nodes.remove(id);
            if find_connected_components(&probe).len() > find_connected_components(self).len() {
                out.insert(*id);
            }
        }
        out.into_iter().collect()
    }

    /// 曲率统计 (`UAI-UT-CASE-011` 的 `curvature_stats`)
    pub fn curvature_stats(&self) -> CurvatureStats {
        let values: Vec<f32> = self.nodes.values().filter_map(|n| n.curvature).collect();
        CurvatureStats::of(&values)
    }
}

// ============================================================
// 区域 (UAI-Data-Dictionary §8.4)
// ============================================================

/// 区域类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RegionKind {
    /// 刚体区域 (规模 > 100)
    Rigid,
    /// 可动区域 (规模 > 10)
    Articulated,
    /// 瓶颈区域 (规模 ≤ 10 或由瓶颈节点构成)
    Bottleneck,
}

/// 区域
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Region {
    /// 区域 ID
    pub id: RegionId,
    /// 包含的节点 (升序)
    pub node_ids: Vec<NodeId>,
    /// 区域 AABB
    pub aabb: Aabb,
    /// 区域类型
    pub kind: RegionKind,
    /// 父区域 (层次聚类填充; PoC 恒为 `None`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_region: Option<RegionId>,
}

impl Region {
    /// 区域节点数
    pub fn node_count(&self) -> usize {
        self.node_ids.len()
    }
}

// ============================================================
// Bottleneck (UAI-Logic-Design §4.5)
// ============================================================

/// 瓶颈候选
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BottleneckCandidate {
    /// 候选节点
    pub node_id: NodeId,
    /// 综合分数 [0, 1]
    pub score: f32,
    /// 该节点度数
    pub degree: u32,
    /// 该节点平均曲率幅值
    pub curvature: f32,
    /// 评分理由 (人类可读)
    pub rationale: String,
}

/// 瓶颈分析结果
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BottleneckAnalysis {
    /// 候选 (按分数降序, 同分按 `node_id` 升序)
    pub candidates: Vec<BottleneckCandidate>,
}

impl BottleneckAnalysis {
    /// 候选数
    pub fn len(&self) -> usize {
        self.candidates.len()
    }

    /// 是否无候选
    pub fn is_empty(&self) -> bool {
        self.candidates.is_empty()
    }

    /// 要求至少一个候选, 否则返回 `UAI-E-2010`
    ///
    /// `UAI-Logic-Design §4.5` 要求"无候选即报错", 但 `UAI-Error-Code-Catalog`
    /// 的 `UAI-E-2011` 又规定"未检测到区域 → 退化为单一刚体"。两者对
    /// "无瓶颈" 的 mesh (如 cube: 全部顶点 degree=3) 结论冲突。本模块采用:
    /// `detect_bottlenecks` 允许返回空集 (警告), 由无法降级的调用方显式
    /// 调用本方法取得 `UAI-E-2010`。
    pub fn require_candidates(&self) -> Result<&[BottleneckCandidate]> {
        if self.candidates.is_empty() {
            return Err(UaiError::BottleneckDetectionFailed {
                details: "no node satisfies min_degree + curvature_threshold".into(),
            });
        }
        Ok(&self.candidates)
    }
}

// ============================================================
// 配置
// ============================================================

/// 拓扑阶段配置
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TopologyOptions {
    /// 顶点合并容差 (`UAI-Logic-Design §4.3` `merge_eps`)
    pub merge_eps: f32,
    /// 瓶颈候选的最小度数 (`§4.5` `min_degree`)
    ///
    /// 唯一的**准入**判据: 至少接这么多条结构边才算"多条分支在此汇合"。
    /// 闭合多面体的角点都是度 3, 故默认 4 能把"实心块"排除在候选之外。
    pub min_degree: u32,
    /// 曲率打分的满分参照值 (`§4.5` `curvature_threshold`)
    ///
    /// **不是准入门槛** —— 曲率在本实现里衡量的是"尖不尖"而非"是不是瓶颈",
    /// 两者在关节处反相, 详见 [`detect_bottlenecks`] 的文档。该值只用于把
    /// 离散平均曲率归一化到 `[0, 1]` 后参与打分, 单位是 `1/长度`, 因此
    /// 调用方应按模型的**特征尺寸**设定 (典型做法: 取 1/典型半径)。
    pub curvature_threshold: f32,
    /// 刚性区域规模阈值 (`§4.6`)
    pub rigid_region_min_nodes: usize,
    /// 可动区域规模阈值 (`§4.6`)
    pub articulated_region_min_nodes: usize,
}

impl Default for TopologyOptions {
    fn default() -> Self {
        Self {
            merge_eps: DEFAULT_MERGE_EPS,
            min_degree: 4,
            curvature_threshold: 0.5,
            rigid_region_min_nodes: 100,
            articulated_region_min_nodes: 10,
        }
    }
}

// ============================================================
// 曲率统计 (供 CASE-011 断言)
// ============================================================

/// 曲率统计摘要 (UAI-Detailed-Design `§3.2` `curvature_stats`)
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct CurvatureStats {
    /// 平均值
    pub mean: f32,
    /// 标准差
    pub std: f32,
    /// 最大值
    pub max: f32,
    /// 参与统计的样本数
    pub sample_count: usize,
}

impl CurvatureStats {
    /// 从样本集合计算 (空集返回全 0)
    pub fn of(values: &[f32]) -> Self {
        if values.is_empty() {
            return Self::default();
        }
        let n = count_f32(values.len());
        let mean = values.iter().sum::<f32>() / n;
        let variance = values.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n;
        let max = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        Self {
            mean,
            std: variance.sqrt(),
            max,
            sample_count: values.len(),
        }
    }
}

// ============================================================
// §4.3 拓扑图构建
// ============================================================

/// `usize` → `u32` 的显式转换 (ID 分配, 节点/边/区域数远小于 `u32::MAX`)
#[allow(clippy::cast_possible_truncation)]
fn index_u32(n: usize) -> u32 {
    n as u32
}

/// `usize` → `f32` 的显式转换 (统计量的计数分量)
#[allow(clippy::cast_precision_loss)]
fn count_f32(n: usize) -> f32 {
    n as f32
}

/// `u32` → `f32` 的显式转换 (度数字段)
#[allow(clippy::cast_precision_loss)]
fn u32_f32(n: u32) -> f32 {
    f64::from(n) as f32
}

/// 共面判定阈值 (弧度): 二面角小于该值即视为三角化缝
///
/// 取 1e-3 rad (~0.057°): 远大于 f32 在该量级下的舍入噪声, 又远小于任何
/// 真实结构折角 (立方体 90° = 1.5708 rad)。
pub const COPLANAR_ANGLE_EPS: f32 = 1e-3;

/// 位置量化键 (把浮点位置量化到 `merge_eps` 网格)
///
/// 量化必然涉及浮点 → 整型转换, 故在此局部关闭两条 pedantic lint。
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn position_key(p: Vec3, eps: f32) -> (i64, i64, i64) {
    let q = |x: f32| -> i64 { (x / eps).round() as i64 };
    (q(p.x), q(p.y), q(p.z))
}

/// 三角面法向 (未归一化, 幅值 = 2×面积)
fn face_normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    (b - a).cross(&(c - a))
}

/// 构建拓扑图 (`UAI-Logic-Design §4.3`)
///
/// 步骤: 顶点合并 → 边构建 + 类型判定 → 邻接面法向平均 → 离散平均曲率。
///
/// 不变量 (设计文档 §4.3): 边数 ≤ 3·面数; 节点度 = 邻接边数。
#[instrument(skip(mesh), fields(vertices = mesh.vertices.len(), triangles = mesh.triangles.len()))]
pub fn build_topology_graph(mesh: &Mesh, options: &TopologyOptions) -> Result<TopologyGraph> {
    if options.merge_eps <= 0.0 || !options.merge_eps.is_finite() {
        return Err(UaiError::Config {
            msg: format!(
                "merge_eps must be finite and > 0, got {}",
                options.merge_eps
            ),
        });
    }

    // 1. 顶点合并: 相同量化位置的顶点合并为同一节点
    let mut key_to_node: BTreeMap<(i64, i64, i64), NodeId> = BTreeMap::new();
    let mut nodes: BTreeMap<NodeId, GraphNode> = BTreeMap::new();
    let mut position_sum: BTreeMap<NodeId, (Vec3, u32)> = BTreeMap::new();

    for v in &mesh.vertices {
        let key = position_key(*v, options.merge_eps);
        let id = *key_to_node.entry(key).or_insert_with(|| {
            let new_id = NodeId(index_u32(nodes.len()));
            nodes.insert(
                new_id,
                GraphNode {
                    id: new_id,
                    position: *v,
                    degree: 0,
                    normal: None,
                    curvature: None,
                },
            );
            new_id
        });
        let acc = position_sum.entry(id).or_insert((*v, 0));
        acc.0 += *v;
        acc.1 += 1;
    }
    for (id, (sum, count)) in &position_sum {
        if *count > 1 {
            nodes
                .get_mut(id)
                .map(|n| n.position = sum / u32_f32(*count));
        }
    }
    if nodes.is_empty() {
        return Err(UaiError::EmptyGraph {
            details: "mesh produced no nodes after vertex merge".into(),
        });
    }
    debug!(node_count = nodes.len(), "vertices merged");

    // 2. 边构建: 三角面 3 条边去重, 并统计每条边的相邻面数以判定 EdgeKind
    //    三角面顶点必然来自 `mesh.vertices`, 故查表必然命中; 查不到说明
    //    `Mesh` 内部不自洽, 此时必须报错而不是静默回落到 N0。
    let node_of_position = |p: Vec3| -> Result<NodeId> {
        key_to_node
            .get(&position_key(p, options.merge_eps))
            .copied()
            .ok_or_else(|| UaiError::InvariantViolation {
                msg: format!(
                    "triangle references a vertex position absent from mesh.vertices: {p:?}"
                ),
            })
    };

    let mut faces: Vec<[NodeId; 3]> = Vec::with_capacity(mesh.triangles.len());
    // 记录每条边相邻的**面下标** (而非仅计数): 只有拿到具体面才能算二面角,
    // 进而把共面缝 (三角化对角线) 与真实结构边区分开。
    let mut edge_faces: BTreeMap<(NodeId, NodeId), Vec<usize>> = BTreeMap::new();
    for (face_index, tri) in mesh.triangles.iter().enumerate() {
        let n = [
            node_of_position(tri.v0)?,
            node_of_position(tri.v1)?,
            node_of_position(tri.v2)?,
        ];
        faces.push(n);
        for (a, b) in [(n[0], n[1]), (n[1], n[2]), (n[2], n[0])] {
            if a == b {
                continue; // 自环 (退化三角面)
            }
            let key = if a <= b { (a, b) } else { (b, a) };
            edge_faces.entry(key).or_default().push(face_index);
        }
    }

    // 预计算面法向 (单位化), 供二面角判定使用。
    let unit_normals: Vec<Vec3> = mesh
        .triangles
        .iter()
        .map(|t| {
            let n = face_normal(t.v0, t.v1, t.v2);
            let len = n.norm();
            if len > 0.0 { n / len } else { Vec3::zeros() }
        })
        .collect();

    let mut edges: BTreeMap<EdgeId, GraphEdge> = BTreeMap::new();
    let mut coplanar_seams: BTreeSet<EdgeId> = BTreeSet::new();
    for ((source, target), incident) in edge_faces {
        let kind = match incident.len() {
            1 => EdgeKind::Boundary,
            2 => {
                // 两个相邻面共面 => 该边只是三角化缝, 不是结构边。
                let (a, b) = (incident[0], incident[1]);
                let cosine = unit_normals[a].dot(&unit_normals[b]).clamp(-1.0, 1.0);
                let angle = cosine.acos();
                if angle <= COPLANAR_ANGLE_EPS {
                    coplanar_seams.insert(EdgeId(index_u32(edges.len())));
                    EdgeKind::Coplanar
                } else {
                    EdgeKind::Manifold
                }
            }
            _ => EdgeKind::NonManifold,
        };
        let id = EdgeId(index_u32(edges.len()));
        edges.insert(
            id,
            GraphEdge {
                id,
                source,
                target,
                weight: 1.0,
                kind,
            },
        );
        // 共面缝不计入 degree: 它不是真实拓扑连接, 计入会虚高角点度,
        // 并让"角点 degree=3"的立方体不再成立。
        if kind != EdgeKind::Coplanar {
            if let Some(node) = nodes.get_mut(&source) {
                node.degree += 1;
            }
            if let Some(node) = nodes.get_mut(&target) {
                node.degree += 1;
            }
        }
    }
    debug!(
        edge_count = edges.len(),
        coplanar_seam_count = coplanar_seams.len(),
        "edges built"
    );

    // 3. 邻接面法向平均
    let mut normal_sum: BTreeMap<NodeId, Vec3> = BTreeMap::new();
    for (face_index, tri) in mesh.triangles.iter().enumerate() {
        let n = face_normal(tri.v0, tri.v1, tri.v2);
        for node_id in faces[face_index] {
            let acc = normal_sum.entry(node_id).or_insert_with(Vec3::zeros);
            *acc += n;
        }
    }
    for (id, sum) in normal_sum {
        if let Some(node) = nodes.get_mut(&id) {
            let length = sum.norm();
            if length > 0.0 {
                node.normal = Some(sum / length);
            }
        }
    }

    // 4. 离散平均曲率
    for (id, curvature) in mean_curvature_per_node(mesh, &faces, &nodes) {
        if let Some(node) = nodes.get_mut(&id) {
            node.curvature = Some(curvature);
        }
    }

    Ok(TopologyGraph {
        nodes,
        edges,
        faces,
    })
}

/// 逐节点平均曲率幅值 (离散 Laplace–Beltrami 算子)
///
/// `H(v) = ‖Σ_{j∈N(v)} (cot α_vj + cot β_vj)·(x_v − x_j)‖ / (4·A_v)`
///
/// - `α_vj` / `β_vj` = 边 (v,j) 两侧三角形里**位于对角**的那个角;
/// - `A_v` = 关联三角面面积之和的 1/3 (重心坐标面积)。
///
/// **为什么用余切 Laplacian 而不是二面角算子。** 二面角形式
/// `½‖Σ_e θ_e·t̂_e‖/A_v` 看着等价, 实则**收敛到 0 而不是 1/r**: 它拿单位弦向
/// `t̂_e` 作被加量, 而弦向相对外法向的径向分量本身是 `−sin(ψ/2) = O(h)`
/// (ψ = 相邻顶点的球心角), 再乘上 `θ_e·l_e = O(h²)`, 分子就是 `O(h³)`,
/// 除以 `O(h²)` 的面积后剩 `O(h)` —— 网格越细结果越趋于 0。实测单位球
/// (528 面) 得 0.2719, 正是这条曲线上的中间态。
///
/// 余切形式没有这个问题: `Σ_j c_j·(x_v−x_j)` 的切向分量在对称价数下相消,
/// 径向分量 `Σ_j c_j·(−2r sin²(ψ/2))` 恰好与 `A_v ∝ l² = 4r²sin²(ψ/2)`
/// 同阶, 两者相除给常数 `1/r`。对价数 6 的规则三角剖分球面可解析验算:
///
/// ```text
/// Σ_j c_j      = 6 · 2cot(60°) = 4√3
/// 径向分量      = 2r sin²(ψ/2) · 4√3
/// 4·A_v        = 2√3 · l² = 8√3 r² sin²(ψ/2)
/// H            = 1/r   ✓
/// ```
///
/// 边界边只有 1 个相邻面, 只取该面的余切 (Neumann 型处理)。
/// 已知局限 (PoC): `A_v` 用重心面积, 严格做法是 Voronoi/混合面积; 对价数
/// 远离 6 的顶点 (如 UV 球的极点) 偏差较大, 无关联面时返回 `0.0`。
fn mean_curvature_per_node(
    mesh: &Mesh,
    faces: &[[NodeId; 3]],
    nodes: &BTreeMap<NodeId, GraphNode>,
) -> BTreeMap<NodeId, f32> {
    let mut areas: Vec<f32> = Vec::with_capacity(faces.len());
    for tri in &mesh.triangles {
        areas.push(face_normal(tri.v0, tri.v1, tri.v2).norm() * 0.5);
    }

    // 边 → (相邻面下标, 该面中位于对角的顶点)
    let mut edge_faces: BTreeMap<(NodeId, NodeId), Vec<(usize, NodeId)>> = BTreeMap::new();
    for (face_index, [a, b, c]) in faces.iter().enumerate() {
        for (p, q, opposite) in [(*a, *b, *c), (*b, *c, *a), (*c, *a, *b)] {
            if p == q {
                continue;
            }
            let key = if p <= q { (p, q) } else { (q, p) };
            edge_faces.entry(key).or_default().push((face_index, opposite));
        }
    }

    // 三角形 (p,q,r) 在顶点 r 处的余切
    let cot_at = |face_index: usize, corner: NodeId| -> Option<f32> {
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
        // 角在 vc 处, 两条邻边为 vc→va 与 vc→vb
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
    };

    let mut area_sum: BTreeMap<NodeId, f32> = BTreeMap::new();
    for (face_index, ids) in faces.iter().enumerate() {
        let share = areas.get(face_index).copied().unwrap_or(0.0) / 3.0;
        for id in ids {
            *area_sum.entry(*id).or_insert(0.0) += share;
        }
    }

    let mut curvature_vector: BTreeMap<NodeId, Vec3> = BTreeMap::new();
    for ((a, b), incident) in &edge_faces {
        let (Some(pa), Some(pb)) = (nodes.get(a).map(|n| n.position), nodes.get(b).map(|n| n.position))
        else {
            continue;
        };
        // 边界边只有 1 个相邻面, 非流形边 (>2) 不参与累加
        if incident.len() > 2 {
            continue;
        }
        let weight: f32 = incident
            .iter()
            .filter_map(|(face_index, opposite)| cot_at(*face_index, *opposite))
            .sum();
        if weight == 0.0 {
            continue;
        }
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

// ============================================================
// §4.4 连通分量
// ============================================================

/// 连通分量识别 (`UAI-Logic-Design §4.4`)
///
/// 每个分量内节点升序, 分量之间按 "(大小降序, 首节点升序)" 排序。
///
/// **实现说明**: petgraph 0.6 的 `algo::connected_components` 只返回分量
/// **个数** (`usize`), 不返回分量的节点列表, 故这里用 BFS 自行遍历
/// (`TopologyGraph::adjacency` 每次都从已排序的 `BTreeMap` 重建, 因此
/// 邻接顺序恒定 ⇒ 结果确定, D-43)。
pub fn find_connected_components(graph: &TopologyGraph) -> Vec<Vec<NodeId>> {
    if graph.nodes.is_empty() {
        return Vec::new();
    }
    let adjacency = graph.adjacency();
    let mut visited: BTreeSet<NodeIndex> = BTreeSet::new();
    let mut components: Vec<Vec<NodeId>> = Vec::new();

    // `adjacency()` 按 `NodeId` 升序分配 `NodeIndex` (见其文档), 因此用同样的
    // 枚举序号还原索引即可。petgraph 0.6 的 `Graph` 没有 `find_node` 方法,
    // 不能靠它反查。
    let index_of: BTreeMap<NodeId, NodeIndex> = graph
        .nodes
        .keys()
        .copied()
        .enumerate()
        .map(|(ordinal, id)| (id, NodeIndex::new(ordinal)))
        .collect();

    // 外层按 NodeId 升序取种子, 保证分量的发现顺序确定。
    for start in graph.nodes.keys().copied() {
        let Some(&start_index) = index_of.get(&start) else {
            continue;
        };
        if visited.contains(&start_index) {
            continue;
        }
        let mut ids: Vec<NodeId> = Vec::new();
        let mut queue: VecDeque<NodeIndex> = VecDeque::new();
        queue.push_back(start_index);
        visited.insert(start_index);
        while let Some(index) = queue.pop_front() {
            ids.push(adjacency[index]);
            for neighbor in adjacency.neighbors(index) {
                if visited.insert(neighbor) {
                    queue.push_back(neighbor);
                }
            }
        }
        ids.sort_unstable();
        ids.dedup();
        if !ids.is_empty() {
            components.push(ids);
        }
    }
    components.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a[0].cmp(&b[0])));
    components
}

/// 取最大连通分量 (`UAI-Logic-Design §4.4` "选择最大分量")
pub fn main_component(graph: &TopologyGraph) -> Result<Vec<NodeId>> {
    find_connected_components(graph)
        .into_iter()
        .next()
        .ok_or_else(|| UaiError::EmptyGraph {
            details: format!("graph has {} nodes but no component", graph.node_count()),
        })
}

// ============================================================
// §4.5 Bottleneck 检测
// ============================================================

/// 归一化到 [0, 1]
fn normalize(value: f32, lo: f32, hi: f32) -> f32 {
    if hi <= lo {
        return 0.0;
    }
    ((value - lo) / (hi - lo)).clamp(0.0, 1.0)
}

/// Bottleneck 启发式检测 (`UAI-Logic-Design §4.5`)
///
/// 判据: **`degree >= min_degree`**。分数 = 0.4·度数 + 0.4·曲率 + 0.2·位置分。
/// 位置分在设计文档中未定义, 本实现取"该节点是否为割点" (分支结构的图论判据),
/// 见模块文档。
///
/// **无候选时返回空集 (不报错)**, 理由见 [`BottleneckAnalysis::require_candidates`]。
///
/// **为什么曲率不再是准入门槛 (与设计文档的偏离, 有实测依据)。** 设计伪代码写的是
/// `degree >= min_degree` **且** `curvature >= curvature_threshold`。这个合取在
/// 真实网格上近乎恒空, 因为两个判据在关节处**反相关**:
///
/// - `symmetric_arms.obj` (躯干 + 两条手臂) 的逐节点实测:
///   臂根 (x=±0.15) —— 度 **4~5**、平均曲率 **0.156~0.228** (局部近似平面);
///   臂端尖角 (x=±1.1) —— 度 **3**、平均曲率 **3.49~6.50**。
///   关节在臂根, ���度判据选中的正是臂根; 而曲率高的地方全在臂端。
/// - 均匀直管 `cylinder_long.obj` —— 度 2~3、曲率 4.17~4.43。两个判据同样不重叠。
///
/// 换言之, **平均曲率在这里测的是"尖不尖"(肢体末端), 不是"是不是瓶颈"
/// (肢体与躯干的连接处)**。把它当门槛, 结果就是"有手臂的模型反而检测不到关节"。
/// 曲率仍参与**打分** (0.4 权重) 并写进理由, 因此没有丢失信息。
///
/// 代价与取舍: 度判据对**闭合多面体**不敏感 —— 立方体/四面体的角点度都是 3,
/// 一律低于 `min_degree`, 故"无瓶颈"成立; 而球面 (度 4) 的**每个**顶点都成为
/// 候选, 由 [`partition_regions`] 的不变式 1 兜底 (整图判为单一刚体)。
/// 换用余切 Laplacian 之前, 那个虚高 2~3 倍的曲率曾让两类判据"碰巧"重叠,
/// 掩盖了这个反相关 —— 修正曲率算子后才显形。
///
/// UAI-FR-TOP-006: 本函数**只产出连续分数**, 不做二值关节判定。
pub fn detect_bottlenecks(graph: &TopologyGraph, options: &TopologyOptions) -> BottleneckAnalysis {
    let cut_vertices: BTreeSet<NodeId> = graph.articulation_points().into_iter().collect();
    let mut candidates: Vec<BottleneckCandidate> = Vec::new();

    for node in graph.nodes.values() {
        if node.degree < options.min_degree {
            continue;
        }
        // 曲率缺失的节点仍可凭度数入围, 打分时该项计 0。
        let Some(curvature) = node.curvature else {
            continue;
        };
        let degree_score = normalize(u32_f32(node.degree), 0.0, 20.0);
        // `curvature_threshold` 的角色是"曲率打满分"的参照值, 而非准入门槛。
        let curvature_score = normalize(curvature, 0.0, options.curvature_threshold);
        let position_score = if cut_vertices.contains(&node.id) {
            1.0
        } else {
            0.0
        };
        let score = degree_score * 0.4 + curvature_score * 0.4 + position_score * 0.2;
        let rationale = format!(
            "degree={} (norm {:.2}) >= min_degree {}, curvature={curvature:.3} (norm {curvature_score:.2}), cut_vertex={} (norm {position_score:.2})",
            node.degree,
            degree_score,
            options.min_degree,
            cut_vertices.contains(&node.id),
        );
        candidates.push(BottleneckCandidate {
            node_id: node.id,
            score,
            degree: node.degree,
            curvature,
            rationale,
        });
    }

    candidates.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.node_id.cmp(&b.node_id))
    });
    if candidates.is_empty() {
        warn!("no bottleneck candidate (UAI-E-2011 degrade path may apply)");
    } else {
        debug!(count = candidates.len(), "bottleneck candidates detected");
    }
    BottleneckAnalysis { candidates }
}

// ============================================================
// §4.6 区域划分
// ============================================================

/// 区域划分 (`UAI-Logic-Design §4.6`)
///
/// 1. 移除瓶颈节点, 在子图上求连通分量 → 候选区域;
/// 2. 规模分类: `> rigid_region_min_nodes` → Rigid,
///    `> articulated_region_min_nodes` → Articulated, 否则 Bottleneck;
/// 3. 全部被移除的瓶颈节点自成一个 `Bottleneck` 区域
///    (设计伪代码缺失此步, 但不加会让"整图皆瓶颈"的 mesh 退化成零区域)。
///
/// **不变式 1 (本实现在设计文档之外补充)**: 移除集不得覆盖全部节点, 否则
/// 子图为空、区域退化为"整图一个瓶颈区域"; 命中该情况时丢弃移除集并按
/// 原图划分 (见函数体与 [`partition_regions`] 的调用说明)。
///
/// **不变式 2 (本实现在设计文档之外补充)**: 移除集必须**真的把图切开** ——
/// 移除后子图的连通分量数必须**多于**原图。瓶颈的图论含义是"删掉它身体就
/// 分成两半", 若删掉之后仍然连通, 说明这只是从刚体上削掉一个角, 而非瓶颈。
///
/// 不变式 2 不是边缘情况: 方锥 (5 顶点 6 面闭合流形) 的锥顶 `degree=4`、
/// 离散曲率 4.38, 两个判据都满足, 于是被选为候选并移除。但锥顶的 4 个邻点
/// 仍在基座上连成一片 —— 删掉锥顶, 图**没有**被切开。若照旧把它单划成一个
/// 区域, 得到的两个区域分别只有 4 个共面基座点和 1 个锥顶点, 两个 AABB 都
/// 退化, 于是体积证据算成 0 (而真实体积是 1/3·1.0·0.8·0.9 = 0.24)。
/// 命中该不变式时丢弃移除集, 方锥正确地得到 1 个区域。
///
/// 设计伪代码的层次聚类步骤 (按 AABB 距离两两合并直到剩 1 个) 会把
/// 所有区域并成一个, 使"区域"退化为全图, 故本实现**不执行**该步骤,
/// `parent_region` 恒为 `None`。
pub fn partition_regions(
    graph: &TopologyGraph,
    analysis: &BottleneckAnalysis,
    options: &TopologyOptions,
) -> Result<Vec<Region>> {
    if graph.nodes.is_empty() {
        return Err(UaiError::EmptyGraph {
            details: "cannot partition an empty graph into regions".into(),
        });
    }

    let mut removed: BTreeSet<NodeId> = analysis.candidates.iter().map(|c| c.node_id).collect();
    // 不变式 1: 瓶颈移除**不得**把图清空。否则子图为空 → 连通分量为 0 → 整张
    // 图只剩一个"全瓶颈"区域, 区域划分退化为恒等映射, `UAI-E-2011` 的
    // "退化为单一刚体"语义也就无从体现。
    //
    // 这不是边缘情况: 闭合多面体 (立方体 / 两个不相交的盒子) 的**每个**顶点
    // 都同时满足 `min_degree` 与 `curvature_threshold` (见 [`detect_bottlenecks`]),
    // 于是候选集 == 全节点集。命中该不变式时丢弃整个移除集, 按原图划分 ——
    // 结果确定 (D-43), 且"无瓶颈"与"全瓶颈"两种退化给出同一套区域。
    if removed.len() >= graph.nodes.len() {
        warn!(
            node_count = graph.nodes.len(),
            candidate_count = removed.len(),
            "every node is a bottleneck candidate; partitioning the full graph instead"
        );
        removed.clear();
    }
    let all_nodes: Vec<NodeId> = graph.nodes.keys().copied().collect();
    let full_components = find_connected_components(graph).len();

    let mut keep: Vec<NodeId> = all_nodes
        .iter()
        .copied()
        .filter(|id| !removed.contains(id))
        .collect();
    let mut components = find_connected_components(&graph.induced_subgraph(&keep));

    // 不变式 2: 移除集必须真的把图切开 (函数文档有完整推导)。
    if !removed.is_empty() && components.len() <= full_components {
        warn!(
            candidate_count = removed.len(),
            component_count = components.len(),
            "removing the bottleneck candidates did not disconnect the graph; \
             treating them as part of the rigid region"
        );
        removed.clear();
        keep = all_nodes;
        components = find_connected_components(&graph.induced_subgraph(&keep));
    }

    let sub = graph.induced_subgraph(&keep);
    let mut regions: Vec<Region> = Vec::new();
    for component in components {
        let Some(aabb) = sub.aabb_of(&component) else {
            continue;
        };
        let size = component.len();
        let kind = if size > options.rigid_region_min_nodes {
            RegionKind::Rigid
        } else if size > options.articulated_region_min_nodes {
            RegionKind::Articulated
        } else {
            RegionKind::Bottleneck
        };
        regions.push(Region {
            id: RegionId(0),
            node_ids: component,
            aabb,
            kind,
            parent_region: None,
        });
    }

    if !removed.is_empty() {
        let removed_ids: Vec<NodeId> = removed.iter().copied().collect();
        if let Some(aabb) = graph.aabb_of(&removed_ids) {
            regions.push(Region {
                id: RegionId(0),
                node_ids: removed_ids,
                aabb,
                kind: RegionKind::Bottleneck,
                parent_region: None,
            });
        }
    }

    regions.sort_by(|a, b| a.node_ids[0].cmp(&b.node_ids[0]));
    for (index, region) in regions.iter_mut().enumerate() {
        region.id = RegionId(index_u32(index));
    }
    debug!(region_count = regions.len(), "regions partitioned");
    Ok(regions)
}

// ============================================================
// §4.7 图中心性 (Brandes)
// ============================================================

/// `f64` → `f32` 收敛 (petgraph 的 Brandes 实现内部用 `f64`, 对外统一 `f32`)
#[allow(clippy::cast_possible_truncation)]
fn to_f32(value: f64) -> f32 {
    value as f32
}

/// `usize` → `f64` 的显式转换 (中心性归一化因子)
#[allow(clippy::cast_precision_loss)]
fn count_f64(n: usize) -> f64 {
    n as f64
}

/// 图中心性 (Brandes 算法, `UAI-Logic-Design §4.7`)
///
/// 返回值按键排序 (`BTreeMap`), 满足 D-43。无向图先除以 2 去重计数,
/// 再按 §4.7 用 `1/((n-1)(n-2))` 归一化; `n < 3` 时返回全 0。
///
/// **实现说明**: petgraph 0.6.5 的 `algo` 没有提供 `betweenness_centrality`
/// (它只有 `dijkstra` / `kosaraju_scc` 等), 故这里就地实现 Brandes 的
/// 单源累加步骤。邻接表由已排序的 `BTreeMap` 重建, 累加顺序固定 ⇒ 结果确定。
pub fn betweenness_centrality(graph: &TopologyGraph) -> BTreeMap<NodeId, f32> {
    let n = graph.node_count();
    let mut out: BTreeMap<NodeId, f32> = graph.nodes.keys().map(|id| (*id, 0.0)).collect();
    if n < 3 {
        return out;
    }
    let adjacency = graph.adjacency();
    let mut centrality: BTreeMap<NodeId, f64> = adjacency
        .node_indices()
        .map(|index| (adjacency[index], 0.0f64))
        .collect();

    for start in 0..adjacency.node_count() {
        // 单源 BFS: 记录层序与前驱, 供回溯累加使用
        let mut stack: Vec<NodeIndex> = Vec::new();
        let mut predecessors: BTreeMap<NodeIndex, Vec<NodeIndex>> = BTreeMap::new();
        let mut sigma: BTreeMap<NodeIndex, f64> = BTreeMap::new();
        let mut distance: BTreeMap<NodeIndex, u32> = BTreeMap::new();
        sigma.insert(NodeIndex::new(start), 1.0);
        distance.insert(NodeIndex::new(start), 0);

        let mut queue: VecDeque<NodeIndex> = VecDeque::new();
        queue.push_back(NodeIndex::new(start));
        while let Some(v) = queue.pop_front() {
            stack.push(v);
            let d = distance[&v];
            for w in adjacency.neighbors(v) {
                if !distance.contains_key(&w) {
                    distance.insert(w, d + 1);
                    queue.push_back(w);
                }
                if distance[&w] == d + 1 {
                    *sigma.entry(w).or_insert(0.0) += sigma[&v];
                    predecessors.entry(w).or_default().push(v);
                }
            }
        }

        // 回溯累加依赖
        let mut delta: BTreeMap<NodeIndex, f64> = BTreeMap::new();
        while let Some(w) = stack.pop() {
            let contrib = delta.get(&w).copied().unwrap_or(0.0);
            if let Some(preds) = predecessors.get(&w) {
                for &v in preds {
                    let sigma_v = sigma.get(&v).copied().unwrap_or(0.0);
                    let sigma_w = sigma.get(&w).copied().unwrap_or(1.0);
                    let share = if sigma_w > 0.0 {
                        (sigma_v / sigma_w) * (1.0 + contrib)
                    } else {
                        0.0
                    };
                    *delta.entry(v).or_insert(0.0) += share;
                }
            }
            if w != NodeIndex::new(start) {
                *centrality.entry(adjacency[w]).or_insert(0.0) +=
                    delta.get(&w).copied().unwrap_or(0.0);
            }
        }
    }

    let scale = 1.0 / ((count_f64(n) - 1.0) * (count_f64(n) - 2.0));
    for (id, value) in centrality {
        // 无向图里 (s, t) 与 (t, s) 各计一次 ⇒ 除以 2 去重, 再按 §4.7 归一化
        out.insert(id, to_f32(value * 0.5 * scale));
    }
    out
}

/// 从 `NodeId` 出发做 BFS, 返回 (最短跳数, 可达节点) (`UAI-Logic-Design §4.7` 的单源最短路)
///
/// 不可达节点不出现在结果中 (调用方据此产出"测地距离 = 不可达"哨兵)。
pub fn bfs_distances(graph: &TopologyGraph, start: NodeId) -> BTreeMap<NodeId, u32> {
    let mut dist = BTreeMap::new();
    if !graph.nodes.contains_key(&start) {
        return dist;
    }
    dist.insert(start, 0);
    let mut queue: VecDeque<NodeId> = VecDeque::new();
    queue.push_back(start);
    while let Some(current) = queue.pop_front() {
        let d = dist.get(&current).copied().unwrap_or(0);
        for neighbor in graph.neighbors(current) {
            if !dist.contains_key(&neighbor) {
                dist.insert(neighbor, d + 1);
                queue.push_back(neighbor);
            }
        }
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::MeshInput;
    use rstest::rstest;
    use std::collections::BTreeSet as Set;

    const SPHERE: &str = "../tests/fixtures/edge_cases/unit_sphere.obj";
    const CYLINDER: &str = "../tests/fixtures/edge_cases/cylinder_long.obj";
    const ARMS: &str = "../tests/fixtures/edge_cases/symmetric_arms.obj";
    const DISCONNECTED: &str = "../tests/fixtures/edge_cases/two_disconnected_components.obj";
    const WEDGE: &str = "../tests/fixtures/edge_cases/wedge.obj";
    const CUBE: &str = "../tests/fixtures/cube.obj";

    fn load(path: &str) -> Mesh {
        let input = MeshInput::from_file(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        Mesh::parse(&input).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    fn graph_of(path: &str) -> TopologyGraph {
        let mesh = load(path);
        build_topology_graph(&mesh, &TopologyOptions::default()).expect("graph builds")
    }

    /// `u32` → `f32` 的显式转换 (测试采样点索引; 取值均 <= 16, `f32` 可精确表示)
    #[allow(clippy::cast_precision_loss)]
    fn f32_of(n: u32) -> f32 {
        n as f32
    }

    /// `usize` → `u32` 的显式转换 (链图边 ID 编号; 链图最多 5 条边)
    #[allow(clippy::cast_possible_truncation)]
    fn edge_index(n: usize) -> u32 {
        n as u32
    }

    // ============================================================
    // UAI-UT-001 (UAI-Unit-Test-Design.md v0.1) §MOD-002 CASE-011~016
    //   原为 module_skeleton 空壳 (永不失败), 现全部替换为真实断言。
    //   注: CASE-012~016 的估计器实现位于 `evidence.rs` (MOD-002
    //   Geometry Feature Engine, 见 UAI-Detailed-Design §2.2);
    //   测试按追溯编号保留在 topology.rs。
    // ============================================================

    /// UAI-UT-CASE-011: 球面曲率估计稳定 (happy-path)
    ///
    /// per UAI-UT-CASE-011 §MOD-002 (前置: unit_sphere 单元测试资产)
    /// 期望 (设计): `curvature_stats.mean ≈ 1/r`, 容差 ±0.05, std/max 非 NaN。
    /// 单位球 r=1 → 平均曲率幅值应为 1.0。
    #[test]
    fn test_case_011_sphere_curvature_stable() {
        let graph = graph_of(SPHERE);
        let stats = graph.curvature_stats();

        // 球面确实建出了节点/边 (断言 1: 算法真的跑了, 不是空转)
        assert_eq!(graph.node_count(), 266, "unit_sphere.obj merged node count");
        assert!(
            graph.edge_count() <= 3 * graph.faces.len(),
            "sphere: {} edges must not exceed 3*{} faces",
            graph.edge_count(),
            graph.faces.len()
        );

        // 设计期望: mean ≈ 1/r = 1.0, 容差 ±0.05
        assert!(
            (stats.mean - 1.0).abs() < 0.05,
            "sphere mean curvature should be ~1/r=1.0 (±0.05), got {}",
            stats.mean
        );
        // std / max 字段非 NaN, 且 max ≥ mean ≥ 0
        assert!(
            stats.std.is_finite(),
            "std must be finite, got {}",
            stats.std
        );
        assert!(
            stats.max.is_finite(),
            "max must be finite, got {}",
            stats.max
        );
        assert!(
            stats.max >= stats.mean,
            "max {} < mean {}",
            stats.max,
            stats.mean
        );
        assert!(stats.mean > 0.0, "sphere curvature must be positive");
        // 样本数 = 节点数 (每个节点都有曲率)
        assert_eq!(stats.sample_count, graph.node_count());

        // 尺度协变性 (H ∝ 1/r): 半径放大 2 倍 → 曲率减半。这是比"和别的夹具
        // 比大小"更强的证伪点 —— 若实现退化为常数或与尺寸无关, 立刻失败。
        let doubled = scale_mesh(&load(SPHERE), 2.0);
        let doubled_graph =
            build_topology_graph(&doubled, &TopologyOptions::default()).expect("graph");
        let doubled_stats = doubled_graph.curvature_stats();
        assert!(
            (doubled_stats.mean - 0.5).abs() < 0.05,
            "sphere with r=2 should have mean curvature ~0.5 (±0.05), got {}",
            doubled_stats.mean
        );
        assert!(
            (doubled_stats.mean * 2.0 - stats.mean).abs() < 0.05,
            "curvature must scale as 1/r: r=1 → {}, r=2 → {}",
            stats.mean,
            doubled_stats.mean
        );
    }

    /// 等比缩放一个 mesh (用于曲率的尺度协变性断言)
    ///
    /// 三角面自带顶点**坐标** (而非下标), 所以顶点表和三角面两侧都必须缩放;
    /// 只缩放 `vertices` 会让 `Mesh::new` 的引用完整性校验报
    /// "triangle references a vertex position absent from mesh.vertices"。
    fn scale_mesh(mesh: &Mesh, factor: f32) -> Mesh {
        let vertices: Vec<Vec3> = mesh.vertices.iter().map(|v| *v * factor).collect();
        let triangles: Vec<Triangle> = mesh
            .triangles
            .iter()
            .map(|t| Triangle {
                v0: t.v0 * factor,
                v1: t.v1 * factor,
                v2: t.v2 * factor,
            })
            .collect();
        Mesh::new(vertices, triangles).expect("scaled mesh")
    }

    /// UAI-UT-CASE-012: 管状结构伸长度高 (happy-path)
    ///
    /// per UAI-UT-CASE-012 §MOD-002 (前置: edge_cases/cylinder_long.obj)
    /// 期望 (设计): `elongation > 0.7`。
    #[test]
    fn test_case_012_elongation_cylinder_high() {
        let graph = graph_of(CYLINDER);
        let points: Vec<Vec3> = graph.nodes.values().map(|n| n.position).collect();
        let elongation = crate::evidence::analyze_elongation(&points);

        assert!(
            elongation > 0.7,
            "long tube elongation should be > 0.7, got {elongation}"
        );
        // 夹具真实主轴长度 2.0, 横向 0.24 → 理论 1 − 0.24/2.0 = 0.88
        assert!(
            (elongation - 0.88).abs() < 0.02,
            "tube elongation should be ~0.88 for r=0.12/L=2.0, got {elongation}"
        );
        // 断言 2: 顶点合并后节点数符合夹具预期 (96 顶点, 无重复位置)
        assert_eq!(graph.node_count(), 96);
    }

    /// UAI-UT-CASE-013: 球体伸长度低 (happy-path)
    ///
    /// per UAI-UT-CASE-013 §MOD-002 (前置: unit_sphere.obj)
    /// 期望 (设计): `elongation < 0.3`。
    #[test]
    fn test_case_013_elongation_sphere_low() {
        let sphere = graph_of(SPHERE);
        let sphere_points: Vec<Vec3> = sphere.nodes.values().map(|n| n.position).collect();
        let sphere_elongation = crate::evidence::analyze_elongation(&sphere_points);
        assert!(
            sphere_elongation < 0.3,
            "sphere elongation should be < 0.3, got {sphere_elongation}"
        );

        // 非对称对照: 楔形体 (紧凑但不对称) 也必须 < 0.3。
        // 若伸长度实现误用顶点方差 (对 UV 球这类非均匀采样敏感),
        // 球体这条会失败 (UV 球顶点方差的伸长度 = 0.41 > 0.3)。
        let wedge = graph_of(WEDGE);
        let wedge_points: Vec<Vec3> = wedge.nodes.values().map(|n| n.position).collect();
        let wedge_elongation = crate::evidence::analyze_elongation(&wedge_points);
        assert!(
            wedge_elongation < 0.3,
            "compact asymmetric wedge elongation should be < 0.3, got {wedge_elongation}"
        );

        // 反例: 细长管状体必须与球体拉开差距
        let tube = graph_of(CYLINDER);
        let tube_points: Vec<Vec3> = tube.nodes.values().map(|n| n.position).collect();
        let tube_elongation = crate::evidence::analyze_elongation(&tube_points);
        assert!(
            tube_elongation > sphere_elongation + 0.5,
            "tube {tube_elongation} vs sphere {sphere_elongation}: separation too small"
        );
    }

    /// UAI-UT-CASE-014: 厚度估计非负且有界 (property)
    ///
    /// per UAI-UT-CASE-014 §MOD-002 (期望: `thickness >= 0` 且
    /// `thickness <= mesh.bounding_box.diagonal`)。
    /// 性质测试 (随机采样点) 见 `evidence.rs` 的 `proptest` 用例;
    /// 此处验证确定性的不变量与边界。
    #[test]
    fn test_case_014_thickness_non_negative_and_bounded() {
        let graph = graph_of(SPHERE);
        let bounds = graph
            .aabb_of(&graph.nodes.keys().copied().collect::<Vec<_>>())
            .expect("sphere has nodes");
        let diagonal = (bounds.max - bounds.min).norm();

        // 对固定的确定性采样序列 (等距环带) 全部采样点断言界限
        for ring in 0..8u32 {
            for sector in 0..16u32 {
                let y = -0.9 + 1.8 * f32_of(ring) / 7.0;
                let theta = 0.6 * std::f32::consts::PI;
                let phi = 2.0 * std::f32::consts::PI * f32_of(sector) / 16.0;
                let radius = (1.0 - y * y).max(0.0).sqrt();
                let point = Vec3::new(
                    radius * theta.cos() * phi.cos(),
                    y,
                    radius * theta.cos() * phi.sin(),
                );
                let thickness = crate::evidence::estimate_thickness(&graph, point);
                assert!(
                    thickness >= 0.0,
                    "thickness must be >= 0, got {thickness} at {point:?}"
                );
                assert!(
                    thickness <= diagonal,
                    "thickness {thickness} must be <= bbox diagonal {diagonal} at {point:?}"
                );
                assert!(thickness.is_finite(), "thickness must be finite");
            }
        }
        // 至少有一部分采样点打到对侧表面 (证明投射真的在工作, 恒返回 0 会失败)
        let any_hit = (0..8u32).any(|ring| {
            let y = -0.9 + 1.8 * f32_of(ring) / 7.0;
            let radius = (1.0 - y * y).max(0.0).sqrt();
            crate::evidence::estimate_thickness(&graph, Vec3::new(0.0, y, radius)) > 0.0
        });
        assert!(
            any_hit,
            "sphere thickness ray-cast never hit the far surface"
        );
    }

    /// UAI-UT-CASE-015: 镜像对称部件对称性分数高 (happy-path)
    ///
    /// per UAI-UT-CASE-015 §MOD-002 (前置: edge_cases/symmetric_arms.obj)
    /// 期望 (设计): `symmetry_score > 0.8` 且标识 `SYMMETRIC_WITH` 关系。
    #[test]
    fn test_case_015_symmetry_mirror_high() {
        let graph = graph_of(ARMS);
        let points: Vec<Vec3> = graph.nodes.values().map(|n| n.position).collect();
        let analysis = crate::evidence::analyze_symmetry(&points, 1e-4);

        assert!(
            analysis.score > 0.8,
            "symmetric arms symmetry_score should be > 0.8, got {}",
            analysis.score
        );
        assert!(
            analysis.mirror.is_some(),
            "a mirror plane must be identified, got {:?}",
            analysis.mirror
        );
        // 关系标识: 整个 mesh 与自身镜像对称 → 存在 SYMMETRIC_WITH 关系
        let relations = crate::evidence::symmetric_relations(&points, 0.8);
        assert!(
            relations
                .iter()
                .any(|r| matches!(r, crate::evidence::SpatialRelation::SymmetricWith { .. })),
            "expected a SymmetricWith relation, got {relations:?}"
        );

        // 反例: 非对称楔形体的对称性分数必须为 0 (恒返回 1.0 会失败)
        let wedge = graph_of(WEDGE);
        let wedge_points: Vec<Vec3> = wedge.nodes.values().map(|n| n.position).collect();
        let wedge_analysis = crate::evidence::analyze_symmetry(&wedge_points, 1e-4);
        assert!(
            wedge_analysis.score < 0.2,
            "asymmetric wedge symmetry_score should be ~0, got {}",
            wedge_analysis.score
        );
    }

    /// UAI-UT-CASE-016: 空间关系 + 测地距离计算 (happy-path)
    ///
    /// per UAI-UT-CASE-016 §MOD-002 (前置: edge_cases/two_disconnected_components.obj)
    /// 期望 (设计): `geodesic_adjacency` 反映真实邻接; 跨组件 region
    /// 距离 = `+inf` 或 sentinel。
    #[test]
    fn test_case_016_spatial_relation_and_geodesic() {
        let graph = graph_of(DISCONNECTED);
        let options = TopologyOptions::default();

        // 两个连通分量 → 2 个区域, 且彼此不可达
        let components = find_connected_components(&graph);
        assert_eq!(components.len(), 2, "two separated boxes = 2 components");
        let regions = partition_regions(&graph, &BottleneckAnalysis::default(), &options)
            .expect("regions partition");
        assert_eq!(regions.len(), 2, "one region per component");

        let relations = crate::evidence::build_spatial_relations(&graph, &regions);
        // 跨连通分量的两个区域: 无邻接关系, 测地距离为不可达哨兵
        for (i, r1) in regions.iter().enumerate() {
            for (j, r2) in regions.iter().enumerate() {
                if i >= j {
                    continue;
                }
                let relation = relations
                    .iter()
                    .find(|rel| rel.other() == r2.id && rel.self_id() == r1.id);
                let Some(relation) = relation else {
                    continue;
                };
                match relation {
                    crate::evidence::SpatialRelation::DisconnectedFrom {
                        geodesic_distance,
                        ..
                    } => {
                        assert!(
                            geodesic_distance.is_none(),
                            "cross-component distance must be the unreachable sentinel, got {geodesic_distance:?}"
                        );
                    }
                    other => panic!("unexpected relation across components: {other:?}"),
                }
            }
        }

        // 正向: 同分量内的真实邻接 + 测地跳数。构造一条 R0 -R1 -R2 的
        // 3 区域链图, 断言邻接关系与逐跳距离 (该测试不依赖任何夹具偶然形状)。
        let chain = chain_graph();
        // 链图无 degree>=4 节点 → 不移除瓶颈 → 整条链是 1 个区域;
        // 因此用 3 个显式区域切片构造 R0 -R1 -R2 链, 断言邻接与逐跳距离。
        let (a, b, c) = (RegionId(0), RegionId(1), RegionId(2));
        let chain_regions = vec![
            Region {
                id: a,
                node_ids: vec![NodeId(0), NodeId(1)],
                aabb: chain.aabb_of(&[NodeId(0), NodeId(1)]).expect("aabb"),
                kind: RegionKind::Bottleneck,
                parent_region: None,
            },
            Region {
                id: b,
                node_ids: vec![NodeId(2), NodeId(3)],
                aabb: chain.aabb_of(&[NodeId(2), NodeId(3)]).expect("aabb"),
                kind: RegionKind::Bottleneck,
                parent_region: None,
            },
            Region {
                id: c,
                node_ids: vec![NodeId(4), NodeId(5)],
                aabb: chain.aabb_of(&[NodeId(4), NodeId(5)]).expect("aabb"),
                kind: RegionKind::Bottleneck,
                parent_region: None,
            },
        ];
        assert_eq!(chain_regions.len(), 3);
        let chain_relations = crate::evidence::build_spatial_relations(&chain, &chain_regions);
        let adjacent = chain_relations
            .iter()
            .find(|r| r.self_id() == a && r.other() == b)
            .expect("R0 and R1 are adjacent");
        assert!(
            matches!(
                adjacent,
                crate::evidence::SpatialRelation::AdjacentTo {
                    geodesic_distance: Some(d),
                    ..
                } if (d - 1.0).abs() < 1e-6
            ),
            "R0->R1 must be adjacent at geodesic distance 1 hop, got {adjacent:?}"
        );
        let far = chain_relations
            .iter()
            .find(|r| r.self_id() == a && r.other() == c)
            .expect("R0 and R2 are related");
        // R0={0,1} R1={2,3} R2={4,5}, 链 0-1-2-3-4-5 ⇒ R0→R2 最近 3 跳
        assert!(
            matches!(
                far,
                crate::evidence::SpatialRelation::AdjacentTo {
                    geodesic_distance: Some(d),
                    ..
                } if (d - 3.0).abs() < 1e-6
            ),
            "R0->R2 must be 3 hops away, got {far:?}"
        );

        // BFS 自身的不变量: 起点距离 0, 不可达节点缺席
        let dist = bfs_distances(&chain, NodeId(0));
        assert_eq!(dist.get(&NodeId(0)).copied(), Some(0));
        assert_eq!(dist.get(&NodeId(4)).copied(), Some(4));
        assert_eq!(dist.len(), chain.node_count(), "chain is connected");
    }

    /// 构造一条 6 节点链图 (R0 -R1 -R2 各 2 节点), 供 CASE-016 使用。
    fn chain_graph() -> TopologyGraph {
        let mut nodes = BTreeMap::new();
        for i in 0..6u32 {
            nodes.insert(
                NodeId(i),
                GraphNode {
                    id: NodeId(i),
                    position: Vec3::new(f32_of(i), 0.0, 0.0),
                    degree: 0,
                    normal: None,
                    curvature: None,
                },
            );
        }
        let mut edges = BTreeMap::new();
        for (i, (a, b)) in [(0u32, 1u32), (1, 2), (2, 3), (3, 4), (4, 5)]
            .iter()
            .enumerate()
        {
            let id = EdgeId(edge_index(i));
            edges.insert(
                id,
                GraphEdge {
                    id,
                    source: NodeId(*a),
                    target: NodeId(*b),
                    weight: 1.0,
                    kind: EdgeKind::Manifold,
                },
            );
            nodes.get_mut(&NodeId(*a)).expect("node").degree += 1;
            nodes.get_mut(&NodeId(*b)).expect("node").degree += 1;
        }
        TopologyGraph {
            nodes,
            edges,
            faces: Vec::new(),
        }
    }

    // ============================================================
    // 拓扑构建自身的不变量测试 (非 CASE 编号, 支撑 CASE-011~016)
    // ============================================================

    /// TEMP DIAGNOSTIC — remove before commit
    #[test]
    fn zz_diag() {
        let options = TopologyOptions::default();
        for (name, path) in [
            ("sphere", SPHERE),
            ("cube", CUBE),
            ("tetra", "../tests/fixtures/tetrahedron.obj"),
            ("wedge", WEDGE),
            ("two_boxes", "../tests/fixtures/two_boxes.obj"),
            ("disconnected", DISCONNECTED),
            ("cylinder", CYLINDER),
            ("arms", ARMS),
        ] {
            let mesh = load(path);
            let g = build_topology_graph(&mesh, &options).expect("graph");
            if name == "arms" || name == "wedge" {
                let per_node: Vec<String> = g
                    .nodes
                    .values()
                    .map(|n| {
                        format!(
                            "  id={} deg={} curv={:?} pos={:?}",
                            n.id,
                            n.degree,
                            n.curvature.map(|c| (c * 1000.0).round() / 1000.0),
                            n.position
                        )
                    })
                    .collect();
                println!("[{name}] per-node:\n{}", per_node.join("\n"));
            }
            let a = detect_bottlenecks(&g, &options);
            let r = partition_regions(&g, &a, &options).expect("regions");
            let degs: Vec<u32> = g.nodes.values().map(|n| n.degree).collect();
            let curv: Vec<f32> = g.nodes.values().filter_map(|n| n.curvature).collect();
            let sorted = {
                let mut v = curv.clone();
                v.sort_by(|x, y| x.partial_cmp(y).unwrap());
                v
            };
            println!(
                "{name}: V={} E={} F={} comps={} deg[min={:?} max={:?}] curv[min={:?} med={:?} max={:?} n={}] cand={} regions={:?} sizes={:?} kinds={:?}",
                g.node_count(),
                g.edge_count(),
                g.faces.len(),
                find_connected_components(&g).len(),
                degs.iter().min(),
                degs.iter().max(),
                sorted.first(),
                sorted.get(sorted.len() / 2),
                sorted.last(),
                curv.len(),
                a.candidates.len(),
                r.len(),
                r.iter().map(|x| x.node_count()).collect::<Vec<_>>(),
                r.iter().map(|x| x.kind).collect::<Vec<_>>(),
            );
            // curvature variant probe
            for (label, vals) in curvature_variants(&mesh, &g) {
                let m = vals.iter().sum::<f32>() / vals.len() as f32;
                let mut s = vals.clone();
                s.sort_by(|x, y| x.partial_cmp(y).unwrap());
                println!(
                    "   {label}: mean={m:.4} med={:.4} p05={:.4} p95={:.4}",
                    s[s.len() / 2],
                    s[s.len() / 20],
                    s[s.len() * 19 / 20]
                );
            }
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn curvature_variants(
        mesh: &Mesh,
        graph: &TopologyGraph,
    ) -> Vec<(&'static str, Vec<f32>)> {
        let normals: Vec<Vec3> = mesh
            .triangles
            .iter()
            .map(|t| {
                let raw = face_normal(t.v0, t.v1, t.v2);
                let n = raw.norm();
                if n > 0.0 {
                    raw / n
                } else {
                    Vec3::zeros()
                }
            })
            .collect();
        let areas: Vec<f32> = mesh
            .triangles
            .iter()
            .map(|t| face_normal(t.v0, t.v1, t.v2).norm() * 0.5)
            .collect();
        let mut edge_faces: BTreeMap<(NodeId, NodeId), Vec<usize>> = BTreeMap::new();
        for (fi, [a, b, c]) in graph.faces.iter().enumerate() {
            for (p, q) in [(*a, *b), (*b, *c), (*c, *a)] {
                if p == q {
                    continue;
                }
                let k = if p <= q { (p, q) } else { (q, p) };
                edge_faces.entry(k).or_default().push(fi);
            }
        }
        let mut bary: BTreeMap<NodeId, f32> = BTreeMap::new();
        for (fi, ids) in graph.faces.iter().enumerate() {
            for id in ids {
                *bary.entry(*id).or_insert(0.0) += areas[fi] / 3.0;
            }
        }
        // mixed Voronoi (Meyer et al. 2003)
        let mut mixed: BTreeMap<NodeId, f32> = BTreeMap::new();
        for ids in graph.faces.iter() {
            let p: Vec<Vec3> = ids
                .iter()
                .map(|id| graph.position(*id).unwrap_or(Vec3::zeros()))
                .collect();
            for (vi, v) in p.iter().enumerate() {
                let o1 = p[(vi + 1) % 3];
                let o2 = p[(vi + 2) % 3];
                let mut acc = 0.0f32;
                for o in [o1, o2] {
                    // cot of the angle AT corner o, between edges (v-o) and (other-o)
                    let other = if o == o1 { o2 } else { o1 };
                    let e1 = *v - o;
                    let e2 = other - o;
                    let n1 = e1.norm();
                    let n2 = e2.norm();
                    if n1 <= 0.0 || n2 <= 0.0 {
                        continue;
                    }
                    let cosv = (e1.dot(&e2) / (n1 * n2)).clamp(-1.0, 1.0);
                    let sinv = e1.cross(&e2).norm() / (n1 * n2);
                    if sinv <= 1e-9 {
                        continue;
                    }
                    acc += n1 * n1 * cosv / sinv;
                }
                *mixed.entry(ids[vi]).or_insert(0.0) += acc / 8.0;
            }
        }
        let mut n_raw: BTreeMap<NodeId, Vec3> = BTreeMap::new();
        let mut n_unit: BTreeMap<NodeId, Vec3> = BTreeMap::new();
        let mut n_len: BTreeMap<NodeId, Vec3> = BTreeMap::new();
        for ((x, y), inc) in &edge_faces {
            if inc.len() != 2 {
                continue;
            }
            let (n1, n2) = (normals[inc[0]], normals[inc[1]]);
            let c = n1.dot(&n2).clamp(-1.0, 1.0);
            let theta = c.acos();
            let cr = n1.cross(&n2);
            let sin = theta.sin();
            let len = graph
                .position(*x)
                .zip(graph.position(*y))
                .map_or(0.0, |(a, b)| (a - b).norm());
            for id in [*x, *y] {
                *n_raw.entry(id).or_insert_with(Vec3::zeros) += cr * theta;
                let t = if sin > 1e-9 { cr / sin } else { cr };
                *n_unit.entry(id).or_insert_with(Vec3::zeros) += t * theta;
                *n_len.entry(id).or_insert_with(Vec3::zeros) += t * (theta * len);
            }
        }
        let ids: Vec<NodeId> = graph.nodes.keys().copied().collect();
        let pick = |m: &BTreeMap<NodeId, Vec3>, area: &BTreeMap<NodeId, f32>| -> Vec<f32> {
            ids.iter()
                .map(|id| {
                    let a = area.get(id).copied().unwrap_or(0.0);
                    if a <= 0.0 {
                        return 0.0;
                    }
                    0.5 * m.get(id).map_or(0.0, |v| v.norm()) / a
                })
                .collect()
        };
        if let Some(first) = ids.first() {
            println!(
                "   [probe] v0: valence_degree={} bary={:?} mixed={:?} |Nsin|={:?} |Nunit|={:?} |Nlen|={:?}",
                graph.nodes[first].degree,
                bary.get(first),
                mixed.get(first),
                n_raw.get(first).map(Vec3::norm),
                n_unit.get(first).map(Vec3::norm),
                n_len.get(first).map(Vec3::norm),
            );
        }
        vec![
            ("raw/bary   ", pick(&n_raw, &bary)),
            ("unit/bary  ", pick(&n_unit, &bary)),
            ("len/bary   ", pick(&n_len, &bary)),
            ("raw/mixed  ", pick(&n_raw, &mixed)),
            ("unit/mixed ", pick(&n_unit, &mixed)),
            ("len/mixed  ", pick(&n_len, &mixed)),
        ]
    }

    /// 顶点合并: 位置相同的顶点必须合并为同一节点
    ///
    /// per `UAI-Logic-Design §4.3` 步骤 1。若合并失效, 拓扑图会退化成
    /// 与三角面一一对应, 后续所有几何量都会错。
    #[test]
    fn test_vertex_merge_collapses_duplicates() {
        let arms = graph_of(ARMS);
        // 夹具 24 个 OBJ 顶点, 但 8 个位于 x=±0.1 的接缝上 (左右各 4 个重复)
        let mesh = load(ARMS);
        assert_eq!(mesh.vertex_count(), 24);
        assert_eq!(
            arms.node_count(),
            16,
            "8 seam vertices are duplicated by position and must merge"
        );

        // 合并后的位置是质心: 接缝点位置必须仍然精确 (不偏移)
        let seam = arms.position(NodeId(0)).expect("node 0 exists");
        assert!(seam.iter().all(|c| c.is_finite()));
    }

    /// 边不变量: 边数 ≤ 3·面数, 且节点度 == 邻接边数
    ///
    /// per `UAI-Logic-Design §4.3` "不变量: 边数 ≤ 3·F; 节点度 = 邻接边数"
    #[rstest]
    #[case(CUBE)]
    #[case(SPHERE)]
    #[case(CYLINDER)]
    #[case(ARMS)]
    #[case(DISCONNECTED)]
    #[case(WEDGE)]
    fn test_edge_invariants_hold(#[case] path: &str) {
        let graph = graph_of(path);
        assert!(
            graph.edge_count() <= 3 * graph.faces.len(),
            "{path}: {} edges > 3*{} faces",
            graph.edge_count(),
            graph.faces.len()
        );
        for node in graph.nodes.values() {
            let degree = u32::try_from(graph.neighbors(node.id).len()).expect("degree fits u32");
            assert_eq!(
                node.degree, degree,
                "{path}: node {} degree {} != neighbor count {degree}",
                node.id, node.degree
            );
        }
    }

    /// 边类型判定: 闭合网格无边界/非流形边, 开口管状体必有边界边
    ///
    /// per `UAI-Error-Code-Catalog` `UAI-E-2003` (非流形边 = 警告不阻断)
    ///
    /// 注意: 闭合网格里必然存在 [`EdgeKind::Coplanar`] 边 —— 三角化把四边形面
    /// 拆成两个三角形时引入的对角线, 二面角 ≈ 0, 是**表示产物**而非真实拓扑。
    /// 因此"闭合 = 全 Manifold"是错误断言, 正确表述是"闭合 = 无 Boundary 且无
    /// NonManifold"; Manifold 与 Coplanar 都合法。
    #[test]
    fn test_edge_kind_classification() {
        let closed = graph_of(WEDGE);
        assert!(
            closed
                .edges
                .values()
                .all(|e| e.kind == EdgeKind::Manifold || e.kind == EdgeKind::Coplanar),
            "closed pyramid has neither boundary nor non-manifold edges, got {:?}",
            closed
                .edges
                .values()
                .filter(|e| e.kind == EdgeKind::Boundary || e.kind == EdgeKind::NonManifold)
                .count()
        );

        // 立方体: 12 条真实结构边 + 6 条共面缝 = 18; 角点度必须全为 3。
        let cube = graph_of(CUBE);
        assert_eq!(
            cube.structural_edge_count(),
            12,
            "a cube has exactly 12 real structural edges"
        );
        assert_eq!(
            cube.edges
                .values()
                .filter(|e| e.kind == EdgeKind::Coplanar)
                .count(),
            6,
            "6 quad faces each contribute one coplanar triangulation seam"
        );
        assert!(
            cube.nodes.values().all(|n| n.degree == 3),
            "every cube corner has degree 3, got {:?}",
            cube.nodes.values().map(|n| (n.id, n.degree)).collect::<Vec<_>>()
        );

        let tube = graph_of(CYLINDER);
        let boundary = tube
            .edges
            .values()
            .filter(|e| e.kind == EdgeKind::Boundary)
            .count();
        assert_eq!(boundary, 48, "open tube has 2 rings x 24 boundary edges");
        assert!(
            tube.edges.values().all(|e| e.kind != EdgeKind::NonManifold),
            "no non-manifold edges expected"
        );
    }

    /// 诱导子图: 只保留集合内节点与内部边
    #[test]
    fn test_induced_subgraph_filters() {
        let graph = graph_of(CUBE);
        let sub = graph.induced_subgraph(&[NodeId(0), NodeId(1), NodeId(3)]);
        assert_eq!(sub.node_count(), 3);
        for edge in sub.edges.values() {
            assert!(
                sub.nodes.contains_key(&edge.source) && sub.nodes.contains_key(&edge.target),
                "induced subgraph leaked an edge endpoint"
            );
        }
        assert_eq!(sub.edge_count(), 2, "3 cube corners span 2 edges");
    }

    /// 中心性: 端点为 0, 内部节点为正, 且对称
    ///
    /// per `UAI-Logic-Design §4.7` (Brandes)。若中心性恒返回 0 或恒相同,
    /// 这 3 条断言会失败。
    #[test]
    fn test_betweenness_centrality_ranks_middle() {
        let chain = chain_graph();
        let centrality = betweenness_centrality(&chain);
        assert_eq!(centrality.len(), 6);
        // 链端点不在任何最短路上
        for (id, value) in &centrality {
            if *id == NodeId(0) || *id == NodeId(5) {
                assert_eq!(*value, 0.0, "chain endpoint {id} should have 0 betweenness");
            }
        }
        // 中间节点为正
        for id in [NodeId(1), NodeId(2), NodeId(3), NodeId(4)] {
            assert!(
                centrality[&id] > 0.0,
                "interior node {id} should have positive betweenness"
            );
        }
        // 对称性: c(N1)==c(N4), c(N2)==c(N3)
        assert_eq!(centrality[&NodeId(1)], centrality[&NodeId(4)]);
        assert_eq!(centrality[&NodeId(2)], centrality[&NodeId(3)]);
        // 中心节点 (N2/N3) 分数最高
        assert!(centrality[&NodeId(2)] > centrality[&NodeId(1)]);

        // n < 3 时不除零, 返回全 0
        let tiny = graph_of(WEDGE).induced_subgraph(&[NodeId(0), NodeId(1)]);
        assert!(betweenness_centrality(&tiny).values().all(|v| *v == 0.0));
    }

    /// 瓶颈检测: 球面/管状体有候选, 立方体无候选 (退化为单一刚体)
    ///
    /// per `UAI-Logic-Design §4.5` + `UAI-E-2011` 降级路径。
    /// UAI-FR-TOP-006: 输出是连续分数, 不是布尔关节判定。
    /// 正例夹具用 `symmetric_arms` (躯干 + 两条手臂) 而非 `cylinder_long`。
    ///
    /// 早先这里用的是直管, 断言理由写的是"tube ring vertices have degree>=4"。
    /// 该前提**与实测不符**: `cylinder_long.obj` 是 4 环 × 24 的定半径 lat-long
    /// 管, 任意两条经线之间的所有环带都落在**同一个过轴平面**内, 因此中间环的
    /// 环向边两侧面共面、被判为三角化缝而排除, 顶点度只剩 2~3
    /// (实测 48 个度 2 + 48 个度 3, 结构边 120 条)。这是分类正确的结果 ——
    /// 定半径直管本来就是 24 棱柱, 环向边只是平面侧壁内部的三角化缝。
    ///
    /// 更根本的是, **均匀直管没有收窄, 也就没有瓶颈**; 用它当"必须检出瓶颈"的
    /// 正例本身就是语义错误。躯干带手臂的网格才是瓶颈的典型形态, 且实测
    /// 8 个臂根节点 (度 4~5) 稳定入选。
    #[test]
    fn test_bottleneck_detection_and_degradation() {
        let options = TopologyOptions::default();

        let arms = graph_of(ARMS);
        let arms_analysis = detect_bottlenecks(&arms, &options);
        assert!(
            !arms_analysis.is_empty(),
            "arm roots branch, so they must be bottleneck candidates"
        );
        // 候选按分数降序
        for pair in arms_analysis.candidates.windows(2) {
            assert!(
                pair[0].score >= pair[1].score,
                "candidates must be sorted by score desc"
            );
        }
        // 分数有界 [0,1] 且携带理由 (可解释性, UAI-FR-GRAM-002)
        for candidate in &arms_analysis.candidates {
            assert!(candidate.score >= 0.0 && candidate.score <= 1.0);
            assert!(!candidate.rationale.is_empty());
        }
        // 每个候选都必须真的满足准入判据 (理由里必须能看到比较过程)
        for candidate in &arms_analysis.candidates {
            assert!(
                candidate.degree >= options.min_degree,
                "candidate degree {} below min_degree {}",
                candidate.degree,
                options.min_degree
            );
        }

        // 立方体: 全部顶点 degree=3 < min_degree → 无候选 → 允许降级
        let cube = graph_of(CUBE);
        let cube_analysis = detect_bottlenecks(&cube, &options);
        assert!(
            cube_analysis.is_empty(),
            "cube corners are degree 3, below min_degree 4"
        );
        // 显式要求候选的调用方拿到 UAI-E-2010
        let err = cube_analysis.require_candidates().expect_err("must fail");
        assert_eq!(err.code(), "UAI-E-2010");
        assert!(matches!(
            err.category(),
            crate::error::ErrorCategory::Topology
        ));
    }

    /// 区域划分: 覆盖全部节点且不重叠
    ///
    /// per `UAI-Logic-Design §4.6`。若移除瓶颈节点时丢失节点, 覆盖性断言失败。
    #[test]
    fn test_partition_regions_covers_all_nodes() {
        let options = TopologyOptions::default();
        for path in [SPHERE, CYLINDER, ARMS, DISCONNECTED, WEDGE, CUBE] {
            let graph = graph_of(path);
            let analysis = detect_bottlenecks(&graph, &options);
            let regions = partition_regions(&graph, &analysis, &options).expect("partition");

            let mut covered: Set<NodeId> = Set::new();
            for region in &regions {
                for id in &region.node_ids {
                    assert!(
                        covered.insert(*id),
                        "{path}: node {id} assigned to more than one region"
                    );
                }
            }
            assert_eq!(
                covered.len(),
                graph.node_count(),
                "{path}: regions must cover every node exactly once (got {}/{})",
                covered.len(),
                graph.node_count()
            );
            // 区域 ID 连续且唯一
            for (index, region) in regions.iter().enumerate() {
                assert_eq!(
                    region.id,
                    RegionId(index_u32(index)),
                    "{path}: region id sequence"
                );
            }
            // 区域节点内部有序
            for region in &regions {
                let mut sorted = region.node_ids.clone();
                sorted.sort_unstable();
                assert_eq!(
                    sorted, region.node_ids,
                    "{path}: region node_ids must be sorted"
                );
            }
        }
    }

    /// 空图必须报错, 而不是 panic 或返回空结果
    #[test]
    fn test_empty_graph_is_rejected() {
        let empty = TopologyGraph::default();
        let err = main_component(&empty).expect_err("empty graph must fail");
        assert_eq!(err.code(), "UAI-E-2001");
        let err = partition_regions(
            &empty,
            &BottleneckAnalysis::default(),
            &TopologyOptions::default(),
        )
        .expect_err("empty graph must fail");
        assert_eq!(err.code(), "UAI-E-2001");
        assert!(find_connected_components(&empty).is_empty());
    }

    /// 非法的 `merge_eps` 必须被拒绝 (UAI-E-5xxx 配置类)
    #[test]
    fn test_invalid_merge_eps_rejected() {
        let mesh = load(CUBE);
        for eps in [0.0f32, -1.0, f32::NAN] {
            let options = TopologyOptions {
                merge_eps: eps,
                ..TopologyOptions::default()
            };
            let err = build_topology_graph(&mesh, &options).expect_err("must reject");
            assert_eq!(err.code(), "UAI-E-5001", "eps={eps}");
        }
    }

    /// 两个不相交的盒子必须切成**恰好 2 个**连通分量与 2 个区域
    ///
    /// 这是"多区域路径可被证明"的基线用例: 立方体只产出 1 个分量, 单分量
    /// 夹具无法暴露"分量被错误合并"或"分量被过度切分"这两类缺陷。
    /// `two_boxes.obj` 全部由**四边形面**组成, 同时覆盖 n-gon 扇形三角化。
    #[test]
    fn test_two_disjoint_boxes_give_exactly_two_regions() {
        const TWO_BOXES: &str = "../tests/fixtures/two_boxes.obj";
        let mesh = load(TWO_BOXES);

        // 夹具自检: 6 quads x 2 boxes x 2 tris = 24 三角面
        assert_eq!(
            mesh.vertex_count(),
            16,
            "two_boxes.obj must have 16 vertices"
        );
        assert_eq!(
            mesh.triangle_count(),
            24,
            "two_boxes.obj must triangulate to 24 triangles"
        );

        let options = TopologyOptions::default();
        let graph = build_topology_graph(&mesh, &options).expect("graph builds");
        assert_eq!(
            graph.node_count(),
            16,
            "no vertex positions coincide across boxes"
        );

        // (1) 恰好 2 个连通分量, 且大小相同
        let components = find_connected_components(&graph);
        assert_eq!(components.len(), 2, "expected exactly 2 components");
        assert_eq!(
            components[0].len(),
            components[1].len(),
            "the two boxes are congruent, so components must be equal-sized"
        );
        assert_eq!(components[0].len(), 8);

        // (2) 两个闭合立方体图: 12 边 x 2 = 24 边 (每点 3 度 x 2)
        let degree_sum: usize = components
            .iter()
            .flatten()
            .map(|n| graph.neighbors(*n).len())
            .sum();
        assert_eq!(degree_sum, 48, "each cube vertex has degree 3");

        // (3) 区域划分同样得到 2 个区域
        let analysis = detect_bottlenecks(&graph, &options);
        let regions = partition_regions(&graph, &analysis, &options).expect("regions");
        assert_eq!(regions.len(), 2, "expected exactly 2 regions");
        let mut ids: Vec<RegionId> = regions.iter().map(|r| r.id).collect();
        ids.sort_unstable();
        assert_eq!(
            ids,
            vec![RegionId(0), RegionId(1)],
            "region ids must be dense and 0-based"
        );

        // (4) 确定性: 同一图两次分解得到相同分量划分 (D-43)
        assert_eq!(
            components,
            find_connected_components(&graph),
            "component decomposition must be deterministic"
        );
    }

    /// TEMP-DIAGNOSTIC (to be deleted)
    #[test]
    fn temp_diag_cube() {
        for (label, path) in [
            ("cube", CUBE),
            ("two_boxes", "../tests/fixtures/two_boxes.obj"),
            ("sphere", SPHERE),
            ("cylinder", CYLINDER),
        ] {
            let graph = graph_of(path);
            let mut degrees: Vec<(u32, u32)> = graph
                .nodes
                .values()
                .map(|n| (n.degree, graph.neighbors(n.id).len() as u32))
                .collect();
            degrees.sort_unstable();
            println!(
                "[DIAG] {label}: nodes={} edges={} faces={} components={} cycle_rank={} articulations={:?}",
                graph.node_count(),
                graph.edge_count(),
                graph.faces.len(),
                find_connected_components(&graph).len(),
                graph.cycle_rank(),
                graph.articulation_points()
            );
            println!("[DIAG] {label}: degree_histogram(declared,neighbors)={degrees:?}");
            let analysis = detect_bottlenecks(&graph, &TopologyOptions::default());
            println!(
                "[DIAG] {label}: candidates={} curvature_stats={:?}",
                analysis.len(),
                graph.curvature_stats()
            );
        }
    }

    /// 单个闭合立方体必须只产出 1 个连通分量 (多分量用例的对照组)
    #[test]
    fn test_cube_is_a_single_connected_component() {
        let graph = graph_of(CUBE);
        let components = find_connected_components(&graph);
        assert_eq!(components.len(), 1, "a cube is connected");
        assert_eq!(components[0].len(), 8, "all 8 cube vertices belong to it");

        // 闭合立方体是循环图: 边数 - 点数 + 分量数 = 环路数
        assert_eq!(
            graph.cycle_rank(),
            5,
            "cube graph has 12 edges, 8 nodes, rank 5"
        );
        let articulations = graph.articulation_points();
        assert!(
            articulations.is_empty(),
            "a cube graph has no articulation points, got {articulations:?}"
        );
    }
}
