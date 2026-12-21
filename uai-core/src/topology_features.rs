//! # Topology Feature Engine（`UAI-DD-MOD-003`）
//!
//! 依 [`UAI-DD-MOD-003`] 实现：连通性 / 边界 / 分支 / 环路 / 瓶颈评分 / 区域邻接。
//!
//! 处理契约（`UAI-DD-MOD-003` §2.3）：
//!
//! ```text
//! extract_topology(mesh, regions) -> Map<RegionId, TopologyEvidence> + RegionAdjacencyGraph
//! ```
//!
//! 覆盖 `UAI-UT-001` 的 CASE-021~030（`docs/07-ut-test-design/UAI-Unit-Test-Design.md`）。
//!
//! ## 本实现的明确口径
//!
//! 规格只给出组件职责与算法方针（`UAI-DD-ALG-001`），未锁定可断言的离散定义。
//! 为使行为**可断言、可复现**，本实现固定如下口径：
//!
//! | 量 | 定义 |
//! |---|---|
//! | 连通分量 | 复用 [`crate::topology::TopologyGraph::connected_components`]，分量号 = 分量在返回序列中的下标 |
//! | 边界 | 区域内存在**两端都在区域内**且 `EdgeKind::Boundary`（仅 1 面邻接）的边 |
//! | 分支 / 环路 | 区域三角形沿主轴分箱后的 **Reeb 图**：箱内按共享顶点连通分组件，跨相邻箱连边；`branch_count` = 度 ≥ 3 的 Reeb 节点数，`loop_count` = 环数 `E − V + C` |
//! | 瓶颈分数 | `UAI-DD-ALG-001`：`clamp(1 − 本区最小截面积 / 邻区平均最小截面积, 0, 1)`；**无邻居 ⇒ 0.0** |
//! | 最小截面积 | 沿主轴分箱，箱内顶点到主轴（过质心）最大距离 `r` ⇒ 面积 `π r²`；**两端极值箱不计入**（球/柱端面天然收缩，不构成瓶颈） |
//! | 区域邻接 | `CONNECTS` 边取原始邻接的**生成森林**（无环），原始邻接另存于 `raw_neighbors`；原始邻接按**跨区域的网格边**判定，**含三角化共面缝**（两个区域共享一条共面缝 ⇒ 它们在几何上确实相邻） |
//!
//! > **Reeb 口径的已知表现**：环面沿主轴切片时，中段切片会同时切到环的两侧，
//! > 故 Reeb 图上会出现 1 个分裂点与 1 个汇合点（`branch_count = 2`）并构成 1 个环
//! > （`loop_count = 1`）。`UAI-UT-CASE-026` 只断言 `loop_count >= 1`，与该表现一致。
//!
//! ## 强约束（`UAI-FR-TOP-006`）
//!
//! [`TopologyEvidence`] **不含** `is_joint` / `joint_type` 字段 —— 瓶颈只产出连续证据分数，
//! 是否为关节由下游 Grammar / Motion / Physics 规则综合判定。
//!
//! ## 降级口径
//!
//! 单个区域的分析失败（如区域引用了不存在的节点、区域内没有三角形）**不阻断**其他区域：
//! 该区域的 `evidence_incomplete = true`（对应 `UAI-ERR-002`），其余区域与邻接图照常产出。
//!
//! [`UAI-DD-MOD-003`]: ../../docs/03-detailed-design/02-module-internal-design.md

use std::collections::{btree_map::Entry, BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::error::{Result, UaiError};
use crate::mesh::{Mesh, Vec3};
use crate::numeric::{count_to_f32, saturating_floor_to_i64};
use crate::topology::{
    build_topology_graph, curvature_stats, medial_summary, principal_axes, quantize,
    symmetry_score, thickness, CurvatureStats, EdgeKind, MedialSummary, NodeId, PositionKey,
    TopologyGraph,
};

/// 区域 ID
pub type RegionId = u64;

/// 区域集合：区域 ID → 该区域覆盖的拓扑节点 ID
pub type RegionSet = BTreeMap<RegionId, Vec<NodeId>>;

/// 拓扑证据 schema 版本（与 [`crate::evidence::SCHEMA_VERSION`] 同一基线）
pub const TOPOLOGY_EVIDENCE_SCHEMA_VERSION: &str = "1.0.0";

/// 默认顶点合并容差（与 `uai-core` 既有拓扑图构建口径一致）
pub const DEFAULT_MERGE_EPS: f32 = 1e-6;

/// 默认主轴切片数
pub const DEFAULT_SLICES: usize = 8;

/// 区域间关系类型（`UAI-DD-REL-001`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationType {
    /// 空间邻接（共享网格边）
    Connects,
    /// 层级归属（父 → 子）
    PartOf,
    /// 镜像对称
    SymmetricWith,
    /// 相对运动
    MovesRelativeTo,
    /// 经由关节连接
    AttachedVia,
}

/// 区域邻接边
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RegionEdge {
    /// 源区域
    pub source: RegionId,
    /// 目标区域
    pub target: RegionId,
    /// 关系类型
    pub relation: RelationType,
    /// 置信度（`CONNECTS` 由网格边直接观测，恒为 `1.0`）
    pub confidence: f32,
}

/// 区域邻接图（`UAI-FR-TOP-005`）
///
/// **无环口径**：`edges` 中的 `CONNECTS` 边构成**生成森林**（`UAI-UT-CASE-027`
/// 要求邻接图无环）；完整邻接关系保留在 [`Self::raw_neighbors`]，
/// 被森林丢弃的环边数记在 [`Self::omitted_cycle_edges`]，保证信息不静默丢失。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RegionAdjacencyGraph {
    /// 区域节点
    pub nodes: BTreeSet<RegionId>,
    /// 关系边（`CONNECTS` 为生成森林）
    pub edges: Vec<RegionEdge>,
    /// 原始邻接（未去环）
    pub raw_neighbors: BTreeMap<RegionId, BTreeSet<RegionId>>,
    /// 因去环而未进入 `edges` 的原始邻接对数
    pub omitted_cycle_edges: usize,
}

