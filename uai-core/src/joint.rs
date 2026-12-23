//! # Joint 模块
//!
//! 依 [`UAI-Logic-Design` §4.10] 实现关节假设生成，并提供
//! §4.10 依赖的**中轴结构**抽取（`MedialStructureExtractor`）。
//!
//! 覆盖 `UAI-UT-001` 的 CASE-017（此前为 `#[ignore]` 占位，现为实断言）。
//!
//! ## 关节性联合证据（`UAI-FR-TOP-006`）
//!
//! `UAI-FR-TOP-006`（MUST，★强约束）：**禁止**把 Topological Bottleneck
//! 直接判定为 Joint —— 瓶颈须与其它证据（Motion / Physics / Grammar）联合判断。
//! `UAI-DD-ALG-001` §7.1 进一步规定：瓶颈函数**只产出证据分数**，
//! 是否判定为 Joint 由 `GrammarRuleEngine` 综合判断，**不在瓶颈函数内做二值判定**。
//!
//! 本模块据此把关节候选的置信度定义为**两个独立证据的联合判定**：
//!
//! | 证据 | 来源 | 含义 |
//! |---|---|---|
//! | 瓶颈证据 `bottleneck_score` | `UAI-Logic-Design` §4.5 | 拓扑上的"窄颈"（度数 ＋ 曲率 ＋ 局部收缩） |
//! | 关节性证据 `articulation_score` | 本模块 | 几何上的"折痕"（相邻面法向的**最大夹角**） |
//!
//! **关节性证据为 0 ⇒ 联合置信度恒为 0**：瓶颈再高也不能单独把节点判成关节。
//! 这正是"哑铃形单一刚体"（高瓶颈、非关节）与"铰接双段结构"（高瓶颈、真实关节）
//! 能被区分开的**唯一**依据（`UAI-POC-EXIT-002` / `AC-02`）。
//!
//! 关节性证据取**折角**（[`crate::topology::GraphNode::crease_angle`]）而非
//! 邻域方向分布类度量：后者在**光滑曲面**上被噪声主导（实测 UV 球极点的
//! 邻域方向夹角达 77°，与真实折角无法区分），而折角是**角度量纲**、
//! 不随网格尺度变化，且在"直颈 vs 折痕"上给出可判别的分离：
//! 实测哑铃细颈的最大折角为 49.6°、铰接处为 90°（见 [`CREASE_FLOOR_ANGLE`]）。
//!
//! ## 关节轴的局部化（`UAI-Logic-Design` §4.11）
//!
//! 关节轴取**候选节点 2-环邻域的 PCA 第一主方向**（§4.11 的
//! `infer_axis`：邻域 `radius=2` → 去均值 → SVD → 第一主成分），
//! **不再**使用全局主轴 —— 全局主轴对"多关节 / 局部转向"结构无意义。
//!
//! [`UAI-Logic-Design` §4.10]: ../../docs/03-detailed-design/UAI-Logic-Design.md

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::mesh::Vec3;
use crate::numeric::count_to_f32;
use crate::topology::{self, EdgeKind, MedialSummary, NodeId, TopologyGraph};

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

// ============================================================
// 关节性联合证据（`UAI-FR-TOP-006`）
// ============================================================

/// §4.5 的瓶颈检测伪代码给出的**最小度数**（`min_degree = 4`）
///
/// §4.5 预设 `TopologyGraph` 是**骨架/中轴图**：那里的 `degree` 是"分支数"，
/// 4 意味着"至少 4 条分支在此汇合"。
///
/// 本实现的 `TopologyGraph` 是**表面网格图**（`UAI-Logic-Design` §4.3 的
/// 顶点合并 + 三角化边），那里的 `degree` 是**表面价数**：
/// 充分三角化的闭合网格价数 ≈ 6，而**四边形面片网格（立方体等）价数 = 3**。
/// 直接套用绝对值 4 会把整类资产（立方体等棱柱）**整体排除**：
/// 实测立方体的 8 个角点价数全为 3 ⇒ 候选集为空 ⇒ rig 无关节。
///
/// ⇒ 本实现取**自适应下限** [`min_joint_degree`]：
/// `min(4, 图的中位结构度数)`。充分三角化的网格上它**恰好等于 4**（与 §4.5 一致），
/// 低价数网格上退化为该图自身的价数，使角点不被误杀。
pub const SPEC_MIN_JOINT_DEGREE: u32 = 4;

/// 关节候选的**最小局部曲率**（弧度，`UAI-Logic-Design` §4.5 的
/// `curvature_threshold = 0.5`）
///
/// §4.5 的伪代码把该阈值写成**固定值**。本实现保留该固定值，并注意：
/// 本仓库的节点曲率是**平均曲率幅值**（量纲 1/长度），故该阈值隐含
/// "网格已被归一化到单位尺度"的假设 —— 该假设与 §4.5 允许的
/// 「`PoC` 用已知反例集验证」一并登记在案。
pub const MIN_JOINT_CURVATURE: f32 = 0.5;

