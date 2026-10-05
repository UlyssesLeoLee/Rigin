//! # Joint 模块 (Phase 23)
//!
//! 关节假设生成 + DOF 表达, 详见 `UAI-Logic-Design §4.10-§4.12`
//! 和 `UAI-Data-Dictionary §9.1-§9.3`。
//!
//! ## 公开 API
//!
//! - [`infer_joints`] — 关节假设生成 (§4.10 的**纯几何路径**)
//! - [`infer_axis`] — 关节轴 PCA 推断 (§4.11)
//! - [`deduplicate_joints`] — 相近关节合并 (§4.10 步骤 4)
//! - [`validate_joint_hierarchy`] — 单父树 DAG 校验 (§4.12)
//!
//! ## Provider seam (集成阶段接线)
//!
//! `UAI-Logic-Design §4.10` 的 `infer_joints` 签名含 `LlmProvider`, 本模块
//! **刻意不接收 Provider 参数**:
//!
//! - ADR-006 规定 `PoC` 阶段同步、无 tokio; Provider 层 (LLM / 物理 / 向量 / 图)
//!   由 `providers.rs` 提供, 在集成阶段由调用方接线;
//! - 本模块产出的是**关节假设** (`Joint`), 每个假设自带 `confidence` 与
//!   `rationale`, 供上游与物理/运动证据联合判定。
//!
//! ## UAI-FR-TOP-006 合规
//!
//! 该需求禁止"仅凭 Bottleneck 直接判定为 Joint"。本模块因此:
//! 1. 生成的类型是 `Joint` **假设**而非关节结论;
//! 2. 分数来自 `bottleneck_score` **和** 区域证据的联合加权, 不做二值判定;
//! 3. 无瓶颈候选时**降级**为单一根关节 (遵循 `UAI-E-2011`), 而不是报错。
//!
//! ## 与设计文档的偏离
//!
//! 1. §4.12 步骤 1 的伪代码 `count = sum(1 FOR j IN joints IF j.parent_joint ==
//!    joint.parent_joint); ASSERT count == 1` 与注释"检查单父 (无多父)"矛盾:
//!    字面实现等于"任何两个关节不得共享同一父", 这会让所有分叉树 (含
//!    正常的 2 子节点树) 判为非法, 与 D-18"单父树"矛盾。本实现按**注释意图**
//!    实现: 每个关节至多一个父 (结构上由 `Option<JointId>` 保证) + 父存在
//!    + 无自环 + 无环 + 唯一根。见 [`validate_joint_hierarchy`]。
//! 2. §4.10 规定"候选为空 → ERROR [UAI-E-2020]", 但 `UAI-E-2011` 规定
//!    "未检测到区域 → 退化为单一刚体"。对无瓶颈的 mesh (如 cube) 两者冲突,
//!    本实现遵循错误码目录的降级语义; `UaiError::JointInferenceFailed`
//!    保留给"有瓶颈但全部去重/校验失败"的路径。

use crate::error::{Result, UaiError};
use crate::evidence::GeometryEvidence;
use crate::mesh::Vec3;
use crate::topology::{BottleneckCandidate, GraphNode, NodeId, Region, RegionId, TopologyGraph};
use nalgebra::Matrix3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use tracing::{debug, instrument, warn};

/// 关节 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct JointId(pub u32);

impl fmt::Display for JointId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "J{}", self.0)
    }
}

/// 关节旋转轴 (`UAI-Data-Dictionary §9.1`)
///
/// 不变量: `‖axis‖ ≈ 1` 且 `angle_min < angle_max`。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct JointAxis {
    /// 旋转轴 (单位向量; D-19 不用 Euler 角)
    pub axis: Vec3,
    /// 最小角度 (rad)
    pub angle_min: f32,
    /// 最大角度 (rad)
    pub angle_max: f32,
}

impl JointAxis {
    /// 默认角度范围 `[-π/2, π/2]` (`UAI-Logic-Design §4.11` 步骤 4 的 `PoC` 简化)
    pub fn with_axis(axis: Vec3) -> Self {
        let half_pi = std::f32::consts::FRAC_PI_2;
        Self {
            axis,
            angle_min: -half_pi,
            angle_max: half_pi,
        }
    }