impl RegionAdjacencyGraph {
    /// 森林邻居（由 `edges` 导出，升序去重）
    pub fn neighbors(&self, id: RegionId) -> Vec<RegionId> {
        let mut out: BTreeSet<RegionId> = BTreeSet::new();
        for edge in &self.edges {
            if edge.relation != RelationType::Connects {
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

    /// 原始邻居（未去环，升序）
    pub fn raw_neighbor_ids(&self, id: RegionId) -> Vec<RegionId> {
        self.raw_neighbors
            .get(&id)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default()
    }

    /// `CONNECTS` 边是否构成森林（无环）
    pub fn is_forest(&self) -> bool {
        let mut uf = UnionFind::new(self.nodes.len());
        let index: BTreeMap<RegionId, usize> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(i, id)| (*id, i))
            .collect();
        for edge in &self.edges {
            if edge.relation != RelationType::Connects {
                continue;
            }
            let (Some(a), Some(b)) = (index.get(&edge.source), index.get(&edge.target)) else {
                return false;
            };
            if a == b {
                return false;
            }
            if uf.find(*a) == uf.find(*b) {
                return false;
            }
            uf.union(*a, *b);
        }
        true
    }
}

/// 厚度统计摘要（`UAI-DD-DATA` §3.2 `thickness_stats`）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ThicknessStats {
    /// 各切片厚度的均值
    pub mean: f32,
    /// 各切片厚度的标准差
    pub std: f32,
}

/// 拓扑证据（`UAI-DD-DATA` §3.2）
///
/// **强约束**：本结构**不得**出现 `is_joint` / `joint_type` 字段
/// （`UAI-FR-TOP-006`：瓶颈只产出连续证据分数）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TopologyEvidence {
    /// 关联区域
    pub region_id: RegionId,
    /// 曲率统计摘要
    pub curvature_stats: CurvatureStats,
    /// 厚度统计摘要
    pub thickness_stats: ThicknessStats,
    /// 体积估计（区域三角面有向体积之和；仅闭合区域为真实体积）
    pub volume: f32,
    /// 归一化伸长度（0~1，`1` = 各向同性；定义 = `√(λ2/λ0)`）
    pub elongation: f32,
    /// 对称性分数（0~1）
    pub symmetry_score: f32,
    /// 测地邻接区域引用（原始邻接，升序）
    pub geodesic_adjacency: Vec<RegionId>,
    /// 中轴摘要（顶点不足或退化时为 `None`）
    pub medial_summary: Option<MedialSummary>,
    /// 所属连通分量
    pub connectivity_component_id: u32,
    /// 是否含边界
    pub boundary_flag: bool,
    /// 分支数（Reeb 图中度 ≥ 3 的节点数）
    pub branch_count: u32,
    /// 环路数（Reeb 图环数 `E − V + C`）
    pub loop_count: u32,
    /// 瓶颈强度（0~1，**非布尔关节结论**）
    pub bottleneck_score: f32,
    /// 是否因局部计算失败而不完整（`UAI-ERR-002`）
    pub evidence_incomplete: bool,
    /// schema 版本
    pub schema_version: String,
}

/// 拓扑特征抽取结果
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TopologyExtraction {
    /// 区域 ID → 拓扑证据
    pub evidence: BTreeMap<RegionId, TopologyEvidence>,
    /// 区域邻接图
    pub adjacency: RegionAdjacencyGraph,
}

/// 拓扑特征抽取参数
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TopologyFeatureConfig {
    /// 顶点合并容差（米）
    pub merge_eps: f32,
    /// 主轴切片数（最小 2）
    pub slices: usize,
}

impl Default for TopologyFeatureConfig {
    fn default() -> Self {
        Self {
            merge_eps: DEFAULT_MERGE_EPS,
            slices: DEFAULT_SLICES,
        }
    }
}

/// 区域内的三角形（拓扑节点 ID + 顶点位置）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegionTriangle {
    /// 三个顶点的拓扑节点 ID
    pub nodes: [NodeId; 3],
    /// 三个顶点的位置
    pub positions: [Vec3; 3],
}

/// 分支 / 环路检测结果
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchLoopReport {
    /// 分支数
    pub branch_count: u32,
    /// 环路数
    pub loop_count: u32,
}

// ============================================================
// 组件
// ============================================================

/// `ConnectivityAnalyzer`：连通分量与组件划分（`UAI-FR-TOP-001`）
#[derive(Debug, Clone, Copy, Default)]
pub struct ConnectivityAnalyzer;

impl ConnectivityAnalyzer {
    /// 每个区域所属的连通分量号
    ///
    /// 分量号 = 该分量在 [`TopologyGraph::connected_components`] 返回序列中的下标
    /// （分量按最小节点 ID 升序出现，故确定性）。区域跨多个分量时取**最小**分量号。
    pub fn analyze(graph: &TopologyGraph, regions: &RegionSet) -> BTreeMap<RegionId, u32> {
        let mut component_of: BTreeMap<NodeId, u32> = BTreeMap::new();
        for (index, component) in graph.connected_components().iter().enumerate() {
            let id = u32::try_from(index).unwrap_or(u32::MAX);
            for node in component {
                component_of.insert(*node, id);
            }
        }
        regions
            .iter()
            .map(|(region_id, node_ids)| {
                let component = node_ids
                    .iter()
                    .filter_map(|n| component_of.get(n).copied())
                    .min()
                    .unwrap_or(0);
                (*region_id, component)
            })
            .collect()
    }
}

/// `BoundarySeamDetector`：边界与缝合线检测（`UAI-FR-TOP-002`）
#[derive(Debug, Clone, Copy, Default)]
pub struct BoundarySeamDetector;

impl BoundarySeamDetector {
    /// 区域内是否存在边界边（两端都在区域内、仅 1 面邻接）
    pub fn detect(graph: &TopologyGraph, nodes: &BTreeSet<NodeId>) -> bool {
        graph.edges.values().any(|edge| {
            edge.kind == EdgeKind::Boundary
                && nodes.contains(&edge.source)
                && nodes.contains(&edge.target)
        })
    }
}