/// 关节性证据（**折角**）的**下门槛**（弧度，60°）
///
/// 折角低于该值 ⇒ 不是关节性折痕，关节性证据恒为 0。
pub const CREASE_FLOOR_ANGLE: f32 = std::f32::consts::FRAC_PI_3;

/// 关节性证据（**折角**）的**上门槛**（弧度，90°）
///
/// 折角达到该值 ⇒ 关节性证据饱和为 1.0（直角折痕 = 典型铰接/棱边）。
pub const CREASE_CEIL_ANGLE: f32 = std::f32::consts::FRAC_PI_2;

/// 关节性联合证据（`UAI-FR-TOP-006`）
///
/// **强约束**：本结构**不得**出现 `is_joint` / `joint_type` 字段
/// （与 [`crate::topology_features::TopologyEvidence`] 同口径：
/// 瓶颈只产出连续证据分数，关节判定不在证据结构内完成）。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct JointEvidence {
    /// 拓扑瓶颈证据（`UAI-Logic-Design` §4.5：`0.4·度数 + 0.4·曲率 + 0.2·位置`）
    pub bottleneck_score: f32,
    /// 关节性几何证据（**折角**，`[0, 1]`）
    pub articulation_score: f32,
    /// 联合置信度（`[0, 1]`）
    pub confidence: f32,
}

/// 关节假设
///
/// 不变量: `axis` 是**单位向量** (`‖axis‖ ≈ 1`)。
///
/// 轴由 [`infer_joint_candidates`] 按 `UAI-Logic-Design` §4.11 的
/// **局部** PCA 求得：取候选节点 2-环邻域、整体去均值后，第一主成分方向
/// （nalgebra `SymmetricEigen` 的特征向量，按构造已归一化）。
/// 邻域退化（点数不足 3）时退化为全局主轴，最后才退化为 `Vec3::z()`。
///
/// 活动范围不在本类型内 —— 关节类型与缺省活动范围分别由
/// [`crate::rig_types::JointType`] 与 [`crate::rig::RangeOfMotion`] 给出。
///
/// **可序列化**（2026-12-23 第 28 轮）：`AC-03` 要求「每个 Joint Candidate
/// 携带 confidence / evidence / alternative」，而在此之前
/// `JointHypothesis` **只**作为管线内局部变量存在
/// （`PipelineOutput` 无该字段）⇒ 联合置信度与联合证据
/// 在**任何输出面**都不可见。本轮把它接入
/// [`crate::pipeline::PipelineOutput`] 与
/// [`crate::api::StatusResponse`]，故需 `Serialize` / `Deserialize`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JointHypothesis {
    /// 关节 ID
    pub id: u64,
    /// 关节位置
    pub position: Vec3,
    /// 关节轴方向
    pub axis: Vec3,
    /// 自由度
    pub dof: u32,
    /// 置信度（**联合置信度**，见 [`JointEvidence`]）
    pub confidence: f32,
    /// 关节性联合证据（可追溯：`UAI-FR-TOP-006` 的联合判据依据）
    pub evidence: JointEvidence,
}