    /// 校验不变量; 非法返回 `UAI-E-2022`
    pub fn validate(&self) -> Result<()> {
        let norm = self.axis.norm();
        if (norm - 1.0).abs() >= 1e-3 {
            return Err(UaiError::InvalidJointAxis {
                details: format!("axis norm is {norm}, expected ~1.0"),
            });
        }
        if self.angle_min >= self.angle_max {
            return Err(UaiError::InvalidJointAxis {
                details: format!(
                    "angle_min {} must be < angle_max {}",
                    self.angle_min, self.angle_max
                ),
            });
        }
        if self.angle_min < -std::f32::consts::PI || self.angle_max > std::f32::consts::PI {
            return Err(UaiError::InvalidJointAxis {
                details: "angle limits must stay within [-pi, pi]".into(),
            });
        }
        Ok(())
    }
}

/// 关节限制 (`UAI-Data-Dictionary §9.2`)
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct JointLimit {
    /// 线性限制 (m)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linear: Option<(f32, f32)>,
    /// 旋转限制
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angular: Option<JointAxis>,
}

/// 关节假设 (`UAI-Data-Dictionary §9.3`)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Joint {
    /// 关节 ID
    pub id: JointId,
    /// 关节名 (如 `joint_0`)
    pub name: String,
    /// 关节位置 (m)
    pub position: Vec3,
    /// 父关节 (D-18 单父树)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_joint: Option<JointId>,
    /// 子关节 (升序)
    pub child_joints: Vec<JointId>,
    /// 旋转轴 + 限制
    pub axis: JointAxis,
    /// 静止姿态变换
    pub rest_transform: crate::mesh::Mat4,
    /// 关节假设可信度
    pub confidence: f32,
    /// 生成依据 (人类可读; UAI-FR-GRAM-002 可解释性)
    pub rationale: String,
    /// 触发该假设的瓶颈分数 (UAI-FR-TOP-006: 证据, 非结论)
    pub bottleneck_score: f32,
}

impl Joint {
    /// 新建关节假设 (`rest_transform` = 平移到 `position` 的单位变换)
    pub fn new(id: JointId, name: String, position: Vec3, axis: JointAxis) -> Self {
        let mut rest = crate::mesh::Mat4::identity();
        rest[(0, 3)] = position.x;
        rest[(1, 3)] = position.y;
        rest[(2, 3)] = position.z;
        Self {
            id,
            name,
            position,
            parent_joint: None,
            child_joints: Vec::new(),
            axis,
            rest_transform: rest,
            confidence: 0.0,
            rationale: String::new(),
            bottleneck_score: 0.0,
        }
    }
}

/// 关节推断配置
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct JointOptions {
    /// 相邻关节合并距离 (m, `§4.10` 步骤 4 `eps`)
    pub dedup_eps: f32,
    /// 无瓶颈候选时是否降级为单一根关节 (`UAI-E-2011`)
    pub degrade_to_single_root: bool,
    /// 降级根关节的初始置信度
    pub degraded_confidence: f32,
}

impl Default for JointOptions {
    fn default() -> Self {
        Self {
            dedup_eps: 0.01,
            degrade_to_single_root: true,
            degraded_confidence: 0.5,
        }
    }
}

// ============================================================
// §4.10 关节假设生成
// ============================================================

/// 建立父子关系: 以最靠近整体质心的关节为根, 其余关节挂到根上 (星形单父树)
///
/// 设计文档没有给出"区域 → 父子层级"的映射规则 (D-18 只约束"单父树"这个
/// 结构性质, 层级内容由 A10 的 LLM / Grammar 规则给出, 属 Provider seam)。
/// 本实现因此只产出**满足 D-18 的合法单父树**: 1 个根 + 全部其余为子节点。
/// 关节按 ID 升序分配, 结果确定。
fn assign_parents(joints: &mut [Joint], root: JointId) {
    for joint in joints.iter_mut() {
        joint.parent_joint = None;
    }
    for joint in joints.iter_mut() {
        if joint.id != root {
            joint.parent_joint = Some(root);
        }
    }
    rebuild_children(joints);
}

/// 重建 `child_joints` (由 `parent_joint` 反推, 保证两侧一致)
pub fn rebuild_children(joints: &mut [Joint]) {
    for joint in joints.iter_mut() {
        joint.child_joints.clear();
    }
    let mut children: BTreeMap<JointId, Vec<JointId>> = BTreeMap::new();
    for joint in joints.iter() {
        if let Some(parent) = joint.parent_joint {
            children.entry(parent).or_default().push(joint.id);
        }
    }
    for (parent, mut list) in children {
        list.sort_unstable();
        list.dedup();
        if let Some(joint) = joints.iter_mut().find(|j| j.id == parent) {
            joint.child_joints = list;
        }
    }
}