/// `BranchLoopDetector`：分支与环路检测（`UAI-FR-TOP-003`）
///
/// 口径见模块文档：区域三角形沿主轴分箱 → 箱内按共享顶点分组件 → 跨相邻箱连边
/// 得到 Reeb 图；`branch_count` = 度 ≥ 3 的节点数，`loop_count` = `E − V + C`。
#[derive(Debug, Clone, Copy, Default)]
pub struct BranchLoopDetector;

impl BranchLoopDetector {
    /// 分析一个区域的分支 / 环路结构
    ///
    /// # Errors
    /// 区域没有三角形、顶点不足以定主轴、或主轴方向退化（长度 ≤ `f32::EPSILON`）时
    /// 返回 [`UaiError::InvariantViolation`]（`UAI-E-9001`）。
    ///
    /// > **已知局限**：错误码目录暂无「区域内部分析失败」专用码，此处复用 `UAI-E-9001`。
    pub fn analyze(
        vertices: &[Vec3],
        triangles: &[RegionTriangle],
        slices: usize,
    ) -> Result<BranchLoopReport> {
        if triangles.is_empty() {
            return Err(UaiError::InvariantViolation {
                msg: "branch/loop detection requires at least one triangle".into(),
            });
        }
        let frame = AxisFrame::of(vertices).ok_or_else(|| UaiError::InvariantViolation {
            msg: "branch/loop detection requires a non-degenerate principal axis".into(),
        })?;
        let slices = slices.max(2);
        let spans = triangle_spans(triangles, &frame, slices);
        let labels = bin_labels(triangles, &spans);
        let adjacency = reeb_adjacency(&spans, &labels);

        let node_count = adjacency.len();
        let edge_count: usize = adjacency.values().map(BTreeSet::len).sum::<usize>() / 2;
        let component_count = count_components(&adjacency);
        let branch_count = adjacency.values().filter(|nbrs| nbrs.len() >= 3).count();

        Ok(BranchLoopReport {
            branch_count: u32::try_from(branch_count).unwrap_or(u32::MAX),
            loop_count: cycle_count(edge_count, node_count, component_count),
        })
    }
}

/// `BottleneckScorer`：瓶颈强度评分（`UAI-FR-TOP-004` / `UAI-DD-ALG-001`）
///
/// **只产出连续证据分数**，不做布尔关节判定（`UAI-FR-TOP-006`）。
#[derive(Debug, Clone, Copy, Default)]
pub struct BottleneckScorer;

impl BottleneckScorer {
    /// `UAI-DD-ALG-001`：`clamp(1 − 本区截面积 / 邻区平均截面积, 0, 1)`
    ///
    /// 无邻居时返回 `0.0`（瓶颈是**相对邻域**的收缩，无邻域即无瓶颈证据）。
    pub fn score(local_area: f32, neighbor_areas: &[f32]) -> f32 {
        if neighbor_areas.is_empty() {
            return 0.0;
        }
        let sum: f32 = neighbor_areas.iter().sum();
        let avg = sum / count_to_f32(neighbor_areas.len());
        let ratio = local_area / avg.max(f32::EPSILON);
        (1.0 - ratio).clamp(0.0, 1.0)
    }

    /// 区域的最小截面积（口径见模块文档）
    ///
    /// 顶点不足、主轴退化或没有任何非空切片时返回 `None`。
    pub fn min_cross_section_area(
        vertices: &[Vec3],
        triangles: &[RegionTriangle],
        slices: usize,
    ) -> Option<f32> {
        let frame = AxisFrame::of(vertices)?;
        let slices = slices.max(2);
        let spans = triangle_spans(triangles, &frame, slices);

        let mut radii: BTreeMap<usize, f32> = BTreeMap::new();
        for (tri, span) in triangles.iter().zip(spans.iter()) {
            for bin in span.0..=span.1 {
                for position in tri.positions {
                    let radius = frame.perp_distance(position);
                    let slot = radii.entry(bin).or_insert(0.0);
                    if radius > *slot {
                        *slot = radius;
                    }
                }
            }
        }
        if radii.is_empty() {
            return None;
        }

        let first = *radii.keys().next()?;
        let last = *radii.keys().next_back()?;
        let interior: Vec<f32> = radii
            .iter()
            .filter(|(bin, _)| **bin != first && **bin != last)
            .map(|(_, r)| std::f32::consts::PI * r * r)
            .collect();
        let candidates = if interior.is_empty() {
            radii
                .values()
                .map(|r| std::f32::consts::PI * r * r)
                .collect()
        } else {
            interior
        };
        candidates.into_iter().reduce(f32::min)
    }
}

/// `RegionAdjacencyBuilder`：构建 Region Adjacency Graph（`UAI-FR-TOP-005`）
#[derive(Debug, Clone, Copy, Default)]
pub struct RegionAdjacencyBuilder;