/// 关节候选（**非 LLM 启发式路径**）
///
/// 依据 `UAI-Logic-Design` §4.5 的瓶颈启发式（度数下限 ＋ 局部曲率高）
/// 与 §4.11 的局部轴推断，并按 `UAI-FR-TOP-006` 追加**关节性联合证据**：
/// 瓶颈只作为**证据分数**，最终置信度由瓶颈证据与关节性证据**联合**决定。
///
/// **候选筛选 = 三项合取**（任一不满足即不是关节候选）：
/// ① 度数 ≥ [`min_joint_degree`]（§4.5 的 `min_degree`，按图自适应）；
/// ② 局部曲率 ≥ `min_curvature`（§4.5 的 `curvature_threshold`）；
/// ③ **折角 ≥ [`CREASE_FLOOR_ANGLE`]** —— 关节性证据必须非零，
///    否则「高瓶颈但非关节」的反例会与真实关节拿到同样的分数
///    （`UAI-FR-TOP-006` 的核心约束）。
///
/// `UAI-MOCK-001` 的 LLM 增强路径（§4.10 的 DSL 解析）依赖尚不存在的 DSL
/// 编译器（`UAI-BD-FUNC-006`），故本函数**明确不含** LLM 环节。
pub fn infer_joint_candidates(graph: &TopologyGraph, min_curvature: f32) -> Vec<JointHypothesis> {
    let context = JointContext::build(graph);
    let global_axis =
        topology::principal_axes(&graph.nodes.values().map(|n| n.position).collect::<Vec<_>>())
            .map_or(Vec3::z(), |p| p.directions[0]);
    let min_degree = min_joint_degree(graph);

    let mut out: Vec<JointHypothesis> = Vec::new();
    for node in graph.nodes.values() {
        let curvature = node.curvature.unwrap_or(0.0);
        if curvature < min_curvature {
            continue;
        }
        // `UAI-Logic-Design` §4.5 的 `min_degree`（按图自适应，见 [`min_joint_degree`]）
        if node.degree < min_degree {
            continue;
        }
        let evidence = context.evidence_of(graph, node.id);
        // 关节性证据为 0 ⇒ 不是关节候选（瓶颈再高也不行）
        if evidence.articulation_score <= 0.0 {
            continue;
        }
        let axis = context
            .local_axis
            .get(&node.id)
            .copied()
            .unwrap_or(global_axis);
        out.push(JointHypothesis {
            id: u64::from(node.id),
            position: node.position,
            axis,
            dof: 1,
            confidence: evidence.confidence,
            evidence,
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

/// 关节候选的**最小结构度数**（§4.5 `min_degree` 的自适应口径）
///
/// 取 `min(4, 图的中位结构度数)`：
/// - 充分三角化的闭合网格（中位价数 6）⇒ 4，与 §4.5 的字面取值**一致**；
/// - 四边形面片网格（立方体等，中位价数 3）⇒ 3，角点不被整体误杀。
///
/// 见 [`SPEC_MIN_JOINT_DEGREE`] 的偏离说明。
pub fn min_joint_degree(graph: &TopologyGraph) -> u32 {
    let mut degrees: Vec<u32> = graph.nodes.values().map(|n| n.degree).collect();
    if degrees.is_empty() {
        return SPEC_MIN_JOINT_DEGREE;
    }
    degrees.sort_unstable();
    let median = degrees[degrees.len() / 2];
    SPEC_MIN_JOINT_DEGREE.min(median.max(1))
}

/// 与某节点邻接的节点（供关节邻域查询）
pub fn neighborhood(graph: &TopologyGraph, id: NodeId) -> Vec<NodeId> {
    graph.neighbors(id)
}

// ============================================================
// 关节性联合证据：内部实现
// ============================================================

/// 关节性联合证据的**一次性预计算上下文**
///
/// 逐节点重复扫描全图会让复杂度退化到 `O(V·E)`；这里把与候选无关的部分
/// （结构邻接、局部回转半径、局部轴）一次算完。
struct JointContext {
    /// 结构邻接（**排除**三角化共面缝，与 `degree` 同口径）
    #[allow(dead_code)]
    adjacency: BTreeMap<NodeId, Vec<NodeId>>,
    /// 局部轴（2-环邻域 PCA 第一主方向）
    local_axis: BTreeMap<NodeId, Vec3>,
    /// 局部收缩率（`[0, 1]`，相对全图中位回转半径）
    contraction: BTreeMap<NodeId, f32>,
}

impl JointContext {
    /// 预计算全部上下文
    fn build(graph: &TopologyGraph) -> Self {
        let adjacency = structural_adjacency(graph);

        // 局部回转半径 → 局部收缩率（相对全图中位数）
        let mut radius: BTreeMap<NodeId, f32> = BTreeMap::new();
        for id in graph.nodes.keys() {
            radius.insert(*id, neighborhood_radius_of_gyration(graph, &adjacency, *id));
        }
        let median = median_value(&radius);
        let contraction = radius
            .into_iter()
            .map(|(id, r)| {
                let value = if median > f32::EPSILON {
                    (1.0 - r / median).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                (id, value)
            })
            .collect();

        // 局部轴（2-环邻域 PCA 第一主方向）
        let mut local_axis: BTreeMap<NodeId, Vec3> = BTreeMap::new();
        for id in graph.nodes.keys() {
            let center = graph.nodes[id].position;
            let ring = two_ring(&adjacency, *id);
            let offsets: Vec<Vec3> = ring
                .iter()
                .filter_map(|n| graph.nodes.get(n).map(|node| node.position - center))
                .collect();
            match topology::principal_axes(&offsets) {
                Some(axes) => {
                    local_axis.insert(*id, axes.directions[0]);
                }
                None => {
                    local_axis.insert(*id, Vec3::z());
                }
            }
        }

        Self {
            adjacency,
            local_axis,
            contraction,
        }
    }

    /// 某节点的联合证据
    fn evidence_of(&self, graph: &TopologyGraph, id: NodeId) -> JointEvidence {
        let Some(node) = graph.nodes.get(&id) else {
            return JointEvidence {
                bottleneck_score: 0.0,
                articulation_score: 0.0,
                confidence: 0.0,
            };
        };
        let curvature = node.curvature.unwrap_or(0.0);
        let contraction = self.contraction.get(&id).copied().unwrap_or(0.0);
        let bottleneck_score = bottleneck_evidence(node.degree, curvature, contraction);

        // 关节性证据 = **折角**（局部锐边 / 折痕）
        //
        // 折角取自 `TopologyGraph` 的 `crease_angle`（相邻面法向的最大夹角）：
        // - 直管 / 球面 / 哑铃的细颈：相邻面法向连续 ⇒ 折角 ≈ 0 ⇒ 关节性证据 = 0
        //   （"这里窄"≠"这里是关节"）
        // - 铰接处 / 棱边：相邻面法向突变 ⇒ 折角大 ⇒ 关节性证据饱和
        let articulation_score = crease_score(node.crease_angle.unwrap_or(0.0));

        JointEvidence {
            bottleneck_score,
            articulation_score,
            confidence: joint_confidence(bottleneck_score, articulation_score),
        }
    }
}

/// 关节性证据（**折角**，`[0, 1]`）
///
/// 口径：`clamp((折角 − 60°) / (90° − 60°), 0, 1)`。
///
/// - 折角 < 60°：平滑曲面（球 / 柱 / 哑铃细颈）⇒ 证据 0
/// - 折角 ≥ 90°：直角折痕（铰接 / 棱边）⇒ 证据 1.0
///
/// 门槛 60° / 90° 的依据见 [`CREASE_FLOOR_ANGLE`] / [`CREASE_CEIL_ANGLE`]；
/// 折角是**角度**（无量纲），不随网格尺度变化。
pub fn crease_score(crease_angle: f32) -> f32 {
    let angle = crease_angle.clamp(0.0, std::f32::consts::PI);
    ((angle - CREASE_FLOOR_ANGLE) / (CREASE_CEIL_ANGLE - CREASE_FLOOR_ANGLE)).clamp(0.0, 1.0)
}

/// 拓扑瓶颈证据（`UAI-Logic-Design` §4.5）
///
/// 口径：`0.4·normalize(degree, 0, 20) + 0.4·normalize(curvature, 0, 1) + 0.2·位置`。
///
/// **位置分量的定义（自行定义，登记为偏离）**：§4.5 的伪代码引用了
/// `compute_position_score(node, graph)` 但**未给出定义**。本实现取
/// **局部收缩率** —— 节点邻域回转半径相对全图中位回转半径的收缩程度：
/// 窄颈处邻域尺度显著小于整体 ⇒ 收缩率高；球面 / 直管处各向同性 ⇒ 收缩率 ≈ 0。
pub fn bottleneck_evidence(degree: u32, curvature: f32, contraction: f32) -> f32 {
    let d = (f32::from(u16::try_from(degree).unwrap_or(u16::MAX)) / 20.0).clamp(0.0, 1.0);
    let c = curvature.clamp(0.0, 1.0);
    0.4 * d + 0.4 * c + 0.2 * contraction.clamp(0.0, 1.0)
}

/// 联合置信度（`UAI-FR-TOP-006` 的联合判据）
///
/// ```text
/// confidence = articulation × (0.5 + 0.5 × bottleneck)
/// ```
///
/// - **关节性证据为 0 ⇒ 置信度恒为 0**：瓶颈**不能单独**判定关节
///   （`UAI-FR-TOP-006` 的核心约束）。
/// - 瓶颈证据**调制**关节性证据的强度：同样的折角，处在窄颈上比处在
///   均质表面上更可信。
pub fn joint_confidence(bottleneck_score: f32, articulation_score: f32) -> f32 {
    let articulation = articulation_score.clamp(0.0, 1.0);
    let bottleneck = bottleneck_score.clamp(0.0, 1.0);
    articulation * (0.5 + 0.5 * bottleneck)
}

/// 结构邻接表（**排除**三角化共面缝，与 `degree` 同口径）
fn structural_adjacency(graph: &TopologyGraph) -> BTreeMap<NodeId, Vec<NodeId>> {
    let mut adjacency: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
    for id in graph.nodes.keys() {
        adjacency.insert(*id, Vec::new());
    }
    for edge in graph.edges.values() {
        if edge.kind == EdgeKind::Coplanar {
            continue;
        }
        adjacency.entry(edge.source).or_default().push(edge.target);
        adjacency.entry(edge.target).or_default().push(edge.source);
    }
    for list in adjacency.values_mut() {
        list.sort_unstable();
        list.dedup();
    }
    adjacency
}

/// 2-环邻域（不含中心节点，升序）
fn two_ring(adjacency: &BTreeMap<NodeId, Vec<NodeId>>, id: NodeId) -> Vec<NodeId> {
    let mut ring: BTreeSet<NodeId> = BTreeSet::new();
    let Some(neighbors) = adjacency.get(&id) else {
        return Vec::new();
    };
    for neighbor in neighbors {
        ring.insert(*neighbor);
        if let Some(second) = adjacency.get(neighbor) {
            for node in second {
                if *node != id {
                    ring.insert(*node);
                }
            }
        }
    }
    ring.remove(&id);
    ring.into_iter().collect()
}

/// 邻域回转半径（相对中心节点）
fn neighborhood_radius_of_gyration(
    graph: &TopologyGraph,
    adjacency: &BTreeMap<NodeId, Vec<NodeId>>,
    id: NodeId,
) -> f32 {
    let Some(neighbors) = adjacency.get(&id) else {
        return 0.0;
    };
    if neighbors.is_empty() {
        return 0.0;
    }
    let Some(center) = graph.nodes.get(&id) else {
        return 0.0;
    };
    let mut sum = 0.0f32;
    for neighbor in neighbors {
        if let Some(node) = graph.nodes.get(neighbor) {
            sum += (node.position - center.position).norm_squared();
        }
    }
    (sum / count_to_f32(neighbors.len())).sqrt()
}

/// 中位数（`BTreeMap` 的值序列；空集合返回 0.0）
fn median_value(values: &BTreeMap<NodeId, f32>) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted: Vec<f32> = values.values().copied().collect();
    sorted.sort_by(f32::total_cmp);
    let middle = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        f32::midpoint(sorted[middle - 1], sorted[middle])
    } else {
        sorted[middle]
    }
}

/// 模块实现状态标记
///
/// 业务实现落地时**必须**同步更新本常量与
/// [`test_module_joint_status_marker`] 中的期望值——两处不一致即测试失败。
pub(crate) const MODULE_STATUS: &str =
    "implemented: 中轴结构抽取与关节候选已实装 (CASE 017); 关节性联合证据 (UAI-FR-TOP-006)";

#[cfg(test)]
mod tests {
    // 测试里对 f32 用**精确**比较是刻意的, 不是疏漏:
    // ① 确定性断言 (D-43) 要的就是"同输入字节级同输出", 用容差反而看不出漂移;
    // ② 排序键 (置信度, id) 的比较必须复现实现里 `partial_cmp` 的语义 ——
    //    换成容差会把真正的排序漂移吸收掉;
    // ③ 候选集合的数量 / id 集合的正确值就是精确值, 容差无从表达。
    // 只在测试作用域内关闭, lib 代码仍受 float_cmp 约束。
    #![allow(clippy::float_cmp)]
    use super::*;
    use crate::mesh::{Mesh, Triangle};
    use crate::numeric::count_to_f32;
    use crate::topology::{EdgeId, GraphEdge, GraphNode};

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

    /// 立方体网格：8 顶点 / 6 四边形面（各拆 2 三角形）
    ///
    /// 立方体同时覆盖两种关键情形：
    /// - **角点价数 3**（低价数网格）：`min_joint_degree` 必须**自适应**，
    ///   否则整类资产会被 §4.5 的绝对值 4 排除；
    /// - **棱上二面角 90°**（锐边）：折角判据必须能把它们识别为关节候选。
    ///
    /// 绕序保证外向法向一致（否则二面角会读成 180° 而非 90°）。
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
        let quads = [
            [0usize, 3, 2, 1], // 底面（法向 -z）
            [4, 5, 6, 7],      // 顶面（法向 +z）
            [0, 1, 5, 4],      // -y
            [1, 2, 6, 5],      // +x
            [2, 3, 7, 6],      // +y
            [3, 0, 4, 7],      // -x
        ];
        let mut triangles = Vec::new();
        for q in quads {
            triangles.push(Triangle::new(v[q[0]], v[q[1]], v[q[2]]));
            triangles.push(Triangle::new(v[q[0]], v[q[2]], v[q[3]]));
        }
        Mesh::new(v.to_vec(), triangles).expect("cube mesh")
    }

    /// 关节候选：曲率高的节点才成为候选
    #[test]
    fn test_joint_candidates_require_high_curvature() {
        let mesh = cube_mesh();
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

    /// 关节候选：阈值必须**真的**过滤节点，且输出顺序确定
    ///
    /// `test_joint_candidates_require_high_curvature` 只查了"宽松集合不小于
    /// 严格集合"（`>=`）。而曲率是**二面角均值（弧度）**，上界 π —— 阈值
    /// 10.0 恒得到空集，那条断言因而恒真，**没有**验证函数名承诺的语义。
    ///
    /// 本用例改用图上**真实**的曲率分布（均值 / 最大值）作阈值，断言：
    /// ① 候选集合**恰好**等于"曲率 >= 阈值 **且** 度数 >= 自适应下限
    ///    **且** 折角 >= [`CREASE_FLOOR_ANGLE`]"的节点集合（不是"至少"）——
    ///    度数门槛来自 `UAI-Logic-Design` §4.5 的 `min_degree`（本实现按图自适应，
    ///    见 [`min_joint_degree`]），折角门槛来自 `UAI-FR-TOP-006` 的联合判据；
    /// ② 阈值高于最大曲率时集合为空（证明过滤器真的在过滤）；
    /// ③ 输出按 (置信度降序, id 升序) 排序 —— 同分时靠 id 兜底，这是
    ///    D-43 确定性要求的一部分；
    /// ④ 每个候选的轴是**局部** 2-环邻域 PCA 第一主方向（`UAI-Logic-Design`
    ///    §4.11），且该轴是单位向量；
    /// ⑤ 同输入两次调用 ⇒ 逐位相同的输出（D-43）。
    #[test]
    fn test_joint_candidates_filter_by_curvature_and_are_deterministic() {
        let mesh = cube_mesh();
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");

        let curvature_by_id: std::collections::BTreeMap<u64, f32> = graph
            .nodes
            .values()
            .map(|n| (u64::from(n.id), n.curvature.unwrap_or(0.0)))
            .collect();
        let stats = crate::topology::curvature_stats(&graph);
        let degree_floor = min_joint_degree(&graph);

        // 曲率由 `acos` 与均值得到, 必为有限值。若出现 NaN, 下面"恰好相等"
        // 的断言会因 NaN 的比较语义而失真, 故先显式排除该情形。
        assert!(
            curvature_by_id.values().all(|c| c.is_finite()),
            "curvature must be finite for the threshold filter to be well-defined"
        );

        // ① 候选集合必须恰好等于"曲率 >= 阈值 且 度数 >= 下限 且 折角 >= 门槛"的节点集合
        let candidates_for = |threshold: f32| -> Vec<JointHypothesis> {
            let candidates = infer_joint_candidates(&graph, threshold);
            let expected: Vec<u64> = curvature_by_id
                .iter()
                .filter(|(id, c)| {
                    let node = &graph.nodes[&u32::try_from(**id).unwrap_or(u32::MAX)];
                    **c >= threshold
                        && node.degree >= degree_floor
                        && node.crease_angle.unwrap_or(0.0) >= CREASE_FLOOR_ANGLE
                })
                .map(|(id, _)| *id)
                .collect();
            assert_eq!(
                candidates.len(),
                expected.len(),
                "threshold {threshold}: candidate count must match the curvature + degree + crease filter"
            );
            for cand in &candidates {
                let cand_id = cand.id;
                let curvature = curvature_by_id
                    .get(&cand_id)
                    .expect("candidate id must come from a topology node");
                assert!(
                    *curvature >= threshold,
                    "threshold {threshold}: candidate {cand_id} has curvature {curvature}"
                );
                let node = &graph.nodes[&u32::try_from(cand_id).unwrap_or(u32::MAX)];
                assert!(
                    node.degree >= degree_floor,
                    "threshold {threshold}: candidate {cand_id} violates the degree floor"
                );
                assert!(
                    node.crease_angle.unwrap_or(0.0) >= CREASE_FLOOR_ANGLE,
                    "threshold {threshold}: candidate {cand_id} violates the crease floor"
                );
            }
            candidates
        };

        // 阈值 = 平均 / 最大曲率 ⇒ 非空子集（最大曲率的节点必然入选）
        let by_mean = candidates_for(stats.mean);
        assert!(
            !by_mean.is_empty(),
            "the max-curvature node must pass the mean threshold"
        );
        let by_max = candidates_for(stats.max);
        assert!(
            !by_max.is_empty(),
            "the max-curvature node must pass its own threshold"
        );

        // ② 阈值高于最大曲率 ⇒ 空集（过滤器真的在过滤）
        assert!(
            candidates_for(stats.max + 1.0).is_empty(),
            "a threshold above the maximum curvature must admit no node"
        );

        // ③ 排序： (置信度降序, id 升序)
        for pair in by_mean.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            assert!(
                a.confidence > b.confidence || (a.confidence == b.confidence && a.id < b.id),
                "candidates must be sorted by (confidence desc, id asc): {} then {}",
                a.id,
                b.id
            );
        }

        // ④ 关节轴取**局部** 2-环邻域 PCA 第一主方向（`UAI-Logic-Design` §4.11）
        let adjacency = structural_adjacency(&graph);
        for cand in &by_mean {
            assert!(
                (cand.axis.norm() - 1.0).abs() < 1e-3,
                "joint axis must be a unit vector, got norm {}",
                cand.axis.norm()
            );
            let node_id = u32::try_from(cand.id).unwrap_or(u32::MAX);
            let ring = two_ring(&adjacency, node_id);
            let center = graph.nodes[&node_id].position;
            let offsets: Vec<Vec3> = ring
                .iter()
                .filter_map(|n| graph.nodes.get(n).map(|node| node.position - center))
                .collect();
            if let Some(expected) = crate::topology::principal_axes(&offsets) {
                assert_eq!(
                    cand.axis, expected.directions[0],
                    "joint axis must be the local 2-ring PCA first direction"
                );
            }
        }

        // ⑤ 确定性：同输入 **同阈值** ⇒ 逐位相同的输出（D-43）
        //
        // **阈值必须相同**：候选集随阈值变化，用不同阈值比较长度比较的是
        // 两个**不同的集合**（旧版此处用 0.0 对比均值阈值，在管状网格上
        // 因曲率恰好均匀而"碰巧"相等 ⇒ 断言其实没在测确定性）。
        let again = infer_joint_candidates(&graph, stats.mean);
        assert_eq!(by_mean.len(), again.len());
        for (a, b) in by_mean.iter().zip(again.iter()) {
            assert_eq!(a.id, b.id);
            assert_eq!(a.confidence, b.confidence);
            assert_eq!(a.position, b.position);
            assert_eq!(a.axis, b.axis);
        }
    }

    /// `UAI-Logic-Design` §4.5：度数下限必须**自适应**，
    /// 且候选必须满足该下限
    ///
    /// §4.5 的 `min_degree = 4` 预设 `TopologyGraph` 是**骨架图**（degree = 分支数）。
    /// 本实现的图是**表面网格图**（degree = 表面价数）：
    /// - **渐缩**管（环面为非平面四边形）：三角化对角线是**结构边**
    ///   ⇒ 中位价数 6 ⇒ 下限取 4（**与 §4.5 一致**）；
    /// - 立方体（四边形面片、对角线是**共面缝**）：中位价数 3 ⇒ 下限取 3，
    ///   8 个角点**必须**仍能成为候选（否则整类棱柱资产会失去全部关节）。
    ///
    /// **已知夹具怪癖**：`tube_mesh` 的四边形是**平面**的 ⇒ 三角化对角线被
    /// 判为共面缝 ⇒ 其结构价数只有 2（环边成了边界边）。本用例因此另建
    /// 渐缩管，而不是复用它。
    #[test]
    fn test_joint_candidates_exclude_nodes_below_degree_floor() {
        // 立方体（四边形面片、对角线是**共面缝**）：中位价数 3 ⇒ 下限 3，
        // 8 个角点**必须**仍能成为候选（否则整类棱柱资产会失去全部关节）。
        let cube = cube_mesh();
        let cube_graph = crate::topology::build_topology_graph(&cube, 1e-6).expect("graph");
        assert_eq!(
            min_joint_degree(&cube_graph),
            3,
            "a quad-based mesh must not be excluded by the spec degree floor"
        );
        let candidates = infer_joint_candidates(&cube_graph, 0.0);
        assert!(
            !candidates.is_empty(),
            "the cube corners are sharp edges and must stay joint candidates"
        );
        for cand in &candidates {
            let node_id = u32::try_from(cand.id).unwrap_or(u32::MAX);
            assert!(
                cube_graph.nodes[&node_id].degree >= min_joint_degree(&cube_graph),
                "candidate {} violates the adaptive degree floor",
                cand.id
            );
        }

        // **下限取到 §4.5 的字面值 4，且门槛真的能咬**：
        // 构造一张「多数节点价数 4、个别节点价数 2」的图，
        // 并给所有节点**同样**的高曲率与 90° 折角 ⇒ 唯一变量是价数。
        let (graph, low_degree_id) = synthetic_degree_graph();
        assert_eq!(
            min_joint_degree(&graph),
            SPEC_MIN_JOINT_DEGREE,
            "median degree 4 ⇒ the floor is the spec value"
        );
        let candidates = infer_joint_candidates(&graph, 0.0);
        assert!(
            candidates.iter().all(|c| c.id != u64::from(low_degree_id)),
            "the degree-2 node must be excluded by the degree floor"
        );
        assert!(
            candidates.iter().any(|c| c.id == 1),
            "a degree-4 node with the same crease must stay a candidate"
        );
    }

    /// 构造「多数节点价数 4、个别节点价数 2」的合成拓扑图
    ///
    /// 所有节点给**同样的**高曲率与 90° 折角 ⇒ 候选与否的**唯一变量**是价数。
    /// 返回 `(图, 低价数节点的 id)`。
    fn synthetic_degree_graph() -> (TopologyGraph, NodeId) {
        // 0: 价数 2（挂在 1、2 上）；1~8: 价数 4
        let edge_pairs: [(u32, u32); 17] = [
            (0, 1),
            (0, 2),
            (1, 3),
            (1, 4),
            (1, 5),
            (2, 3),
            (2, 6),
            (2, 7),
            (3, 4),
            (3, 8),
            (4, 5),
            (4, 6),
            (5, 7),
            (5, 8),
            (6, 7),
            (6, 8),
            (7, 8),
        ];
        let mut nodes: std::collections::BTreeMap<NodeId, GraphNode> =
            std::collections::BTreeMap::new();
        let mut edges: std::collections::BTreeMap<EdgeId, GraphEdge> =
            std::collections::BTreeMap::new();
        let mut adjacency: std::collections::BTreeMap<NodeId, std::collections::BTreeSet<NodeId>> =
            std::collections::BTreeMap::new();
        for id in 0..9u32 {
            nodes.insert(
                id,
                GraphNode {
                    id,
                    position: Vec3::new(
                        count_to_f32(usize::try_from(id).unwrap_or(usize::MAX)),
                        count_to_f32(usize::try_from(id).unwrap_or(usize::MAX)) * 0.5,
                        0.0,
                    ),
                    degree: 0,
                    normal: None,
                    curvature: Some(1.0),
                    crease_angle: Some(std::f32::consts::FRAC_PI_2),
                },
            );
            adjacency.insert(id, std::collections::BTreeSet::new());
        }
        for (index, (a, b)) in edge_pairs.iter().enumerate() {
            let id = u32::try_from(index).unwrap_or(u32::MAX);
            edges.insert(
                id,
                GraphEdge {
                    id,
                    source: *a,
                    target: *b,
                    weight: 1.0,
                    kind: EdgeKind::Manifold,
                },
            );
            adjacency.get_mut(a).expect("node").insert(*b);
            adjacency.get_mut(b).expect("node").insert(*a);
        }
        for (id, node) in &mut nodes {
            node.degree = u32::try_from(adjacency[id].len()).unwrap_or(u32::MAX);
        }
        (
            TopologyGraph {
                nodes,
                edges,
                adjacency,
            },
            0,
        )
    }

    /// `UAI-FR-TOP-006`：**光滑**曲面不得产出关节候选（折角门槛生效）
    ///
    /// 这是 EXIT-002 的最小缩影：光滑直管的**瓶颈证据很高**（曲率大），
    /// 但它不是关节 —— 折角为 0 ⇒ 关节性证据为 0 ⇒ 不进入候选集。
    #[test]
    fn test_smooth_tube_yields_no_joint_candidate() {
        let mesh = tube_mesh(10.0, 0.5);
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");
        // 曲率门槛放到最低：候选为空**只可能**由折角门槛造成
        let candidates = infer_joint_candidates(&graph, 0.0);
        assert!(
            candidates.is_empty(),
            "a smooth tube must not produce joint candidates, got {}",
            candidates.len()
        );
        // 前提核验：该网格确实存在高曲率节点（否则本用例会因"本来就没候选"而恒真）
        assert!(
            graph
                .nodes
                .values()
                .any(|n| n.curvature.unwrap_or(0.0) >= MIN_JOINT_CURVATURE),
            "the tube mesh must contain high-curvature nodes for this test to bite"
        );
    }

    /// 折角判据的映射关系（下门槛 / 上门槛 / 饱和）
    #[test]
    fn test_crease_score_is_monotone_and_saturates() {
        assert_eq!(
            crease_score(0.0),
            0.0,
            "a flat surface is not an articulation"
        );
        assert_eq!(
            crease_score(CREASE_FLOOR_ANGLE),
            0.0,
            "the floor angle maps to zero evidence"
        );
        assert_eq!(
            crease_score(CREASE_CEIL_ANGLE),
            1.0,
            "a right-angle crease saturates the evidence"
        );
        assert_eq!(crease_score(std::f32::consts::PI), 1.0);
        let mut previous = 0.0f32;
        for step in 0..=12 {
            let angle = std::f32::consts::PI * step as f32 / 12.0;
            let score = crease_score(angle);
            assert!(
                score >= previous,
                "crease score must be monotone: {angle} -> {score}"
            );
            previous = score;
        }
    }

    /// `UAI-FR-TOP-006`：瓶颈证据**不能单独**判定关节
    ///
    /// 联合置信度的定义是 `articulation × (0.5 + 0.5 × bottleneck)`，
    /// 因此关节性证据为 0 时置信度**恒为 0**，与瓶颈强度无关。
    #[test]
    fn test_joint_confidence_requires_articulation_evidence() {
        for bottleneck in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
            assert_eq!(
                joint_confidence(bottleneck, 0.0),
                0.0,
                "bottleneck {bottleneck} alone must never yield a joint confidence"
            );
            assert!(
                joint_confidence(bottleneck, 1.0) >= 0.5,
                "a full articulation must yield at least the floor 0.5"
            );
            assert!(joint_confidence(bottleneck, 1.0) <= 1.0);
        }
        // 单调性：瓶颈越强，同样折角的置信度越高
        assert!(joint_confidence(0.9, 0.8) > joint_confidence(0.1, 0.8));
        // 关节性证据越强，置信度越高
        assert!(joint_confidence(0.5, 0.9) > joint_confidence(0.5, 0.2));
    }

    /// 联合证据必须**如实携带**两个分量（可追溯，`UAI-FR-CONF-001`）
    #[test]
    fn test_joint_evidence_exposes_both_components() {
        let mesh = cube_mesh();
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");
        let candidates = infer_joint_candidates(&graph, 0.0);
        assert!(!candidates.is_empty());
        for cand in &candidates {
            assert!((0.0..=1.0).contains(&cand.evidence.bottleneck_score));
            assert!((0.0..=1.0).contains(&cand.evidence.articulation_score));
            assert!((0.0..=1.0).contains(&cand.evidence.confidence));
            assert_eq!(
                cand.evidence.confidence, cand.confidence,
                "the hypothesis confidence must be the joint confidence"
            );
            // 关节性证据为 0 ⇒ 置信度必为 0（联合判据的硬约束）
            if cand.evidence.articulation_score <= 0.0 {
                assert_eq!(cand.confidence, 0.0);
            }
            // 候选必须带**非零**关节性证据（折角门槛已在候选筛选阶段生效）
            assert!(
                cand.evidence.articulation_score > 0.0,
                "candidate {} must carry joint-ness evidence",
                cand.id
            );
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