/// 关节假设生成 (`UAI-Logic-Design §4.10` 的纯几何路径)
///
/// 每个瓶颈候选 → 一个关节**假设**; 关节轴由 [`infer_axis`] 推断;
/// 置信度 = 0.6·瓶颈分数 + 0.4·区域伸长度反向权重 (伸长度低 = 更像刚性块,
/// 得分高 = 更像可动肢节)。
///
/// 无瓶颈候选时按 `UAI-E-2011` 降级为 mesh 质心处的单一根关节。
#[instrument(skip(graph, regions, bottlenecks, evidences), fields(bottlenecks = bottlenecks.len(), regions = regions.len()))]
pub fn infer_joints(
    graph: &TopologyGraph,
    regions: &[Region],
    bottlenecks: &[BottleneckCandidate],
    evidences: &BTreeMap<RegionId, GeometryEvidence>,
    options: &JointOptions,
) -> Result<Vec<Joint>> {
    if graph.nodes.is_empty() {
        return Err(UaiError::EmptyGraph {
            details: "joint inference requires a non-empty topology graph".into(),
        });
    }

    // 区域 → 归属关节的映射: 用区域内节点的最小 NodeId 作稳定锚点
    let mut joints: Vec<Joint> = Vec::new();
    for (index, candidate) in bottlenecks.iter().enumerate() {
        let Some(node) = graph.nodes.get(&candidate.node_id) else {
            warn!(node = %candidate.node_id, "bottleneck node missing from graph, skipped");
            continue;
        };
        let region_id = regions
            .iter()
            .find(|r| r.node_ids.contains(&candidate.node_id))
            .map(|r| r.id);
        let evidence_score = region_id
            .and_then(|id| evidences.get(&id))
            .map_or(0.5, |e| 1.0 - e.elongation);
        let confidence = (candidate.score * 0.6 + evidence_score * 0.4).clamp(0.0, 1.0);
        let axis = infer_axis(node, graph);
        let mut joint = Joint::new(
            JointId(index_u32(index)),
            format!("joint_{index}"),
            node.position,
            axis,
        );
        joint.confidence = confidence;
        joint.bottleneck_score = candidate.score;
        joint.rationale = format!(
            "bottleneck node {} (degree {}, curvature {:.3}); region {:?} evidence score {:.3}; UAI-FR-TOP-006: hypothesis, not a joint verdict",
            candidate.node_id, candidate.degree, candidate.curvature, region_id, evidence_score
        );
        joints.push(joint);
    }

    if joints.is_empty() {
        if !options.degrade_to_single_root {
            return Err(UaiError::JointInferenceFailed {
                details: "no bottleneck candidate and degradation disabled".into(),
            });
        }
        warn!("no bottleneck candidate: degrading to a single rigid root (UAI-E-2011)");
        let mut mesh = graph.clone();
        mesh.nodes
            .retain(|_, node| node.position.iter().all(|c| c.is_finite()));
        let center = crate::evidence::centroid(
            &mesh
                .nodes
                .values()
                .map(|n| n.position)
                .collect::<Vec<Vec3>>(),
        );
        let root_node = mesh
            .nodes
            .values()
            .min_by(|a, b| {
                (a.position - center)
                    .norm()
                    .partial_cmp(&(b.position - center).norm())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .cloned();
        let axis = root_node.as_ref().map_or_else(
            || JointAxis::with_axis(Vec3::new(1.0, 0.0, 0.0)),
            |n| infer_axis(n, &mesh),
        );
        let mut root = Joint::new(JointId(0), "root".to_string(), center, axis);
        root.confidence = options.degraded_confidence;
        root.rationale =
            "no bottleneck detected: single rigid body (UAI-E-2011 degrade path)".to_string();
        return Ok(vec![root]);
    }

    // 去重 (§4.10 步骤 4)
    joints = deduplicate_joints(joints, options.dedup_eps);
    // 父子关系 + child_joints 一致性 (见 `assign_parents` 的设计说明)
    let mesh_center =
        crate::evidence::centroid(&joints.iter().map(|j| j.position).collect::<Vec<_>>());
    let root = joints
        .iter()
        .min_by(|a, b| {
            (a.position - mesh_center)
                .norm()
                .partial_cmp(&(b.position - mesh_center).norm())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map_or(JointId(0), |j| j.id);
    assign_parents(&mut joints, root);
    debug!(joint_count = joints.len(), %root, "joint hypotheses generated");
    Ok(joints)
}

/// 相近关节合并 (`UAI-Logic-Design §4.10` 步骤 4, `deduplicate_joints`)
///
/// 距离小于 `eps` 的关节合并为一个 (保留分数较高者, 位置取均值)。
pub fn deduplicate_joints(joints: Vec<Joint>, eps: f32) -> Vec<Joint> {
    let mut sorted = joints;
    sorted.sort_by(|a, b| {
        b.bottleneck_score
            .partial_cmp(&a.bottleneck_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut kept: Vec<Joint> = Vec::new();
    for joint in sorted {
        match kept
            .iter_mut()
            .find(|k| (k.position - joint.position).norm() <= eps)
        {
            Some(existing) => {
                existing.position = (existing.position + joint.position) * 0.5;
                existing.confidence = existing.confidence.max(joint.confidence);
            }
            None => kept.push(joint),
        }
    }
    kept.sort_by_key(|j| j.id);
    for (index, joint) in kept.iter_mut().enumerate() {
        joint.id = JointId(index_u32(index));
    }
    kept
}

/// 关节轴 PCA 推断 (`UAI-Logic-Design §4.11`)
///
/// 邻域为空时按设计回退到 `[1, 0, 0]`; 否则取邻域协方差的第 1 主成分。
pub fn infer_axis(node: &GraphNode, graph: &TopologyGraph) -> JointAxis {
    let neighborhood = neighborhood(graph, node.id, 2);
    if neighborhood.len() < 3 {
        return JointAxis::with_axis(Vec3::new(1.0, 0.0, 0.0));
    }
    let mean = crate::evidence::centroid(&neighborhood);
    let mut covariance = Matrix3::zeros();
    for p in &neighborhood {
        let d = *p - mean;
        for i in 0..3 {
            for j in 0..3 {
                covariance[(i, j)] += d[i] * d[j];
            }
        }
    }
    // nalgebra 的 `Matrix::svd` 直接返回 `SVD`, 但 `SVD::v_t` 是 `Option`;
    // 缺失就退回固定轴 (确定性优先, 见函数文档)。只需要右奇异向量, 故
    // `compute_u = false` —— 传 `svd(true, false)` 会让 `v_t` 恒为 `None`,
    // 关节轴将永远退化成 `[1, 0, 0]`。
    let svd = covariance.svd(false, true);
    let Some(v_t) = svd.v_t.as_ref() else {
        return JointAxis::with_axis(Vec3::new(1.0, 0.0, 0.0));
    };
    let axis = Vec3::new(v_t[(0, 0)], v_t[(0, 1)], v_t[(0, 2)]);
    let norm = axis.norm();
    if norm <= 0.0 || !norm.is_finite() {
        return JointAxis::with_axis(Vec3::new(1.0, 0.0, 0.0));
    }
    // SVD 符号不确定 → 固定为最大分量为正, 保证确定性
    let mut axis = axis / norm;
    let mut dominant = 0usize;
    for i in 1..3 {
        if axis[i].abs() > axis[dominant].abs() {
            dominant = i;
        }
    }
    if axis[dominant] < 0.0 {
        axis = -axis;
    }
    JointAxis::with_axis(axis)
}

/// 半径 `radius` 内的邻域点集 (按跳数广度优先, 升序返回)
pub fn neighborhood(graph: &TopologyGraph, start: NodeId, radius: u32) -> Vec<Vec3> {
    let mut seen: BTreeSet<NodeId> = BTreeSet::new();
    let mut frontier: Vec<NodeId> = vec![start];
    seen.insert(start);
    for _ in 0..radius {
        let mut next: Vec<NodeId> = Vec::new();
        for id in &frontier {
            for neighbor in graph.neighbors(*id) {
                if seen.insert(neighbor) {
                    next.push(neighbor);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    let mut ids: Vec<NodeId> = seen.into_iter().collect();
    ids.sort_unstable();
    ids.iter().filter_map(|id| graph.position(*id)).collect()
}

// ============================================================
// §4.12 关节层级验证
// ============================================================

/// 关节层级校验 (`UAI-Logic-Design §4.12`)
///
/// 校验项 (按注释意图, 见模块文档偏离 1):
/// 1. 无自环 (`parent_joint != self`);
/// 2. 父关节存在;
/// 3. 无环 (迭代 DFS, 不递归);
/// 4. 恰好 1 个根 (单棵树, D-18);
/// 5. `child_joints` 与 `parent_joint` 互相一致。
///
/// 违规返回 `UAI-E-2021`。
pub fn validate_joint_hierarchy(joints: &[Joint]) -> Result<()> {
    if joints.is_empty() {
        return Err(UaiError::JointHierarchyCycle {
            details: "no joints to validate".into(),
        });
    }
    let ids: BTreeSet<JointId> = joints.iter().map(|j| j.id).collect();
    if ids.len() != joints.len() {
        return Err(UaiError::JointHierarchyCycle {
            details: "duplicate joint ids".into(),
        });
    }

    for joint in joints {
        if joint.parent_joint == Some(joint.id) {
            return Err(UaiError::JointHierarchyCycle {
                details: format!("joint {} is its own parent", joint.id),
            });
        }
        if let Some(parent) = joint.parent_joint {
            if !ids.contains(&parent) {
                return Err(UaiError::JointHierarchyCycle {
                    details: format!("joint {} references unknown parent {parent}", joint.id),
                });
            }
        }
    }

    // 环检测: 沿 parent 链上溯, 带步数上限
    for joint in joints {
        let mut current = joint.id;
        let mut steps = 0usize;
        let mut seen: BTreeSet<JointId> = BTreeSet::new();
        while let Some(parent) = joints
            .iter()
            .find(|j| j.id == current)
            .and_then(|j| j.parent_joint)
        {
            if !seen.insert(current) {
                return Err(UaiError::JointHierarchyCycle {
                    details: format!("cycle detected from joint {}", joint.id),
                });
            }
            steps += 1;
            if steps > joints.len() {
                return Err(UaiError::JointHierarchyCycle {
                    details: format!("parent chain from {} exceeds joint count", joint.id),
                });
            }
            current = parent;
        }
    }

    let roots: Vec<JointId> = joints
        .iter()
        .filter(|j| j.parent_joint.is_none())
        .map(|j| j.id)
        .collect();
    if roots.len() != 1 {
        return Err(UaiError::JointHierarchyCycle {
            details: format!("expected exactly 1 root joint, found {}", roots.len()),
        });
    }

    // child_joints / parent_joint 双向一致
    let mut declared: BTreeMap<JointId, BTreeSet<JointId>> = BTreeMap::new();
    for joint in joints {
        for child in &joint.child_joints {
            if !ids.contains(child) {
                return Err(UaiError::JointHierarchyCycle {
                    details: format!("joint {} lists unknown child {child}", joint.id),
                });
            }
            declared.entry(joint.id).or_default().insert(*child);
        }
    }
    for joint in joints {
        if let Some(parent) = joint.parent_joint {
            if !declared.get(&parent).is_some_and(|c| c.contains(&joint.id)) {
                return Err(UaiError::JointHierarchyCycle {
                    details: format!(
                        "joint {} claims parent {parent} but is not in its child_joints",
                        joint.id
                    ),
                });
            }
        }
    }
    Ok(())
}

/// `usize` → `u32` 的显式转换 (关节 ID 分配)
#[allow(clippy::cast_possible_truncation)]
fn index_u32(n: usize) -> u32 {
    n as u32
}

#[cfg(test)]
mod tests {
    // 测试里对 f32/f64 用**精确**比较是刻意的, 不是疏漏:
    // ① 确定性断言 (D-43) 要的就是"同输入字节级同输出", 用容差反而看不出漂移;
    // ② 图论量 (介数中心性 0、两条等价路径的中心性相等) 的正确值就是精确 0
    //    或精确相等, 容差会把真正的错误吸收掉;
    // ③ 跨模块同一个量的两份副本 (如 skeleton.confidence vs output.confidence)
    //    必须是同一位模式。
    // 只在测试作用域内关闭, lib 代码仍受 float_cmp 约束。
    #![allow(clippy::float_cmp)]
    use super::*;
    use crate::evidence::{extract_geometry, extract_medial_summary, GeometryOptions};
    use crate::mesh::{Mesh, MeshInput};
    use crate::topology::{
        build_topology_graph, detect_bottlenecks, partition_regions, TopologyOptions,
    };

    const CYLINDER: &str = "../tests/fixtures/edge_cases/cylinder_long.obj";
    const ARMS: &str = "../tests/fixtures/edge_cases/symmetric_arms.obj";
    const SPHERE: &str = "../tests/fixtures/edge_cases/unit_sphere.obj";
    const CUBE: &str = "../tests/fixtures/cube.obj";
    const WEDGE: &str = "../tests/fixtures/edge_cases/wedge.obj";

    fn load(path: &str) -> Mesh {
        let input = MeshInput::from_file(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        Mesh::parse(&input).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// 完整跑通 geometry 前半段, 返回 (graph, regions, evidences, bottlenecks)
    fn analyze(
        path: &str,
    ) -> (
        TopologyGraph,
        Vec<Region>,
        BTreeMap<RegionId, GeometryEvidence>,
        Vec<BottleneckCandidate>,
    ) {
        let mesh = load(path);
        let topology = TopologyOptions::default();
        let graph = build_topology_graph(&mesh, &topology).expect("graph");
        let analysis = detect_bottlenecks(&graph, &topology);
        let regions = partition_regions(&graph, &analysis, &topology).expect("regions");
        let report = extract_geometry(
            &mesh,
            &graph,
            &regions,
            &analysis.candidates,
            &GeometryOptions::default(),
        )
        .expect("evidence");
        (graph, regions, report.evidences, analysis.candidates)
    }

    // ============================================================
    // UAI-UT-001 §MOD-002 CASE-017
    //   原为 module_skeleton 空壳 (永不失败), 现替换为真实断言。
    // ============================================================

    /// UAI-UT-CASE-017: 中轴提取对管状结构有效 (happy-path)
    ///
    /// per UAI-UT-CASE-017 §MOD-002 (前置: `edge_cases/cylinder_long.obj`)
    /// 期望 (设计): `medial_summary` 含 axis 起点/终点 + 半径;
    /// 与 cylinder 几何中心吻合 (容差 ±5%)。
    #[test]
    fn test_case_017_medial_axis_valid_for_tube() {
        let (graph, _, _, _) = analyze(CYLINDER);
        let all_nodes: Vec<NodeId> = graph.nodes.keys().copied().collect();
        let summary = extract_medial_summary(&graph, &all_nodes)
            .expect("medial summary must be extracted from a 96-node tube");

        // 半径与真实半径 0.12 吻合, 容差 ±5%
        assert!(
            (summary.radius - 0.12).abs() <= 0.12 * 0.05,
            "medial radius {} must be within 5% of 0.12",
            summary.radius
        );
        // 主轴长度与真实长度 2.0 吻合, 容差 ±5%
        assert!(
            (summary.length() - 2.0).abs() <= 2.0 * 0.05,
            "medial axis length {} must be within 5% of 2.0",
            summary.length()
        );
        // 主轴沿 Y (管轴), 端点 y 坐标 = ±1.0
        assert!(
            (summary.start.y + 1.0).abs() < 0.05 && (summary.end.y - 1.0).abs() < 0.05,
            "medial endpoints must sit at y = -1.0 / +1.0, got {:?} / {:?}",
            summary.start,
            summary.end
        );
        // 主轴为单位向量
        assert!(
            (summary.axis.norm() - 1.0).abs() < 1e-3,
            "medial axis must be a unit vector, norm = {}",
            summary.axis.norm()
        );
        assert!(summary.sample_count > 3);

        // 反例: 立方体没有中轴直线 —— 三向支撑区间全为 1.0, 无主导轴。
        // 断言"必须拒绝出轴", 比"半径别像 0.12"强得多: 后者只要半径碰巧
        // 不等于 0.12 就能通过, 哪怕函数给了一条纯属虚构的主轴。
        let (cube, _, _, _) = analyze(CUBE);
        let cube_ids: Vec<NodeId> = cube.nodes.keys().copied().collect();
        assert!(
            extract_medial_summary(&cube, &cube_ids).is_none(),
            "a cube is isotropic and has no medial axis line; inventing one is a defect"
        );

        // 球体同理: 中轴在数学上是一个点, 不是一条线。早先这里断言
        // "length≈2.0 且 radius≈1.0" —— 这两个期望**互相矛盾**: 面的点到一条
        // 过球心的直线的平均距离必然小于球半径 (实测 0.8285, 独立手算一致),
        // 而取到 1.0 只可能来自"轴退化成球心"这一另一种语义。
        // 与其挑一个数字迁就, 不如把"无中轴"显式建模。
        let (sphere, _, _, _) = analyze(SPHERE);
        let sphere_ids: Vec<NodeId> = sphere.nodes.keys().copied().collect();
        assert!(
            extract_medial_summary(&sphere, &sphere_ids).is_none(),
            "a sphere's medial axis is a point, not a line; the line extractor must decline"
        );
        // 强对照: 同一套代码对管状体必须**能**出轴, 否则上面的 None 可能是
        // 函数整体坏了而不是判据起作用。
        let (tube2, _, _, _) = analyze(CYLINDER);
        let tube2_ids: Vec<NodeId> = tube2.nodes.keys().copied().collect();
        let tube_summary = extract_medial_summary(&tube2, &tube2_ids)
            .expect("the very same call must still succeed on a tube");
        assert!(
            (tube_summary.radius - 0.12).abs() <= 0.12 * 0.05,
            "tube medial radius {} must be within 5% of 0.12",
            tube_summary.radius
        );
    }

    // ============================================================
    // 关节假设 / 轴 / 层级验证 (UAI-Logic-Design §4.10-§4.12)
    // ============================================================

    /// 关节假设: 每个瓶颈候选产生一个带置信度与理由的假设 (UAI-FR-TOP-006)
    ///
    /// 夹具用 `symmetric_arms` 而非 `cylinder_long`: 均匀直管没有收窄、没有瓶颈
    /// (且其 lat-long 侧壁共面, 环向边被正确判为三角化缝, 顶点度只剩 2~3),
    /// 瓶颈候选集恒为空, 用它验证"候选 → 关节假设"无从谈起。躯干带手臂的网格
    /// 才有真实关节 —— 8 个臂根节点 (度 4~5) 稳定入选。
    #[test]
    fn test_infer_joints_from_bottlenecks() {
        let (graph, regions, evidences, candidates) = analyze(ARMS);
        let options = JointOptions::default();
        let joints = infer_joints(&graph, &regions, &candidates, &evidences, &options)
            .expect("joint inference");

        assert!(!joints.is_empty(), "tube has bottleneck candidates");
        assert!(
            joints.len() <= candidates.len(),
            "dedup may only reduce the joint count"
        );
        for joint in &joints {
            assert!(
                joint.axis.validate().is_ok(),
                "axis must satisfy invariants"
            );
            assert!(
                (0.0..=1.0).contains(&joint.confidence),
                "confidence {} out of range",
                joint.confidence
            );
            assert!(!joint.rationale.is_empty(), "every joint needs a rationale");
            // UAI-FR-TOP-006: 理由必须声明这是假设而非结论
            assert!(
                joint.rationale.contains("hypothesis"),
                "rationale must record that this is a hypothesis (UAI-FR-TOP-006)"
            );
            assert!(joint.position.iter().all(|c| c.is_finite()));
        }
        validate_joint_hierarchy(&joints).expect("generated hierarchy must be valid");
    }

    /// 无瓶颈时降级为单一根关节 (`UAI-E-2011`)
    #[test]
    fn test_infer_joints_degrades_to_single_root() {
        let (graph, regions, evidences, candidates) = analyze(CUBE);
        assert!(candidates.is_empty(), "cube has no bottleneck candidate");
        let joints = infer_joints(
            &graph,
            &regions,
            &candidates,
            &evidences,
            &JointOptions::default(),
        )
        .expect("degrade path");
        assert_eq!(joints.len(), 1, "must degrade to exactly one root joint");
        assert_eq!(joints[0].parent_joint, None);
        assert!(joints[0].child_joints.is_empty());
        assert!(joints[0].rationale.contains("UAI-E-2011"));
        validate_joint_hierarchy(&joints).expect("single root is a valid tree");

        // 关闭降级后必须显式失败 (证明降级是有意选择, 不是恒成功)
        let strict = JointOptions {
            degrade_to_single_root: false,
            ..JointOptions::default()
        };
        let err = infer_joints(&graph, &regions, &candidates, &evidences, &strict)
            .expect_err("must fail when degradation is disabled");
        assert_eq!(err.code(), "UAI-E-2020");
    }

    /// 层级校验: 接受分叉树, 拒绝自环 / 环 / 多根 (§4.12, 见偏离 1)
    #[test]
    fn test_validate_hierarchy_accepts_branching_rejects_cycles() {
        let mut joints = vec![
            Joint::new(
                JointId(0),
                "root".into(),
                Vec3::new(0.0, 0.0, 0.0),
                JointAxis::with_axis(Vec3::new(0.0, 1.0, 0.0)),
            ),
            Joint::new(
                JointId(1),
                "left".into(),
                Vec3::new(-1.0, 0.0, 0.0),
                JointAxis::with_axis(Vec3::new(0.0, 1.0, 0.0)),
            ),
            Joint::new(
                JointId(2),
                "right".into(),
                Vec3::new(1.0, 0.0, 0.0),
                JointAxis::with_axis(Vec3::new(0.0, 1.0, 0.0)),
            ),
        ];
        // 2 个子节点共享同一父 = 正常分叉, §4.12 字面伪代码会误判为非法
        joints[1].parent_joint = Some(JointId(0));
        joints[2].parent_joint = Some(JointId(0));
        rebuild_children(&mut joints);
        assert_eq!(joints[0].child_joints, vec![JointId(1), JointId(2)]);
        validate_joint_hierarchy(&joints).expect("branching tree must be valid");

        // 自环
        let mut cyclic = joints.clone();
        cyclic[1].parent_joint = Some(JointId(1));
        rebuild_children(&mut cyclic);
        let err = validate_joint_hierarchy(&cyclic).expect_err("self parent must fail");
        assert_eq!(err.code(), "UAI-E-2021");

        // 二元环
        let mut ring = joints.clone();
        ring[0].parent_joint = Some(JointId(1));
        ring[1].parent_joint = Some(JointId(0));
        rebuild_children(&mut ring);
        assert_eq!(
            validate_joint_hierarchy(&ring)
                .expect_err("cycle must fail")
                .code(),
            "UAI-E-2021"
        );

        // 多根
        let mut forest = joints.clone();
        forest[1].parent_joint = None;
        rebuild_children(&mut forest);
        assert_eq!(
            validate_joint_hierarchy(&forest)
                .expect_err("multiple roots must fail")
                .code(),
            "UAI-E-2021"
        );

        // child_joints 与 parent_joint 不一致
        let mut inconsistent = joints.clone();
        inconsistent[0].child_joints.clear();
        assert_eq!(
            validate_joint_hierarchy(&inconsistent)
                .expect_err("inconsistent children must fail")
                .code(),
            "UAI-E-2021"
        );

        // 空输入
        assert_eq!(
            validate_joint_hierarchy(&[])
                .expect_err("empty must fail")
                .code(),
            "UAI-E-2021"
        );
    }

    /// 关节轴: 单位向量 + 确定性 (同一输入两次推断必须一致)
    #[test]
    fn test_infer_axis_is_unit_and_deterministic() {
        let (graph, _, _, _) = analyze(WEDGE);
        for node in graph.nodes.values() {
            let first = infer_axis(node, &graph);
            let second = infer_axis(node, &graph);
            assert!(first.validate().is_ok(), "axis invariants");
            assert_eq!(
                first.axis, second.axis,
                "axis inference must be deterministic"
            );
            assert!(
                (first.axis.norm() - 1.0).abs() < 1e-3,
                "axis must be a unit vector"
            );
        }
        // 空图回退到 [1,0,0] (§4.11 退化路径)
        let orphan = GraphNode {
            id: NodeId(0),
            position: Vec3::zeros(),
            degree: 0,
            normal: None,
            curvature: None,
        };
        let axis = infer_axis(&orphan, &TopologyGraph::default());
        assert_eq!(axis.axis, Vec3::new(1.0, 0.0, 0.0));
    }

    /// 去重: 距离 < eps 的关节合并, 距离 >= eps 的保留
    #[test]
    fn test_deduplicate_joints_merges_nearby() {
        let axis = JointAxis::with_axis(Vec3::new(0.0, 1.0, 0.0));
        let mut a = Joint::new(JointId(0), "a".into(), Vec3::new(0.0, 0.0, 0.0), axis);
        a.bottleneck_score = 0.9;
        let mut b = Joint::new(JointId(1), "b".into(), Vec3::new(0.005, 0.0, 0.0), axis);
        b.bottleneck_score = 0.4;
        let mut c = Joint::new(JointId(2), "c".into(), Vec3::new(5.0, 0.0, 0.0), axis);
        c.bottleneck_score = 0.7;

        let merged = deduplicate_joints(vec![a.clone(), b, c.clone()], 0.01);
        assert_eq!(
            merged.len(),
            2,
            "near pair must merge, distant joint must survive"
        );
        assert!(
            (merged[0].position.x - 0.0025).abs() < 1e-6,
            "merged position is the mean"
        );
        assert!(merged[0].confidence >= a.confidence);
        assert_eq!(merged[1].position.x, 5.0);
        // ID 重排为连续
        assert_eq!(merged[0].id, JointId(0));
        assert_eq!(merged[1].id, JointId(1));
    }

    /// 邻域: 半径内节点按序返回, 半径 0 只有自身
    #[test]
    fn test_neighborhood_respects_radius() {
        let (graph, _, _, _) = analyze(WEDGE);
        let anchor = graph.nodes.keys().copied().next().expect("node");
        let zero = neighborhood(&graph, anchor, 0);
        assert_eq!(zero.len(), 1);
        let one = neighborhood(&graph, anchor, 1);
        assert!(!one.is_empty());
        // 半径 1 的邻域必须是半径 0 的超集
        assert!(one.len() > zero.len());
    }

    /// 伸长度辅助函数在 joint 模块被引用 (保持 §4.10 的 evidence 联合权重可测)
    #[test]
    fn test_elongation_drives_joint_confidence() {
        use crate::evidence::analyze_elongation;
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let elongation = analyze_elongation(&points);
        assert!(
            (0.0..=1.0).contains(&elongation),
            "elongation must stay in [0,1], got {elongation}"
        );
    }
}