impl RegionAdjacencyBuilder {
    /// 由拓扑图与区域集合构建邻接图
    ///
    /// - 原始邻接：两个区域之间存在**跨区域网格边**即相邻。判定使用**全部**网格边
    ///   （含 [`crate::topology::EdgeKind::Coplanar`] 三角化共面缝）—— 两个区域共享
    ///   一条共面缝时，它们在几何上确实相邻。
    /// - `edges`：对原始邻接取**生成森林**（BFS，起点为最小区域 ID），保证无环。
    /// - 节点被多个区域声明时归**最小**区域 ID。
    /// - `PART_OF` 边不由本组件产出（`MOD-003` 的区域集合是扁平的，层级关系由 `MOD-004` 产出）。
    pub fn build(graph: &TopologyGraph, regions: &RegionSet) -> RegionAdjacencyGraph {
        let mut node_region: BTreeMap<NodeId, RegionId> = BTreeMap::new();
        for (region_id, node_ids) in regions {
            for node in node_ids {
                node_region.entry(*node).or_insert(*region_id);
            }
        }

        let mut raw_neighbors: BTreeMap<RegionId, BTreeSet<RegionId>> = BTreeMap::new();
        for region_id in regions.keys() {
            raw_neighbors.entry(*region_id).or_default();
        }
        for edge in graph.edges.values() {
            let (Some(a), Some(b)) = (node_region.get(&edge.source), node_region.get(&edge.target))
            else {
                continue;
            };
            if a == b {
                continue;
            }
            raw_neighbors.entry(*a).or_default().insert(*b);
            raw_neighbors.entry(*b).or_default().insert(*a);
        }

        let mut adjacency = RegionAdjacencyGraph {
            nodes: regions.keys().copied().collect(),
            edges: Vec::new(),
            raw_neighbors,
            omitted_cycle_edges: 0,
        };

        let mut visited: BTreeSet<RegionId> = BTreeSet::new();
        for start in adjacency.nodes.iter().copied() {
            if !visited.insert(start) {
                continue;
            }
            let mut queue = VecDeque::from([start]);
            while let Some(current) = queue.pop_front() {
                for neighbor in adjacency.raw_neighbor_ids(current) {
                    if visited.insert(neighbor) {
                        adjacency.edges.push(RegionEdge {
                            source: current,
                            target: neighbor,
                            relation: RelationType::Connects,
                            confidence: 1.0,
                        });
                        queue.push_back(neighbor);
                    }
                }
            }
        }

        let raw_pairs = adjacency
            .raw_neighbors
            .values()
            .map(BTreeSet::len)
            .sum::<usize>()
            / 2;
        adjacency.omitted_cycle_edges = raw_pairs.saturating_sub(adjacency.edges.len());
        adjacency
    }
}

// ============================================================
// 入口
// ============================================================

/// 抽取拓扑特征（`UAI-DD-MOD-003` 处理契约）
///
/// # Errors
/// 拓扑图构建失败（如空网格）时返回错误；**单个区域**的分析失败不会返回错误，
/// 而是把该区域标记为 `evidence_incomplete = true`。
pub fn extract_topology(
    mesh: &Mesh,
    regions: &RegionSet,
    config: &TopologyFeatureConfig,
) -> Result<TopologyExtraction> {
    let graph = build_topology_graph(mesh, config.merge_eps)?;
    let node_by_key: BTreeMap<PositionKey, NodeId> = graph
        .nodes
        .iter()
        .map(|(id, node)| (quantize(node.position, config.merge_eps), *id))
        .collect();
    let all_triangles = mesh_triangles(mesh, &node_by_key, config.merge_eps);
    let component_of = ConnectivityAnalyzer::analyze(&graph, regions);
    let adjacency = RegionAdjacencyBuilder::build(&graph, regions);

    let mut evidence: BTreeMap<RegionId, TopologyEvidence> = BTreeMap::new();
    let mut areas: BTreeMap<RegionId, Option<f32>> = BTreeMap::new();

    for (region_id, node_ids) in regions {
        let nodes: BTreeSet<NodeId> = node_ids.iter().copied().collect();
        if nodes.iter().any(|n| !graph.nodes.contains_key(n)) {
            evidence.insert(*region_id, incomplete_evidence(*region_id, &adjacency));
            areas.insert(*region_id, None);
            continue;
        }
        let vertices: Vec<Vec3> = nodes
            .iter()
            .filter_map(|n| graph.nodes.get(n).map(|node| node.position))
            .collect();
        let triangles: Vec<RegionTriangle> = all_triangles
            .iter()
            .copied()
            .filter(|tri| tri.nodes.iter().all(|n| nodes.contains(n)))
            .collect();

        let area = BottleneckScorer::min_cross_section_area(&vertices, &triangles, config.slices);
        areas.insert(*region_id, area);

        let (branch_count, loop_count, incomplete) =
            match BranchLoopDetector::analyze(&vertices, &triangles, config.slices) {
                Ok(report) => (report.branch_count, report.loop_count, false),
                Err(_) => (0, 0, true),
            };

        evidence.insert(
            *region_id,
            TopologyEvidence {
                region_id: *region_id,
                curvature_stats: curvature_stats(&subgraph(&graph, &nodes)),
                thickness_stats: thickness_stats(&vertices, &triangles, config.slices),
                volume: signed_volume(&triangles),
                elongation: normalized_elongation(&vertices),
                symmetry_score: symmetry_score(&vertices).unwrap_or(0.0),
                geodesic_adjacency: adjacency.raw_neighbor_ids(*region_id),
                medial_summary: medial_summary(&vertices, config.slices),
                connectivity_component_id: component_of.get(region_id).copied().unwrap_or(0),
                boundary_flag: BoundarySeamDetector::detect(&graph, &nodes),
                branch_count,
                loop_count,
                bottleneck_score: 0.0,
                evidence_incomplete: incomplete,
                schema_version: TOPOLOGY_EVIDENCE_SCHEMA_VERSION.to_string(),
            },
        );
    }

    for (region_id, item) in &mut evidence {
        let Some(local_area) = areas.get(region_id).copied().flatten() else {
            continue;
        };
        let neighbor_areas: Vec<f32> = adjacency
            .neighbors(*region_id)
            .iter()
            .filter_map(|n| areas.get(n).copied().flatten())
            .collect();
        item.bottleneck_score = BottleneckScorer::score(local_area, &neighbor_areas);
    }

    Ok(TopologyExtraction {
        evidence,
        adjacency,
    })
}

// ============================================================
// 内部工具
// ============================================================

/// 并查集（确定性：始终把较大的根挂到较小的根上）
struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
        }
    }

    fn find(&mut self, x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut current = x;
        while self.parent[current] != root {
            let next = self.parent[current];
            self.parent[current] = root;
            current = next;
        }
        root
    }

    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return;
        }
        if ra < rb {
            self.parent[rb] = ra;
        } else {
            self.parent[ra] = rb;
        }
    }
}

/// 主轴参考系（过质心、方向为 PCA 主轴）
struct AxisFrame {
    centroid: Vec3,
    dir: Vec3,
    t_min: f32,
    length: f32,
}

impl AxisFrame {
    fn of(vertices: &[Vec3]) -> Option<Self> {
        let axes = principal_axes(vertices)?;
        let dir = axes.directions[0];
        let n = count_to_f32(vertices.len());
        let mut centroid = Vec3::zeros();
        for v in vertices {
            centroid += *v;
        }
        centroid /= n;

        let mut t_min = f32::INFINITY;
        let mut t_max = f32::NEG_INFINITY;
        for v in vertices {
            let t = (*v - centroid).dot(&dir);
            t_min = t_min.min(t);
            t_max = t_max.max(t);
        }
        let length = t_max - t_min;
        if !length.is_finite() || length <= f32::EPSILON {
            return None;
        }
        Some(Self {
            centroid,
            dir,
            t_min,
            length,
        })
    }

    fn axial(&self, v: Vec3) -> f32 {
        (v - self.centroid).dot(&self.dir)
    }

    fn perp_distance(&self, v: Vec3) -> f32 {
        let t = self.axial(v);
        (v - self.centroid - self.dir * t).norm()
    }

    fn bin(&self, t: f32, slices: usize) -> usize {
        let scaled = f64::from((t - self.t_min) / self.length) * f64::from(count_to_f32(slices));
        let raw = saturating_floor_to_i64(scaled);
        let last = i64::try_from(slices.saturating_sub(1)).unwrap_or(0);
        usize::try_from(raw.clamp(0, last)).unwrap_or(0)
    }
}

/// 每个三角形沿主轴跨越的切片区间 `(起, 止)`（闭区间）
fn triangle_spans(
    triangles: &[RegionTriangle],
    frame: &AxisFrame,
    slices: usize,
) -> Vec<(usize, usize)> {
    triangles
        .iter()
        .map(|tri| {
            let ts = [
                frame.axial(tri.positions[0]),
                frame.axial(tri.positions[1]),
                frame.axial(tri.positions[2]),
            ];
            let lo = ts.iter().copied().fold(f32::INFINITY, f32::min);
            let hi = ts.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            (frame.bin(lo, slices), frame.bin(hi, slices))
        })
        .collect()
}

/// 每个 `(三角形, 切片)` 的箱内连通组件标签
fn bin_labels(
    triangles: &[RegionTriangle],
    spans: &[(usize, usize)],
) -> BTreeMap<(usize, usize), u32> {
    let mut by_bin: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (tri_index, (lo, hi)) in spans.iter().enumerate() {
        for bin in *lo..=*hi {
            by_bin.entry(bin).or_default().push(tri_index);
        }
    }

    let mut labels: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    for (bin, tri_indices) in &by_bin {
        let mut uf = UnionFind::new(tri_indices.len());
        let mut first_by_node: BTreeMap<NodeId, usize> = BTreeMap::new();
        for (local, tri_index) in tri_indices.iter().enumerate() {
            for node in triangles[*tri_index].nodes {
                match first_by_node.entry(node) {
                    Entry::Vacant(slot) => {
                        slot.insert(local);
                    }
                    Entry::Occupied(slot) => uf.union(local, *slot.get()),
                }
            }
        }
        let mut root_label: BTreeMap<usize, u32> = BTreeMap::new();
        for (local, tri_index) in tri_indices.iter().enumerate() {
            let root = uf.find(local);
            let next = u32::try_from(root_label.len()).unwrap_or(u32::MAX);
            let label = *root_label.entry(root).or_insert(next);
            labels.insert((*tri_index, *bin), label);
        }
    }
    labels
}

/// Reeb 图邻接表：`(切片, 组件标签)` → 相邻节点
fn reeb_adjacency(
    spans: &[(usize, usize)],
    labels: &BTreeMap<(usize, usize), u32>,
) -> BTreeMap<(usize, u32), BTreeSet<(usize, u32)>> {
    let mut adjacency: BTreeMap<(usize, u32), BTreeSet<(usize, u32)>> = BTreeMap::new();
    for (tri_index, (lo, hi)) in spans.iter().enumerate() {
        for bin in *lo..*hi {
            let (Some(a), Some(b)) = (
                labels.get(&(tri_index, bin)),
                labels.get(&(tri_index, bin + 1)),
            ) else {
                continue;
            };
            let (na, nb) = ((bin, *a), (bin + 1, *b));
            if na == nb {
                continue;
            }
            adjacency.entry(na).or_default().insert(nb);
            adjacency.entry(nb).or_default().insert(na);
        }
    }
    adjacency
}

/// Reeb 图连通分量数
fn count_components(adjacency: &BTreeMap<(usize, u32), BTreeSet<(usize, u32)>>) -> usize {
    let mut visited: BTreeSet<(usize, u32)> = BTreeSet::new();
    let mut components = 0usize;
    for start in adjacency.keys() {
        if visited.contains(start) {
            continue;
        }
        components += 1;
        let mut queue = VecDeque::from([*start]);
        while let Some(node) = queue.pop_front() {
            if !visited.insert(node) {
                continue;
            }
            if let Some(neighbors) = adjacency.get(&node) {
                for neighbor in neighbors {
                    if !visited.contains(neighbor) {
                        queue.push_back(*neighbor);
                    }
                }
            }
        }
    }
    components
}

/// 环数 `E − V + C`（饱和到 `u32`）
///
/// 先加后减：`E − V` 可能为负（树状结构 `E = V − 1`），若先做饱和减法会把
/// `E − V` 钳成 0，再加 `C` 得到 `1` —— 树会被误判为有 1 个环。
fn cycle_count(edges: usize, nodes: usize, components: usize) -> u32 {
    let cycles = edges.saturating_add(components).saturating_sub(nodes);
    u32::try_from(cycles).unwrap_or(u32::MAX)
}

/// 网格三角形 → 区域三角形（按量化位置查节点 ID）
fn mesh_triangles(
    mesh: &Mesh,
    node_by_key: &BTreeMap<PositionKey, NodeId>,
    merge_eps: f32,
) -> Vec<RegionTriangle> {
    let mut out = Vec::new();
    for tri in &mesh.triangles {
        if tri.area() <= f32::EPSILON {
            continue;
        }
        let ids = [
            node_by_key.get(&quantize(tri.v0, merge_eps)).copied(),
            node_by_key.get(&quantize(tri.v1, merge_eps)).copied(),
            node_by_key.get(&quantize(tri.v2, merge_eps)).copied(),
        ];
        let (Some(n0), Some(n1), Some(n2)) = (ids[0], ids[1], ids[2]) else {
            continue;
        };
        if n0 == n1 || n1 == n2 || n0 == n2 {
            continue;
        }
        out.push(RegionTriangle {
            nodes: [n0, n1, n2],
            positions: [tri.v0, tri.v1, tri.v2],
        });
    }
    out
}

/// 拓扑图在区域节点集上的诱导子图
fn subgraph(graph: &TopologyGraph, nodes: &BTreeSet<NodeId>) -> TopologyGraph {
    TopologyGraph {
        nodes: graph
            .nodes
            .iter()
            .filter(|(id, _)| nodes.contains(id))
            .map(|(id, node)| (*id, node.clone()))
            .collect(),
        edges: graph
            .edges
            .iter()
            .filter(|(_, edge)| nodes.contains(&edge.source) && nodes.contains(&edge.target))
            .map(|(id, edge)| (*id, edge.clone()))
            .collect(),
        adjacency: graph
            .adjacency
            .iter()
            .filter(|(id, _)| nodes.contains(id))
            .map(|(id, nbrs)| {
                (
                    *id,
                    nbrs.iter().copied().filter(|n| nodes.contains(n)).collect(),
                )
            })
            .collect(),
    }
}

/// 各切片厚度统计（切片内顶点的 `thickness`）
fn thickness_stats(
    vertices: &[Vec3],
    triangles: &[RegionTriangle],
    slices: usize,
) -> ThicknessStats {
    let Some(frame) = AxisFrame::of(vertices) else {
        return ThicknessStats {
            mean: 0.0,
            std: 0.0,
        };
    };
    let slices = slices.max(2);
    let spans = triangle_spans(triangles, &frame, slices);
    let mut per_bin: BTreeMap<usize, Vec<Vec3>> = BTreeMap::new();
    for (tri, (lo, hi)) in triangles.iter().zip(spans.iter()) {
        for bin in *lo..=*hi {
            per_bin.entry(bin).or_default().extend(tri.positions);
        }
    }
    let values: Vec<f32> = per_bin
        .values()
        .filter_map(|positions| thickness(positions))
        .filter(|v| v.is_finite())
        .collect();
    if values.is_empty() {
        return ThicknessStats {
            mean: 0.0,
            std: 0.0,
        };
    }
    let n = count_to_f32(values.len());
    let mean = values.iter().sum::<f32>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / n;
    ThicknessStats {
        mean,
        std: var.sqrt(),
    }
}

/// 区域三角面的有向体积之和（`Σ v0 · (v1 × v2) / 6`）
fn signed_volume(triangles: &[RegionTriangle]) -> f32 {
    let mut sum = 0.0f32;
    for tri in triangles {
        sum += tri.positions[0].dot(&tri.positions[1].cross(&tri.positions[2]));
    }
    sum / 6.0
}

/// 归一化伸长度 `√(λ2/λ0)`（0~1，`1` = 各向同性）
fn normalized_elongation(vertices: &[Vec3]) -> f32 {
    let Some(axes) = principal_axes(vertices) else {
        return 0.0;
    };
    let major = axes.eigenvalues[0].max(0.0);
    let minor = axes.eigenvalues[2].max(0.0);
    if major <= f32::EPSILON {
        return 0.0;
    }
    (minor / major).sqrt().clamp(0.0, 1.0)
}

/// 分析失败区域的占位证据（`evidence_incomplete = true`）
fn incomplete_evidence(region_id: RegionId, adjacency: &RegionAdjacencyGraph) -> TopologyEvidence {
    TopologyEvidence {
        region_id,
        curvature_stats: CurvatureStats {
            mean: 0.0,
            std: 0.0,
            max: 0.0,
        },
        thickness_stats: ThicknessStats {
            mean: 0.0,
            std: 0.0,
        },
        volume: 0.0,
        elongation: 0.0,
        symmetry_score: 0.0,
        geodesic_adjacency: adjacency.raw_neighbor_ids(region_id),
        medial_summary: None,
        connectivity_component_id: 0,
        boundary_flag: false,
        branch_count: 0,
        loop_count: 0,
        bottleneck_score: 0.0,
        evidence_incomplete: true,
        schema_version: TOPOLOGY_EVIDENCE_SCHEMA_VERSION.to_string(),
    }
}

// ============================================================
// 测试（`UAI-UT-001` CASE-021~030）
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::MeshInput;
    use std::path::{Path, PathBuf};

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tests")
            .join("fixtures")
            .join("edge_cases")
            .join(name)
    }

    fn load(name: &str) -> Mesh {
        let input = MeshInput::from_file(fixture(name)).expect("fixture must be present");
        Mesh::parse(&input).expect("fixture must parse")
    }

    fn graph_of(mesh: &Mesh) -> TopologyGraph {
        build_topology_graph(mesh, DEFAULT_MERGE_EPS).expect("topology graph")
    }

    /// 按顶点位置谓词划分区域（未匹配的节点不属于任何区域）
    fn regions_by<F>(graph: &TopologyGraph, mut region_of: F) -> RegionSet
    where
        F: FnMut(Vec3) -> Option<RegionId>,
    {
        let mut regions: RegionSet = BTreeMap::new();
        for (id, node) in &graph.nodes {
            if let Some(region) = region_of(node.position) {
                regions.entry(region).or_default().push(*id);
            }
        }
        regions
    }

    fn extract(mesh: &Mesh, regions: &RegionSet) -> TopologyExtraction {
        extract_topology(mesh, regions, &TopologyFeatureConfig::default()).expect("extract")
    }

    /// 固定种子线性同余发生器（仅供 CASE-027 生成确定性区域划分）
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0 >> 33
        }
    }

    /// CASE-021：哑铃形（FIX-004）颈区瓶颈分数高，但**不得**出现布尔关节判定。
    #[test]
    fn test_case_021_dumbbell_neck_scores_high_without_joint_verdict() {
        let mesh = load("dumbbell.obj");
        let graph = graph_of(&mesh);
        let regions = regions_by(&graph, |p| {
            if p.z.abs() < 1.0 {
                Some(1)
            } else if p.z < 0.0 {
                Some(2)
            } else {
                Some(3)
            }
        });
        assert_eq!(regions.len(), 3, "颈区 + 两端椭球共 3 个区域");

        let out = extract(&mesh, &regions);
        let neck = &out.evidence[&1];
        assert!(
            (0.7..=1.0).contains(&neck.bottleneck_score),
            "颈区瓶颈分数应落在 [0.7, 1.0]，实测 {}",
            neck.bottleneck_score
        );

        // 严禁 is_joint=true（该字段不存在）
        let json = serde_json::to_value(neck).expect("serialize");
        assert!(json.get("is_joint").is_none(), "证据不得含 is_joint");
        assert!(json.get("joint_type").is_none(), "证据不得含 joint_type");
    }

    /// CASE-022：等厚圆柱无收缩，瓶颈分数低（< 0.3）。
    #[test]
    fn test_case_022_uniform_cylinder_scores_low() {
        let mesh = load("cylinder_unifrom_thickness.obj");
        let graph = graph_of(&mesh);
        let regions = regions_by(&graph, |p| {
            if p.z < 1.0 {
                Some(1)
            } else if p.z < 2.0 {
                Some(2)
            } else {
                Some(3)
            }
        });
        assert_eq!(regions.len(), 3);

        let out = extract(&mesh, &regions);
        for (region_id, item) in &out.evidence {
            assert!(
                item.bottleneck_score < 0.3,
                "等厚圆柱区域 {region_id} 的瓶颈分数应 < 0.3，实测 {}",
                item.bottleneck_score
            );
        }
    }

    /// CASE-023：契约 —— 证据只含连续分数，不含 `is_joint` / `joint_type`。
    ///
    /// 编译期：结构体字面量**穷举全部字段**（无 `..Default::default()`），
    /// 字段集合一旦新增/改名即编译失败；`bottleneck_score` 的类型由 `let _: f32` 固定。
    /// 运行时：序列化后的键集合必须与预期**完全相等**。
    #[test]
    fn test_case_023_evidence_has_no_joint_fields() {
        let evidence = TopologyEvidence {
            region_id: 7,
            curvature_stats: CurvatureStats {
                mean: 0.1,
                std: 0.2,
                max: 0.3,
            },
            thickness_stats: ThicknessStats {
                mean: 0.4,
                std: 0.05,
            },
            volume: 1.5,
            elongation: 0.6,
            symmetry_score: 0.7,
            geodesic_adjacency: vec![1, 2],
            medial_summary: None,
            connectivity_component_id: 0,
            boundary_flag: false,
            branch_count: 1,
            loop_count: 0,
            bottleneck_score: 0.9,
            evidence_incomplete: false,
            schema_version: TOPOLOGY_EVIDENCE_SCHEMA_VERSION.to_string(),
        };
        let score: f32 = evidence.bottleneck_score;
        assert!((0.0..=1.0).contains(&score));

        let json = serde_json::to_value(&evidence).expect("serialize");
        let keys: BTreeSet<String> = json
            .as_object()
            .expect("evidence must serialize as object")
            .keys()
            .cloned()
            .collect();
        let expected: BTreeSet<String> = [
            "region_id",
            "curvature_stats",
            "thickness_stats",
            "volume",
            "elongation",
            "symmetry_score",
            "geodesic_adjacency",
            "medial_summary",
            "connectivity_component_id",
            "boundary_flag",
            "branch_count",
            "loop_count",
            "bottleneck_score",
            "evidence_incomplete",
            "schema_version",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        assert_eq!(keys, expected, "字段集合必须与 UAI-DD-DATA §3.2 一致");
        assert!(!keys.contains("is_joint"));
        assert!(!keys.contains("joint_type"));
    }

    /// CASE-024：两个互不连通的组件落在不同 `connectivity_component_id`。
    #[test]
    fn test_case_024_disconnected_components_are_separated() {
        let mesh = load("two_disconnected_components.obj");
        let graph = graph_of(&mesh);
        assert_eq!(
            graph.connected_components().len(),
            2,
            "夹具必须恰有 2 个连通分量"
        );

        let regions = regions_by(&graph, |p| if p.x < 0.0 { Some(1) } else { Some(2) });
        let out = extract(&mesh, &regions);
        assert_ne!(
            out.evidence[&1].connectivity_component_id, out.evidence[&2].connectivity_component_id,
            "两个区域必须落在不同连通分量"
        );
    }

    /// CASE-025：Y 形分叉 —— `branch_count = 1`，`loop_count = 0`。
    #[test]
    fn test_case_025_y_branch_reports_one_branch_and_no_loop() {
        let mesh = load("y_branch.obj");
        let graph = graph_of(&mesh);
        let regions = regions_by(&graph, |_| Some(1));

        let out = extract(&mesh, &regions);
        let item = &out.evidence[&1];
        assert_eq!(item.branch_count, 1, "Y 形应恰有 1 个主分叉");
        assert_eq!(item.loop_count, 0, "树状结构不应有环");
    }

    /// CASE-026：闭合环（环面）—— `loop_count >= 1`。
    #[test]
    fn test_case_026_closed_loop_reports_loop() {
        let mesh = load("closed_loop.obj");
        let graph = graph_of(&mesh);
        let regions = regions_by(&graph, |_| Some(1));

        let out = extract(&mesh, &regions);
        let item = &out.evidence[&1];
        assert!(
            item.loop_count >= 1,
            "闭合环应检出至少 1 个环，实测 {}",
            item.loop_count
        );
    }

    /// CASE-027：属性 —— 20 组区域划分下邻接图无环、引用有效、度数受约束。
    ///
    /// 划分由**固定种子 LCG**（[`Lcg`]）生成（核心逻辑禁随机数；此处是测试夹具，确定性可复现）。
    #[test]
    fn test_case_027_region_adjacency_is_acyclic_for_20_partitions() {
        let mesh = load("closed_loop.obj");
        let graph = graph_of(&mesh);
        let mut lcg = Lcg(0x5EED_1234_ABCD_0001);
        let mut total_omitted = 0usize;

        for round in 0..20usize {
            let region_count = 3 + (round % 4);
            let count = u64::try_from(region_count).unwrap_or(u64::MAX);
            let mut regions: RegionSet = BTreeMap::new();
            for id in graph.nodes.keys() {
                let pick = lcg.next() % count;
                regions.entry(pick + 1).or_default().push(*id);
            }

            let out = extract(&mesh, &regions);
            let adjacency = &out.adjacency;

            // 节点集合 = 区域集合
            let expected_nodes: BTreeSet<RegionId> = regions.keys().copied().collect();
            assert_eq!(adjacency.nodes, expected_nodes, "round {round}");

            // 无环（生成森林）
            assert!(
                adjacency.is_forest(),
                "round {round} 的 CONNECTS 边必须无环"
            );

            // 引用有效 + 度数约束
            for edge in &adjacency.edges {
                assert!(expected_nodes.contains(&edge.source), "round {round}");
                assert!(expected_nodes.contains(&edge.target), "round {round}");
                assert_ne!(edge.source, edge.target, "round {round} 不得自环");
            }
            for region_id in &expected_nodes {
                let forest_degree = adjacency.neighbors(*region_id).len();
                let raw_degree = adjacency.raw_neighbor_ids(*region_id).len();
                assert!(
                    forest_degree <= raw_degree,
                    "round {round} 区域 {region_id} 的森林度 {forest_degree} 不得超过原始度 {raw_degree}"
                );
                let raw = adjacency.raw_neighbor_ids(*region_id);
                assert!(
                    out.evidence[region_id].geodesic_adjacency == raw,
                    "round {round} 区域 {region_id} 的 geodesic_adjacency 必须等于原始邻接"
                );
            }

            // 记账：被去环丢弃的边数 = 原始邻接对数 − 森林边数
            let raw_pairs = adjacency
                .raw_neighbors
                .values()
                .map(BTreeSet::len)
                .sum::<usize>()
                / 2;
            assert_eq!(
                adjacency.omitted_cycle_edges,
                raw_pairs - adjacency.edges.len(),
                "round {round} 的去环记账必须自洽"
            );
            total_omitted += adjacency.omitted_cycle_edges;
        }

        assert!(
            total_omitted > 0,
            "20 组划分中必须至少出现一次真实环边被丢弃，否则本属性测试是空转"
        );
    }

    /// CASE-028：开放网格存在边界 ⇒ `boundary_flag = true`。
    #[test]
    fn test_case_028_open_mesh_marks_boundary() {
        let mesh = load("open_mesh.obj");
        let graph = graph_of(&mesh);
        let regions = regions_by(&graph, |_| Some(1));

        let out = extract(&mesh, &regions);
        assert!(out.evidence[&1].boundary_flag, "开放网格必须检出边界");
    }

    /// CASE-029：闭合网格无边界 ⇒ 所有区域 `boundary_flag = false`。
    #[test]
    fn test_case_029_closed_sphere_has_no_boundary() {
        let mesh = load("closed_sphere.obj");
        let graph = graph_of(&mesh);
        let regions = regions_by(&graph, |p| if p.z >= 0.0 { Some(1) } else { Some(2) });
        assert_eq!(regions.len(), 2);

        let out = extract(&mesh, &regions);
        for (region_id, item) in &out.evidence {
            assert!(!item.boundary_flag, "闭合网格区域 {region_id} 不得检出边界");
        }
    }

    /// CASE-030：区域内部分析失败 ⇒ 该区域 `evidence_incomplete = true`，其余照常。
    #[test]
    fn test_case_030_branch_detection_failure_marks_region_incomplete() {
        let mesh = load("branch_detection_fail.obj");
        let graph = graph_of(&mesh);
        let regions = regions_by(&graph, |p| if p.x > 3.0 { Some(2) } else { Some(1) });
        assert_eq!(regions.len(), 2, "孤立顶点必须自成一个区域");

        let out = extract(&mesh, &regions);
        let stray = &out.evidence[&2];
        assert!(stray.evidence_incomplete, "无三角形的区域必须标记为不完整");
        assert_eq!(stray.branch_count, 0);
        assert_eq!(stray.loop_count, 0);
        assert!((stray.bottleneck_score - 0.0).abs() < f32::EPSILON);

        let body = &out.evidence[&1];
        assert!(!body.evidence_incomplete, "其余区域必须正常产出");
        assert!(!body.boundary_flag, "正二十面体是闭合网格");

        // 邻接图其余部分正常
        assert_eq!(out.adjacency.nodes, BTreeSet::from([1, 2]));
        assert!(out.adjacency.is_forest());
    }

    /// 补充：区域引用了拓扑图中不存在的节点 ⇒ 该区域不完整，且**不**让整体失败。
    #[test]
    fn test_region_with_unknown_node_is_marked_incomplete() {
        let mesh = load("closed_sphere.obj");
        let graph = graph_of(&mesh);
        let mut regions = regions_by(&graph, |_| Some(1));
        regions.insert(2, vec![u32::MAX]);

        let out = extract(&mesh, &regions);
        assert!(out.evidence[&2].evidence_incomplete);
        assert!(!out.evidence[&1].evidence_incomplete);
    }

    /// 补充：同一输入两次抽取结果完全一致（确定性）。
    #[test]
    fn test_extraction_is_deterministic() {
        let mesh = load("y_branch.obj");
        let graph = graph_of(&mesh);
        let regions = regions_by(&graph, |_| Some(1));

        let first = extract(&mesh, &regions);
        let second = extract(&mesh, &regions);
        assert_eq!(first, second);
    }
}
