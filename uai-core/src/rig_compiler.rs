//! # Rig 编译器（`UAI-DD-MOD-008` / `UAI-BD-FUNC-006` + `UAI-BD-FUNC-011`）
//!
//! 把 [`crate::dsl::CompiledRig`]（DSL 编译产物）确定性地编译为
//! **Universal Rig Graph**，并派生传统 Skeleton / Skinning / Constraints 表示。
//!
//! ## 四段式编译链
//!
//! | 段 | 组件 | 输入 | 输出 |
//! |---|---|---|---|
//! | 1 | [`DslToStructuralGraphCompiler`] | [`CompiledRig`] | [`StructuralGraph`] |
//! | 2 | [`StructuralToArticulationCompiler`] | [`StructuralGraph`] | [`ArticulationGraph`] |
//! | 3 | [`ArticulationToRigCompiler`] | [`ArticulationGraph`] | [`UniversalRigGraph`] |
//! | 4 | [`SkeletonExporter`] / [`SkinningRegionEstimator`] / [`ConstraintExporter`] | [`UniversalRigGraph`] | 传统表示 |
//!
//! **每一段只读上一段的输出**（不回头读 `CompiledRig`），故任一段的失败都
//! 不会泄漏上游中间态。
//!
//! ## 失败语义（`UAI-FR-DSL-003`）
//!
//! 任一子阶段失败都返回 [`CompileError`]（`stage` / `reason` / `dsl_fragment_ref`），
//! **不产出部分 Rig**：所有入口都是 `Result<_, CompileError>`，没有任何
//! "部分成功 + 诊断字段" 的旁路输出。
//!
//! ## 本实现锁定的口径（规格未锁定的部分）
//!
//! ### 结构图边
//!
//! - `PartOf`：**每个 `SEGMENT` 一条**，`from = SEGMENT 节点`、`to = 所属 PART 节点`
//!   （"from 属于 to"）。`Hierarchy` 约束的 `targets` 是**全部 part 的声明顺序列表**，
//!   不含父子序，故**不**据此产出 part→part 边（避免凭空发明层级）。
//! - `SymmetricWith`：`role` 为 `hub` / `extremity` 的 part 内，**相邻 SEGMENT 两两成对**
//!   （`targets[i]` → `targets[i+1]`）。与 `dsl::symmetry_constraints` 同规则，
//!   但**按 part 上下文解析**段名 —— 段名只在 part 内唯一，跨 part 可能同名。
//!
//! ### 关节原语映射
//!
//! [`JointType`] → [`RigPrimitive`] **一一对应**（不把 `rotational` 折叠进 `hinge`，
//! 以免丢失可追溯性）。每个 `PART` 与每个 `SEGMENT` 各实例化一个 [`RigPrimitive::Bone`]。
//!
//! ### 几何缺省（无几何输入）
//!
//! DSL 不携带坐标，故本段产出的实例位置恒为原点，关节轴取下表缺省值：
//!
//! | 关节类型 | 缺省轴 |
//! |---|---|
//! | `hinge` / `rotational` / `fixed` | `+Y (0,1,0)` |
//! | `ball` | `+Z (0,0,1)` |
//! | `slider` | `+X (1,0,0)` |
//!
//! 活动范围取 [`RangeOfMotion::default_for`]（与 `rig.rs` 同一真值来源）。
//! 真实几何绑定由 [`crate::rig`] 按 `part_<region_id>` / `seg_<node_id>` 命名约定完成，
//! 本段**不重复实现**（见 BACKLOG B-31）。
//!
//! ### 蒙皮区域（MVP 简化算法）
//!
//! 每个顶点取**最近的 K = 2 个关节实例**（距离并列时取 `instance_id` 小者），
//! 权重为反距离 `1 / (d + ε)` 并在选中的 K 个关节上归一化。
//! 顶点因此至少出现在一个 region 中（无 orphan），且每顶点权重和为 1。
//!
//! ## 确定性
//!
//! 全链路无 `SystemTime` / 随机数 / `HashMap`；节点与实例 ID 由声明顺序递增分配，
//! 排序一律用 `BTreeMap` 或显式 `sort_by`。

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::dsl::CompiledRig;
use crate::mesh::{Mesh, Vec3};
use crate::rig::{Bone, Joint, RangeOfMotion, Skeleton};
use crate::rig_types::{Dof, JointType, PartRole};

/// 编译子阶段
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CompileStage {
    /// 第 1 段：DSL → Structural Graph
    DslToStructural,
    /// 第 2 段：Structural Graph → Articulation Graph
    StructuralToArticulation,
    /// 第 3 段：Articulation Graph → Universal Rig Graph
    ArticulationToRig,
    /// 第 4 段：Skeleton 导出
    SkeletonExport,
    /// 第 4 段：蒙皮区域估计
    SkinningEstimate,
    /// 第 4 段：约束导出
    ConstraintExport,
    /// golden 快照序列化（CASE-080）
    Snapshot,
}

impl CompileStage {
    /// 阶段标识字符串
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::DslToStructural => "dsl_to_structural",
            Self::StructuralToArticulation => "structural_to_articulation",
            Self::ArticulationToRig => "articulation_to_rig",
            Self::SkeletonExport => "skeleton_export",
            Self::SkinningEstimate => "skinning_estimate",
            Self::ConstraintExport => "constraint_export",
            Self::Snapshot => "snapshot",
        }
    }
}

impl fmt::Display for CompileStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 结构化编译错误（`UAI-DD-MOD-008` §2.8）
///
/// `dsl_fragment_ref` 指向出错的 DSL 片段（part / segment / joint 名）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompileError {
    /// 失败发生的子阶段
    pub stage: CompileStage,
    /// 失败原因
    pub reason: String,
    /// 出错的 DSL 片段引用
    pub dsl_fragment_ref: String,
}

impl CompileError {
    /// 构造编译错误
    pub fn new(
        stage: CompileStage,
        reason: impl Into<String>,
        dsl_fragment_ref: impl Into<String>,
    ) -> Self {
        Self {
            stage,
            reason: reason.into(),
            dsl_fragment_ref: dsl_fragment_ref.into(),
        }
    }
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "rig compile failed at stage '{}': {} (fragment: {})",
            self.stage, self.reason, self.dsl_fragment_ref
        )
    }
}

impl std::error::Error for CompileError {}

// ==================== 第 1 段：Structural Graph ====================

/// 结构图节点种类
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum StructuralNodeKind {
    /// `PART`
    Part,
    /// `SEGMENT`
    Segment,
}

/// 结构图节点
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructuralNode {
    /// 节点 ID（按声明顺序从 0 递增）
    pub id: u64,
    /// 节点名（`PART` / `SEGMENT` 名）
    pub name: String,
    /// 节点种类
    pub kind: StructuralNodeKind,
    /// 部件角色（仅 `PART` 节点有值）
    pub role: Option<PartRole>,
    /// 所属部件名（仅 `SEGMENT` 节点有值）
    pub parent_part: Option<String>,
    /// 规则引用（`UAI-DD-DSL-005`）
    pub source_rule_refs: Vec<String>,
}

/// 结构图边种类
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum StructuralEdgeKind {
    /// 归属边：`from`（SEGMENT）属于 `to`（PART）
    PartOf,
    /// 对称边：同一 part 内相邻 SEGMENT 之间的对称关系
    SymmetricWith,
}

/// 结构图边
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructuralEdge {
    /// 起点节点 ID
    pub from: u64,
    /// 终点节点 ID
    pub to: u64,
    /// 边种类
    pub kind: StructuralEdgeKind,
}

/// 关节标注（挂在结构图上，**不占节点** —— CASE-071 节点数 = PART + SEGMENT）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructuralJointAnnotation {
    /// 关节名（`<part>.<index>`）
    pub name: String,
    /// 关节类型
    pub joint_type: JointType,
    /// 所属部件名
    pub part: String,
    /// 锚定段名（该关节之前最近的 `SEGMENT`）
    pub anchor_segment: Option<String>,
    /// 规则引用
    pub source_rule_refs: Vec<String>,
}

/// 结构图（`UAI-UT-CASE-071`）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructuralGraph {
    /// 结构名
    pub name: String,
    /// 节点列表（声明顺序）
    pub nodes: Vec<StructuralNode>,
    /// 边列表（`PartOf` 按 part 声明顺序，`SymmetricWith` 紧随其后）
    pub edges: Vec<StructuralEdge>,
    /// 关节标注列表
    pub joint_annotations: Vec<StructuralJointAnnotation>,
    /// 规则引用并集
    pub source_rule_refs: Vec<String>,
}

impl StructuralGraph {
    /// 按名字取 `PART` 节点 ID
    pub fn part_id(&self, part: &str) -> Option<u64> {
        self.nodes
            .iter()
            .find(|n| n.kind == StructuralNodeKind::Part && n.name == part)
            .map(|n| n.id)
    }

    /// 按（part, segment）取 `SEGMENT` 节点
    pub fn segment_node(&self, part: &str, segment: &str) -> Option<&StructuralNode> {
        self.nodes.iter().find(|n| {
            n.kind == StructuralNodeKind::Segment
                && n.name == segment
                && n.parent_part.as_deref() == Some(part)
        })
    }

    /// 统计某类边的条数
    pub fn edge_count(&self, kind: StructuralEdgeKind) -> usize {
        self.edges.iter().filter(|e| e.kind == kind).count()
    }
}

/// 第 1 段编译器：DSL → Structural Graph（确定性映射）
pub struct DslToStructuralGraphCompiler;

/// 节点索引（part 名 → ID；（part, segment）→ ID）
struct NodeIndex {
    part_ids: BTreeMap<String, u64>,
    segment_ids: BTreeMap<(String, String), u64>,
}

impl DslToStructuralGraphCompiler {
    /// 编译 [`CompiledRig`] 为结构图
    ///
    /// # Errors
    /// `PART` 名重复、`role` 缺失、或 part 内 `SEGMENT` 名重复时返回
    /// [`CompileStage::DslToStructural`] 阶段错误。
    pub fn compile(rig: &CompiledRig) -> Result<StructuralGraph, CompileError> {
        let (nodes, index) = Self::build_nodes(rig)?;
        let edges = Self::build_edges(rig, &index)?;
        let joint_annotations = rig
            .joints
            .iter()
            .map(|j| StructuralJointAnnotation {
                name: j.name.clone(),
                joint_type: j.joint_type,
                part: j.part.clone(),
                anchor_segment: j.segment.clone(),
                source_rule_refs: j.source_rule_refs.clone(),
            })
            .collect();

        Ok(StructuralGraph {
            name: rig.name.clone(),
            nodes,
            edges,
            joint_annotations,
            source_rule_refs: rig.source_rule_refs.clone(),
        })
    }

    /// 构造节点与索引（part 节点后紧跟其 segment 节点，ID 递增）
    fn build_nodes(rig: &CompiledRig) -> Result<(Vec<StructuralNode>, NodeIndex), CompileError> {
        let mut nodes: Vec<StructuralNode> = Vec::new();
        let mut index = NodeIndex {
            part_ids: BTreeMap::new(),
            segment_ids: BTreeMap::new(),
        };
        let mut next_id: u64 = 0;

        for part in &rig.parts {
            if index.part_ids.contains_key(&part.name) {
                return Err(CompileError::new(
                    CompileStage::DslToStructural,
                    "duplicate PART name",
                    part.name.clone(),
                ));
            }
            let role = part.role.ok_or_else(|| {
                CompileError::new(
                    CompileStage::DslToStructural,
                    "PART has no role",
                    part.name.clone(),
                )
            })?;
            index.part_ids.insert(part.name.clone(), next_id);
            nodes.push(StructuralNode {
                id: next_id,
                name: part.name.clone(),
                kind: StructuralNodeKind::Part,
                role: Some(role),
                parent_part: None,
                source_rule_refs: part.source_rule_refs.clone(),
            });
            next_id += 1;

            for seg in &part.segments {
                let key = (part.name.clone(), seg.name.clone());
                if index.segment_ids.contains_key(&key) {
                    return Err(CompileError::new(
                        CompileStage::DslToStructural,
                        "duplicate SEGMENT name within PART",
                        format!("{}.{}", part.name, seg.name),
                    ));
                }
                index.segment_ids.insert(key, next_id);
                nodes.push(StructuralNode {
                    id: next_id,
                    name: seg.name.clone(),
                    kind: StructuralNodeKind::Segment,
                    role: None,
                    parent_part: Some(part.name.clone()),
                    source_rule_refs: seg.source_rule_refs.clone(),
                });
                next_id += 1;
            }
        }

        Ok((nodes, index))
    }

    /// 构造边：每个 `SEGMENT` 一条 `PartOf`；`hub` / `extremity` part 内相邻段成对 `SymmetricWith`
    fn build_edges(
        rig: &CompiledRig,
        index: &NodeIndex,
    ) -> Result<Vec<StructuralEdge>, CompileError> {
        let mut edges: Vec<StructuralEdge> = Vec::new();
        for part in &rig.parts {
            let Some(&part_id) = index.part_ids.get(&part.name) else {
                return Err(CompileError::new(
                    CompileStage::DslToStructural,
                    "PART index out of sync",
                    part.name.clone(),
                ));
            };
            for seg in &part.segments {
                let key = (part.name.clone(), seg.name.clone());
                let Some(&seg_id) = index.segment_ids.get(&key) else {
                    return Err(CompileError::new(
                        CompileStage::DslToStructural,
                        "SEGMENT index out of sync",
                        format!("{}.{}", part.name, seg.name),
                    ));
                };
                edges.push(StructuralEdge {
                    from: seg_id,
                    to: part_id,
                    kind: StructuralEdgeKind::PartOf,
                });
            }
        }

        for part in &rig.parts {
            if !matches!(part.role, Some(PartRole::Hub | PartRole::Extremity)) {
                continue;
            }
            for pair in part.segments.windows(2) {
                let (Some(&from), Some(&to)) = (
                    index
                        .segment_ids
                        .get(&(part.name.clone(), pair[0].name.clone())),
                    index
                        .segment_ids
                        .get(&(part.name.clone(), pair[1].name.clone())),
                ) else {
                    return Err(CompileError::new(
                        CompileStage::DslToStructural,
                        "symmetry SEGMENT index out of sync",
                        part.name.clone(),
                    ));
                };
                edges.push(StructuralEdge {
                    from,
                    to,
                    kind: StructuralEdgeKind::SymmetricWith,
                });
            }
        }

        Ok(edges)
    }
}

// ==================== 第 2 段：Articulation Graph ====================

/// 关节图部件
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticulationPart {
    /// 部件名
    pub name: String,
    /// 部件角色
    pub role: PartRole,
    /// 规则引用
    pub source_rule_refs: Vec<String>,
}

/// 关节图段
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticulationSegment {
    /// 段名
    pub name: String,
    /// 所属部件名
    pub part: String,
    /// 规则引用
    pub source_rule_refs: Vec<String>,
}

/// 关节图关节（`UAI-UT-CASE-072`：类型与结构图标注**一一对应**）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticulationJoint {
    /// 关节名
    pub name: String,
    /// 关节类型
    pub joint_type: JointType,
    /// 所属部件名
    pub part: String,
    /// 锚定段名
    pub anchor_segment: Option<String>,
    /// 规则引用
    pub source_rule_refs: Vec<String>,
}

/// 关节图
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticulationGraph {
    /// 结构名
    pub name: String,
    /// 部件列表（声明顺序）
    pub parts: Vec<ArticulationPart>,
    /// 段列表（声明顺序）
    pub segments: Vec<ArticulationSegment>,
    /// 关节列表（声明顺序）
    pub joints: Vec<ArticulationJoint>,
    /// 规则引用并集
    pub source_rule_refs: Vec<String>,
}

/// 第 2 段编译器：Structural Graph → Articulation Graph
pub struct StructuralToArticulationCompiler;

impl StructuralToArticulationCompiler {
    /// 关节类型映射
    ///
    /// # Errors
    /// 关节引用了不存在的 part / 段，或段不属于该 part 时返回
    /// [`CompileStage::StructuralToArticulation`] 阶段错误。
    pub fn compile(graph: &StructuralGraph) -> Result<ArticulationGraph, CompileError> {
        let mut parts: Vec<ArticulationPart> = Vec::new();
        let mut segments: Vec<ArticulationSegment> = Vec::new();
        for node in &graph.nodes {
            match node.kind {
                StructuralNodeKind::Part => {
                    let role = node.role.ok_or_else(|| {
                        CompileError::new(
                            CompileStage::StructuralToArticulation,
                            "PART node carries no role",
                            node.name.clone(),
                        )
                    })?;
                    parts.push(ArticulationPart {
                        name: node.name.clone(),
                        role,
                        source_rule_refs: node.source_rule_refs.clone(),
                    });
                }
                StructuralNodeKind::Segment => {
                    let part = node.parent_part.clone().ok_or_else(|| {
                        CompileError::new(
                            CompileStage::StructuralToArticulation,
                            "SEGMENT node carries no parent part",
                            node.name.clone(),
                        )
                    })?;
                    segments.push(ArticulationSegment {
                        name: node.name.clone(),
                        part,
                        source_rule_refs: node.source_rule_refs.clone(),
                    });
                }
            }
        }

        let mut joints: Vec<ArticulationJoint> = Vec::new();
        for ann in &graph.joint_annotations {
            if graph.part_id(&ann.part).is_none() {
                return Err(CompileError::new(
                    CompileStage::StructuralToArticulation,
                    "joint references unknown PART",
                    ann.name.clone(),
                ));
            }
            if let Some(anchor) = &ann.anchor_segment {
                if graph.segment_node(&ann.part, anchor).is_none() {
                    return Err(CompileError::new(
                        CompileStage::StructuralToArticulation,
                        format!("joint anchor SEGMENT '{anchor}' not found in PART"),
                        ann.name.clone(),
                    ));
                }
            }
            joints.push(ArticulationJoint {
                name: ann.name.clone(),
                joint_type: ann.joint_type,
                part: ann.part.clone(),
                anchor_segment: ann.anchor_segment.clone(),
                source_rule_refs: ann.source_rule_refs.clone(),
            });
        }

        Ok(ArticulationGraph {
            name: graph.name.clone(),
            parts,
            segments,
            joints,
            source_rule_refs: graph.source_rule_refs.clone(),
        })
    }
}

// ==================== 第 3 段：Universal Rig Graph ====================

/// Rig 原语类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RigPrimitive {
    /// 骨骼（对应 `PART` / `SEGMENT`）
    Bone,
    /// 旋转关节
    Rotational,
    /// 铰接关节
    Hinge,
    /// 球形关节
    Ball,
    /// 滑动关节
    Slider,
    /// 固定（焊接）
    Fixed,
}

impl RigPrimitive {
    /// 原语标识字符串
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Bone => "bone",
            Self::Rotational => "rotational",
            Self::Hinge => "hinge",
            Self::Ball => "ball",
            Self::Slider => "slider",
            Self::Fixed => "fixed",
        }
    }

    /// 由关节类型取原语（一一对应）
    pub fn from_joint_type(joint_type: JointType) -> Self {
        match joint_type {
            JointType::Rotational => Self::Rotational,
            JointType::Hinge => Self::Hinge,
            JointType::Ball => Self::Ball,
            JointType::Slider => Self::Slider,
            JointType::Fixed => Self::Fixed,
        }
    }

    /// 是否为关节原语（非 `Bone`）
    pub fn is_joint(&self) -> bool {
        !matches!(self, Self::Bone)
    }
}

/// 关节缺省轴（无几何输入时的口径，见模块文档）
fn default_axis(joint_type: JointType) -> Vec3 {
    match joint_type {
        JointType::Hinge | JointType::Rotational | JointType::Fixed => Vec3::new(0.0, 1.0, 0.0),
        JointType::Ball => Vec3::new(0.0, 0.0, 1.0),
        JointType::Slider => Vec3::new(1.0, 0.0, 0.0),
    }
}

/// Rig 原语实例
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigInstance {
    /// 实例 ID（在图内唯一，从 0 递增）
    pub instance_id: u64,
    /// 原语类型
    pub kind: RigPrimitive,
    /// 实例名（part / segment / joint 名）
    pub name: String,
    /// 所属部件名
    pub part: String,
    /// 关节类型（仅关节原语有值）
    pub joint_type: Option<JointType>,
    /// 自由度
    pub dof: Dof,
    /// 位置（本段无几何输入，恒为原点）
    pub position: Vec3,
    /// 关节轴（仅关节原语有值）
    pub axis: Option<Vec3>,
    /// 规则引用（自身 ∪ 所属 part，去重保序；**恒非空**）
    pub source_rule_refs: Vec<String>,
}

/// Universal Rig Graph（`UAI-UT-CASE-073`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniversalRigGraph {
    /// 结构名
    pub name: String,
    /// 原语实例列表（part → segment → joint 顺序）
    pub instances: Vec<RigInstance>,
    /// 规则引用并集
    pub source_rule_refs: Vec<String>,
}

impl UniversalRigGraph {
    /// 关节实例列表（按 `instance_id` 升序）
    pub fn joint_instances(&self) -> Vec<&RigInstance> {
        self.instances
            .iter()
            .filter(|i| i.kind.is_joint())
            .collect()
    }

    /// 骨骼实例列表（按 `instance_id` 升序）
    pub fn bone_instances(&self) -> Vec<&RigInstance> {
        self.instances
            .iter()
            .filter(|i| i.kind == RigPrimitive::Bone)
            .collect()
    }
}

/// 去重追加（保持首次出现顺序）
fn push_unique(target: &mut Vec<String>, refs: &[String]) {
    for r in refs {
        if !target.contains(r) {
            target.push(r.clone());
        }
    }
}

/// 第 3 段编译器：Articulation Graph → Universal Rig Graph
pub struct ArticulationToRigCompiler;

impl ArticulationToRigCompiler {
    /// 原语实例化
    ///
    /// # Errors
    /// 关节 / 段引用未知 part、关节名重复、或实例最终无 `source_rule_refs`
    /// （`UAI-DD-DSL-005` 可追溯性）时返回 [`CompileStage::ArticulationToRig`] 阶段错误，
    /// **不产出**部分 Rig。
    pub fn compile(graph: &ArticulationGraph) -> Result<UniversalRigGraph, CompileError> {
        let mut part_refs: BTreeMap<&str, &Vec<String>> = BTreeMap::new();
        for part in &graph.parts {
            part_refs.insert(part.name.as_str(), &part.source_rule_refs);
        }

        let mut instances: Vec<RigInstance> = Vec::new();
        let mut next_id: u64 = 0;

        for part in &graph.parts {
            instances.push(Self::bone_instance(
                next_id,
                &part.name,
                &part.name,
                part_refs
                    .get(part.name.as_str())
                    .copied()
                    .unwrap_or(&Vec::new()),
                &part.source_rule_refs,
            )?);
            next_id += 1;
        }

        for seg in &graph.segments {
            let Some(parent_refs) = part_refs.get(seg.part.as_str()) else {
                return Err(CompileError::new(
                    CompileStage::ArticulationToRig,
                    "SEGMENT references unknown PART",
                    seg.name.clone(),
                ));
            };
            instances.push(Self::bone_instance(
                next_id,
                &seg.name,
                &seg.part,
                parent_refs,
                &seg.source_rule_refs,
            )?);
            next_id += 1;
        }

        let mut seen_joint_names: Vec<&str> = Vec::new();
        for joint in &graph.joints {
            if seen_joint_names.contains(&joint.name.as_str()) {
                return Err(CompileError::new(
                    CompileStage::ArticulationToRig,
                    "duplicate joint name",
                    joint.name.clone(),
                ));
            }
            seen_joint_names.push(joint.name.as_str());
            let Some(parent_refs) = part_refs.get(joint.part.as_str()) else {
                return Err(CompileError::new(
                    CompileStage::ArticulationToRig,
                    "joint references unknown PART",
                    joint.name.clone(),
                ));
            };
            let mut refs: Vec<String> = Vec::new();
            push_unique(&mut refs, &joint.source_rule_refs);
            push_unique(&mut refs, parent_refs);
            if refs.is_empty() {
                return Err(CompileError::new(
                    CompileStage::ArticulationToRig,
                    "joint has no source_rule_refs (UAI-DD-DSL-005 traceability)",
                    joint.name.clone(),
                ));
            }
            instances.push(RigInstance {
                instance_id: next_id,
                kind: RigPrimitive::from_joint_type(joint.joint_type),
                name: joint.name.clone(),
                part: joint.part.clone(),
                joint_type: Some(joint.joint_type),
                dof: Dof::from_joint_type(joint.joint_type),
                position: Vec3::new(0.0, 0.0, 0.0),
                axis: Some(default_axis(joint.joint_type)),
                source_rule_refs: refs,
            });
            next_id += 1;
        }

        Ok(UniversalRigGraph {
            name: graph.name.clone(),
            instances,
            source_rule_refs: graph.source_rule_refs.clone(),
        })
    }

    /// 构造骨骼实例（自身 refs ∪ part refs，恒非空）
    fn bone_instance(
        instance_id: u64,
        name: &str,
        part: &str,
        parent_refs: &[String],
        own_refs: &[String],
    ) -> Result<RigInstance, CompileError> {
        let mut refs: Vec<String> = Vec::new();
        push_unique(&mut refs, own_refs);
        push_unique(&mut refs, parent_refs);
        if refs.is_empty() {
            return Err(CompileError::new(
                CompileStage::ArticulationToRig,
                "bone has no source_rule_refs (UAI-DD-DSL-005 traceability)",
                name.to_string(),
            ));
        }
        Ok(RigInstance {
            instance_id,
            kind: RigPrimitive::Bone,
            name: name.to_string(),
            part: part.to_string(),
            joint_type: None,
            dof: Dof {
                translational: 0,
                rotational: 0,
            },
            position: Vec3::new(0.0, 0.0, 0.0),
            axis: None,
            source_rule_refs: refs,
        })
    }
}

// ==================== 第 4 段：导出器 ====================

/// FNV-1a 64 位单字节吸收
fn fnv1a(hash: u64, byte: u8) -> u64 {
    (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
}

/// Rig Graph 内容哈希（确定性，喂实例 ID / 原语 / 名字）
fn content_hash(rig: &UniversalRigGraph) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for inst in &rig.instances {
        for byte in inst.instance_id.to_le_bytes() {
            hash = fnv1a(hash, byte);
        }
        for byte in inst.kind.as_str().as_bytes() {
            hash = fnv1a(hash, *byte);
        }
        for byte in inst.name.as_bytes() {
            hash = fnv1a(hash, *byte);
        }
    }
    hash
}

/// Skeleton 导出器（`UAI-UT-CASE-074`）
pub struct SkeletonExporter;

impl SkeletonExporter {
    /// 从 Universal Rig Graph 导出 Skeleton
    ///
    /// 本段无几何输入：`position` / `head` / `tail` 恒为原点，`length` 恒 0，
    /// `parent` / `parent_joint` / `child_joint` 恒 `None` —— 层级与几何绑定由
    /// [`crate::rig`] 完成（见模块文档）。
    ///
    /// # Errors
    /// 实例 ID 重复、关节实例缺 `joint_type` / `axis` 时返回
    /// [`CompileStage::SkeletonExport`] 阶段错误。
    pub fn export(rig: &UniversalRigGraph) -> Result<Skeleton, CompileError> {
        let mut seen_ids: Vec<u64> = Vec::new();
        let mut joints: Vec<Joint> = Vec::new();
        let mut bones: Vec<Bone> = Vec::new();

        for inst in &rig.instances {
            if seen_ids.contains(&inst.instance_id) {
                return Err(CompileError::new(
                    CompileStage::SkeletonExport,
                    "duplicate instance_id",
                    inst.name.clone(),
                ));
            }
            seen_ids.push(inst.instance_id);

            if inst.kind == RigPrimitive::Bone {
                bones.push(Bone {
                    id: inst.instance_id,
                    name: inst.name.clone(),
                    parent_joint: None,
                    child_joint: None,
                    length: 0.0,
                    head: inst.position,
                    tail: inst.position,
                });
                continue;
            }

            let Some(joint_type) = inst.joint_type else {
                return Err(CompileError::new(
                    CompileStage::SkeletonExport,
                    "joint instance carries no joint_type",
                    inst.name.clone(),
                ));
            };
            let Some(axis) = inst.axis else {
                return Err(CompileError::new(
                    CompileStage::SkeletonExport,
                    "joint instance carries no axis",
                    inst.name.clone(),
                ));
            };
            joints.push(Joint {
                id: inst.instance_id,
                name: inst.name.clone(),
                position: inst.position,
                axis,
                dof: inst.dof,
                range_of_motion: RangeOfMotion::default_for(joint_type),
                parent: None,
                region_id: None,
                source_rule_refs: inst.source_rule_refs.clone(),
            });
        }

        joints.sort_by_key(|j| j.id);
        bones.sort_by_key(|b| b.id);

        Ok(Skeleton {
            id: content_hash(rig),
            name: rig.name.clone(),
            joints,
            bones,
            unresolved_names: Vec::new(),
            source_rule_refs: rig.source_rule_refs.clone(),
        })
    }
}

/// 蒙皮区域（`UAI-UT-CASE-077`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkinningRegion {
    /// 关联关节实例名（非空）
    pub joint_ref: String,
    /// 关联关节实例 ID
    pub joint_instance_id: u64,
    /// 该 region 覆盖的顶点索引（升序）
    pub vertices: Vec<usize>,
    /// 与 `vertices` 一一对应的权重
    pub weights: Vec<f32>,
}

/// 蒙皮估计结果
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkinningEstimate {
    /// 区域列表（按关节 `instance_id` 升序）
    pub regions: Vec<SkinningRegion>,
    /// mesh 顶点总数
    pub vertex_count: usize,
}

/// 每个顶点最多受影响的关节数（MVP 简化口径）
const SKINNING_K: usize = 2;

/// 反距离权重的平滑项
const SKINNING_EPSILON: f32 = 1.0e-6;

/// 蒙皮区域估计器（`UAI-UT-CASE-077` / `078`）
pub struct SkinningRegionEstimator;

impl SkinningRegionEstimator {
    /// 估计蒙皮区域与权重
    ///
    /// 输入 mesh 的非空性由 [`Mesh::new`] / [`Mesh::parse`] 保证（空顶点会被拒绝），
    /// 故本函数**不**重复校验顶点非空。
    ///
    /// # Errors
    /// Rig Graph 无关节实例时返回 [`CompileStage::SkinningEstimate`] 阶段错误。
    pub fn estimate(
        rig: &UniversalRigGraph,
        mesh: &Mesh,
    ) -> Result<SkinningEstimate, CompileError> {
        let joints = rig.joint_instances();
        if joints.is_empty() {
            return Err(CompileError::new(
                CompileStage::SkinningEstimate,
                "rig graph has no joint instances",
                rig.name.clone(),
            ));
        }

        let k = SKINNING_K.min(joints.len());
        let mut per_joint: Vec<(u64, String, Vec<usize>, Vec<f32>)> = joints
            .iter()
            .map(|j| (j.instance_id, j.name.clone(), Vec::new(), Vec::new()))
            .collect();

        for (index, vertex) in mesh.vertices.iter().enumerate() {
            let mut ranked: Vec<(f32, usize)> = joints
                .iter()
                .enumerate()
                .map(|(slot, joint)| ((vertex - joint.position).norm(), slot))
                .collect();
            ranked.sort_by(|a, b| {
                a.0.total_cmp(&b.0)
                    .then(joints[a.1].instance_id.cmp(&joints[b.1].instance_id))
            });
            ranked.truncate(k);

            let mut raw: Vec<f32> = ranked
                .iter()
                .map(|(dist, _)| 1.0 / (dist + SKINNING_EPSILON))
                .collect();
            let sum: f32 = raw.iter().sum();
            if !sum.is_finite() || sum <= 0.0 {
                let uniform = 1.0 / f32::from(u16::try_from(k).unwrap_or(1));
                raw = vec![uniform; ranked.len()];
            } else {
                for value in &mut raw {
                    *value /= sum;
                }
            }

            for ((_, slot), weight) in ranked.iter().zip(raw.iter()) {
                let entry = &mut per_joint[*slot];
                entry.2.push(index);
                entry.3.push(*weight);
            }
        }

        let mut regions: Vec<SkinningRegion> = per_joint
            .into_iter()
            .map(|(instance_id, name, vertices, weights)| SkinningRegion {
                joint_ref: name,
                joint_instance_id: instance_id,
                vertices,
                weights,
            })
            .collect();
        regions.sort_by_key(|r| r.joint_instance_id);

        Ok(SkinningEstimate {
            regions,
            vertex_count: mesh.vertices.len(),
        })
    }
}

/// 约束描述（`UAI-UT-CASE-079`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Constraint {
    /// 关联关节实例名
    pub joint_ref: String,
    /// 约束类型（关节原语）
    pub constraint_type: RigPrimitive,
    /// 关节轴
    pub axis: [f32; 3],
    /// 下限
    pub lower_limit: f32,
    /// 上限
    pub upper_limit: f32,
}

/// 约束导出器（`UAI-UT-CASE-079`）
pub struct ConstraintExporter;

impl ConstraintExporter {
    /// 导出关节约束
    ///
    /// `axis` 取实例轴；`lower_limit` / `upper_limit` 取
    /// [`RangeOfMotion::default_for`]（DSL 无 axis / limits 语法，见 BACKLOG B-31）。
    ///
    /// # Errors
    /// 关节实例缺 `joint_type` / `axis`、或下限大于上限时返回
    /// [`CompileStage::ConstraintExport`] 阶段错误。
    pub fn export(rig: &UniversalRigGraph) -> Result<Vec<Constraint>, CompileError> {
        let mut out: Vec<Constraint> = Vec::new();
        for inst in rig.joint_instances() {
            let Some(joint_type) = inst.joint_type else {
                return Err(CompileError::new(
                    CompileStage::ConstraintExport,
                    "joint instance carries no joint_type",
                    inst.name.clone(),
                ));
            };
            let Some(axis) = inst.axis else {
                return Err(CompileError::new(
                    CompileStage::ConstraintExport,
                    "joint instance carries no axis",
                    inst.name.clone(),
                ));
            };
            let range = RangeOfMotion::default_for(joint_type);
            if range.min > range.max {
                return Err(CompileError::new(
                    CompileStage::ConstraintExport,
                    "lower_limit exceeds upper_limit",
                    inst.name.clone(),
                ));
            }
            out.push(Constraint {
                joint_ref: inst.name.clone(),
                constraint_type: inst.kind,
                axis: [axis.x, axis.y, axis.z],
                lower_limit: range.min,
                upper_limit: range.max,
            });
        }
        Ok(out)
    }
}

// ==================== 链式入口 ====================

/// 四段链式编译（1 → 2 → 3），任一段失败即返回 [`CompileError`]
///
/// # Errors
/// 见各段编译器的 `# Errors`。
pub fn compile_rig(rig: &CompiledRig) -> Result<UniversalRigGraph, CompileError> {
    let structural = DslToStructuralGraphCompiler::compile(rig)?;
    let articulation = StructuralToArticulationCompiler::compile(&structural)?;
    ArticulationToRigCompiler::compile(&articulation)
}

/// 由 DSL 文本直编 Universal Rig Graph
///
/// DSL 解析 / 语义校验失败也归入 [`CompileStage::DslToStructural`]（第 1 段之前置）。
///
/// # Errors
/// 见 [`compile_rig`] 与 [`crate::dsl::compile_dsl`]。
pub fn compile_dsl_text(text: &str) -> Result<UniversalRigGraph, CompileError> {
    let compiled = crate::dsl::compile_dsl(text)
        .map_err(|e| CompileError::new(CompileStage::DslToStructural, e.to_string(), "<dsl>"))?;
    compile_rig(&compiled)
}

// ==================== golden 快照（CASE-080） ====================

/// 四段编译的**完整产物**快照（`UAI-UT-CASE-080`）
///
/// 字段顺序即序列化顺序；所有内部容器均为 `Vec` / `BTreeMap`（无 `HashMap`），
/// 且不含时间戳 / 随机数 ⇒ **跨平台字节级一致**（`UAI-FR-DSL-003` 确定性）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigSnapshot {
    /// 第 1 段产物
    pub structural: StructuralGraph,
    /// 第 2 段产物
    pub articulation: ArticulationGraph,
    /// 第 3 段产物
    pub rig: UniversalRigGraph,
    /// 第 4 段：Skeleton
    pub skeleton: Skeleton,
    /// 第 4 段：Constraints
    pub constraints: Vec<Constraint>,
}

/// 端到端编译并序列化为**规范化 JSON**（golden 快照）
///
/// 浮点确定性：本快照中的浮点全部来自编译期常量（原点、`RangeOfMotion::default_for`
/// 的 `±π/2` / `±π`、缺省轴分量），不经过任何平台相关的三角函数或累加；
/// `serde_json` 以 ryu 输出最短可往返表示 ⇒ 同一输入在不同平台产出相同字节。
///
/// # Errors
/// 任一编译子阶段失败返回对应阶段的 [`CompileError`]；序列化失败返回
/// [`CompileStage::Snapshot`] 阶段错误。
pub fn compile_snapshot(text: &str) -> Result<String, CompileError> {
    let compiled = crate::dsl::compile_dsl(text)
        .map_err(|e| CompileError::new(CompileStage::DslToStructural, e.to_string(), "<dsl>"))?;
    let structural = DslToStructuralGraphCompiler::compile(&compiled)?;
    let articulation = StructuralToArticulationCompiler::compile(&structural)?;
    let rig = ArticulationToRigCompiler::compile(&articulation)?;
    let skeleton = SkeletonExporter::export(&rig)?;
    let constraints = ConstraintExporter::export(&rig)?;
    let snapshot = RigSnapshot {
        structural,
        articulation,
        rig,
        skeleton,
        constraints,
    };
    serde_json::to_string_pretty(&snapshot).map_err(|e| {
        CompileError::new(
            CompileStage::Snapshot,
            format!("snapshot serialization failed: {e}"),
            "<snapshot>",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 夹具目录（相对**仓库根**）
    const FIXTURE_DIR: &str = "tests/fixtures/dsl";

    /// 读取 DSL 夹具（**缺失即测试失败**，不做内联回退）
    fn fixture(name: &str) -> String {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let candidates = [
            manifest.join(FIXTURE_DIR).join(name),
            manifest.join("..").join(FIXTURE_DIR).join(name),
        ];
        for path in &candidates {
            if let Ok(text) = std::fs::read_to_string(path) {
                return text;
            }
        }
        panic!(
            "DSL fixture '{name}' not found; looked in: {}",
            candidates
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    /// 编译夹具到 Universal Rig Graph
    fn arm_rig() -> UniversalRigGraph {
        compile_dsl_text(&fixture("valid_arm_with_hinge.dsl")).expect("fixture must compile")
    }

    /// 构造一个带真实几何的 Rig Graph（关节位置各不相同）
    fn positioned_rig() -> UniversalRigGraph {
        let instance = |id: u64, name: &str, joint_type: JointType, x: f32| RigInstance {
            instance_id: id,
            kind: RigPrimitive::from_joint_type(joint_type),
            name: name.to_string(),
            part: "p".to_string(),
            joint_type: Some(joint_type),
            dof: Dof::from_joint_type(joint_type),
            position: Vec3::new(x, 0.0, 0.0),
            axis: Some(default_axis(joint_type)),
            source_rule_refs: vec!["rule-x".to_string()],
        };
        UniversalRigGraph {
            name: "positioned".to_string(),
            instances: vec![
                instance(0, "j0", JointType::Hinge, 0.0),
                instance(1, "j1", JointType::Ball, 10.0),
                instance(2, "j2", JointType::Fixed, 20.0),
            ],
            source_rule_refs: vec!["rule-x".to_string()],
        }
    }

    /// 三顶点 mesh（分别贴近 j0 / j1 / j2）
    fn three_vertex_mesh() -> Mesh {
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(10.0, 0.0, 0.0);
        let v2 = Vec3::new(20.0, 0.0, 0.0);
        Mesh::new(
            vec![v0, v1, v2],
            vec![crate::mesh::Triangle::new(v0, v1, v2)],
        )
        .expect("test mesh must be valid")
    }

    /// CASE-071：节点数 = PART + SEGMENT；边只有 `PartOf` + `SymmetricWith`
    #[test]
    fn test_case_071_dsl_to_structural_graph() {
        let compiled = crate::dsl::compile_dsl(&fixture("valid_arm_with_hinge.dsl"))
            .expect("fixture must compile");
        let graph = DslToStructuralGraphCompiler::compile(&compiled).expect("stage 1 must succeed");

        let part_count = compiled.parts.len();
        let segment_count: usize = compiled.parts.iter().map(|p| p.segments.len()).sum();
        assert_eq!(graph.nodes.len(), part_count + segment_count);
        assert_eq!(part_count, 3);
        assert_eq!(segment_count, 5);

        // 每个 SEGMENT 一条 PartOf
        assert_eq!(graph.edge_count(StructuralEdgeKind::PartOf), segment_count);
        // hand 是 extremity，含 2 段 ⇒ 1 条对称边
        assert_eq!(graph.edge_count(StructuralEdgeKind::SymmetricWith), 1);
        assert_eq!(graph.edges.len(), 6);

        // 边种类集合必须恰好是 {PartOf, SymmetricWith}
        for edge in &graph.edges {
            assert!(matches!(
                edge.kind,
                StructuralEdgeKind::PartOf | StructuralEdgeKind::SymmetricWith
            ));
        }

        // PartOf 方向：from 是 SEGMENT，to 是其 PART
        let part_id = graph.part_id("hand").expect("hand part must exist");
        let palm = graph
            .segment_node("hand", "palm")
            .expect("palm segment must exist");
        assert!(graph
            .edges
            .iter()
            .any(|e| e.kind == StructuralEdgeKind::PartOf && e.from == palm.id && e.to == part_id));

        // 关节标注不占节点
        assert_eq!(graph.joint_annotations.len(), 3);
    }

    /// CASE-072：关节类型映射一一对应
    #[test]
    fn test_case_072_structural_to_articulation_type_mapping() {
        let compiled = crate::dsl::compile_dsl(&fixture("valid_arm_with_hinge.dsl"))
            .expect("fixture must compile");
        let structural = DslToStructuralGraphCompiler::compile(&compiled).expect("stage 1");
        let articulation = StructuralToArticulationCompiler::compile(&structural).expect("stage 2");

        assert_eq!(
            articulation.joints.len(),
            structural.joint_annotations.len()
        );
        for (joint, ann) in articulation
            .joints
            .iter()
            .zip(structural.joint_annotations.iter())
        {
            assert_eq!(joint.joint_type, ann.joint_type);
            assert_eq!(joint.name, ann.name);
            assert_eq!(joint.part, ann.part);
        }

        let types: Vec<JointType> = articulation.joints.iter().map(|j| j.joint_type).collect();
        assert!(types.contains(&JointType::Hinge));
        assert!(types.contains(&JointType::Ball));
        assert!(types.contains(&JointType::Fixed));
    }

    /// CASE-073：实例 ID 唯一、类型正确
    #[test]
    fn test_case_073_rig_instances_unique_and_typed() {
        let rig = arm_rig();

        let mut ids: Vec<u64> = rig.instances.iter().map(|i| i.instance_id).collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total, "instance_id must be unique");

        // 3 part + 5 segment + 3 joint
        assert_eq!(rig.bone_instances().len(), 8);
        assert_eq!(rig.joint_instances().len(), 3);

        for inst in rig.joint_instances() {
            let joint_type = inst
                .joint_type
                .expect("joint instance must carry joint_type");
            assert_eq!(inst.kind, RigPrimitive::from_joint_type(joint_type));
        }
        assert!(rig
            .joint_instances()
            .iter()
            .any(|i| i.kind == RigPrimitive::Hinge));
        assert!(rig
            .joint_instances()
            .iter()
            .any(|i| i.kind == RigPrimitive::Ball));
        assert!(rig
            .joint_instances()
            .iter()
            .any(|i| i.kind == RigPrimitive::Fixed));
    }

    /// CASE-074：SkeletonExporter 产出 MVP 子集
    #[test]
    fn test_case_074_skeleton_export_mvp_subset() {
        let rig = arm_rig();
        let skeleton = SkeletonExporter::export(&rig).expect("export must succeed");

        assert_eq!(skeleton.bones.len(), 8);
        assert_eq!(skeleton.joints.len(), 3);
        assert!(skeleton.unresolved_names.is_empty());

        let dofs: Vec<u32> = skeleton.joints.iter().map(|j| j.dof.total()).collect();
        // hinge(1) / ball(3) / fixed(0)
        assert!(dofs.contains(&1));
        assert!(dofs.contains(&3));
        assert!(dofs.contains(&0));

        // 骨架 ID 必须由内容决定（两次导出同值）
        let again = SkeletonExporter::export(&rig).expect("export must succeed");
        assert_eq!(skeleton.id, again.id);
    }

    /// CASE-075：第 3 段引用无效 ⇒ `Err(CompileError{stage, reason, dsl_fragment_ref})`，无部分 Rig
    #[test]
    fn test_case_075_invalid_ref_yields_compile_error_and_no_partial_rig() {
        let articulation = ArticulationGraph {
            name: "broken".to_string(),
            parts: vec![ArticulationPart {
                name: "trunk".to_string(),
                role: PartRole::Trunk,
                source_rule_refs: vec!["rule-a".to_string()],
            }],
            segments: Vec::new(),
            joints: vec![ArticulationJoint {
                name: "trunk.0".to_string(),
                joint_type: JointType::Hinge,
                part: "ghost".to_string(),
                anchor_segment: None,
                source_rule_refs: vec!["rule-a".to_string()],
            }],
            source_rule_refs: vec!["rule-a".to_string()],
        };

        let err = ArticulationToRigCompiler::compile(&articulation)
            .expect_err("unknown PART reference must fail");
        assert_eq!(err.stage, CompileStage::ArticulationToRig);
        assert_eq!(err.dsl_fragment_ref, "trunk.0");
        assert!(err.reason.contains("unknown PART"));
        assert!(err.to_string().contains("articulation_to_rig"));
    }

    /// CASE-075 补：第 2 段锚定段无效同样返回结构化错误
    #[test]
    fn test_case_075_stage2_unknown_anchor_fails() {
        let compiled = crate::dsl::compile_dsl(&fixture("valid_arm_with_hinge.dsl"))
            .expect("fixture must compile");
        let mut structural = DslToStructuralGraphCompiler::compile(&compiled).expect("stage 1");
        structural.joint_annotations[0].anchor_segment = Some("nope".to_string());

        let err = StructuralToArticulationCompiler::compile(&structural)
            .expect_err("unknown anchor must fail");
        assert_eq!(err.stage, CompileStage::StructuralToArticulation);
        assert!(err.reason.contains("anchor SEGMENT"));
    }

    /// CASE-076：RigGraph 每个节点继承非空 `source_rule_refs`
    #[test]
    fn test_case_076_every_node_carries_source_rule_refs() {
        let rig = arm_rig();
        for inst in &rig.instances {
            assert!(
                !inst.source_rule_refs.is_empty(),
                "instance '{}' must carry source_rule_refs",
                inst.name
            );
        }
    }

    /// CASE-076 补：节点自身无 refs 且所属 part 也无 refs ⇒ 拒绝编译
    #[test]
    fn test_case_076_missing_refs_is_rejected() {
        let articulation = ArticulationGraph {
            name: "no_refs".to_string(),
            parts: vec![ArticulationPart {
                name: "trunk".to_string(),
                role: PartRole::Trunk,
                source_rule_refs: Vec::new(),
            }],
            segments: Vec::new(),
            joints: Vec::new(),
            source_rule_refs: Vec::new(),
        };
        let err = ArticulationToRigCompiler::compile(&articulation)
            .expect_err("missing source_rule_refs must fail");
        assert_eq!(err.stage, CompileStage::ArticulationToRig);
        assert!(err.reason.contains("source_rule_refs"));
    }

    /// CASE-077：每个 region 关联关节，且覆盖全部顶点（无 orphan）
    #[test]
    fn test_case_077_regions_cover_all_vertices() {
        let rig = positioned_rig();
        let mesh = three_vertex_mesh();
        let estimate =
            SkinningRegionEstimator::estimate(&rig, &mesh).expect("estimate must succeed");

        assert_eq!(estimate.vertex_count, 3);
        assert!(!estimate.regions.is_empty());
        for region in &estimate.regions {
            assert!(!region.joint_ref.is_empty());
            assert_eq!(region.vertices.len(), region.weights.len());
        }

        let mut covered: Vec<usize> = estimate
            .regions
            .iter()
            .flat_map(|r| r.vertices.iter().copied())
            .collect();
        covered.sort_unstable();
        covered.dedup();
        assert_eq!(covered, vec![0, 1, 2], "every vertex must be covered");
    }

    /// CASE-078：每顶点权重和 ≈ 1.0，权重 ∈ [0, 1]
    #[test]
    fn test_case_078_weights_normalized() {
        let rig = positioned_rig();
        let mesh = three_vertex_mesh();
        let estimate =
            SkinningRegionEstimator::estimate(&rig, &mesh).expect("estimate must succeed");

        for vertex in 0..estimate.vertex_count {
            let mut sum = 0.0_f32;
            for region in &estimate.regions {
                for (index, weight) in region.vertices.iter().zip(region.weights.iter()) {
                    if *index == vertex {
                        assert!((0.0..=1.0).contains(weight), "weight {weight} out of [0,1]");
                        sum += *weight;
                    }
                }
            }
            assert!(
                (sum - 1.0).abs() <= 0.01,
                "vertex {vertex} weight sum {sum} must be ~1.0"
            );
        }
    }

    /// CASE-078 补：反距离确实生效 —— 贴近 j0 的顶点对 j0 权重更高
    #[test]
    fn test_case_078_inverse_distance_is_effective() {
        let rig = positioned_rig();
        let mesh = three_vertex_mesh();
        let estimate =
            SkinningRegionEstimator::estimate(&rig, &mesh).expect("estimate must succeed");

        let weight_of = |vertex: usize, joint: &str| -> f32 {
            estimate
                .regions
                .iter()
                .filter(|r| r.joint_ref == joint)
                .flat_map(|r| {
                    r.vertices
                        .iter()
                        .zip(r.weights.iter())
                        .filter(|(index, _)| **index == vertex)
                        .map(|(_, weight)| *weight)
                })
                .sum()
        };

        let near = weight_of(0, "j0");
        let far = weight_of(0, "j2");
        assert!(
            near > far,
            "vertex near j0 must weigh j0 ({near}) more than j2 ({far})"
        );
    }

    /// CASE-079：ConstraintExporter 产出完整 Constraint，limits 取 `default_for`
    #[test]
    fn test_case_079_constraint_export() {
        let rig = arm_rig();
        let constraints = ConstraintExporter::export(&rig).expect("export must succeed");

        assert_eq!(constraints.len(), 3);
        for constraint in &constraints {
            assert!(!constraint.joint_ref.is_empty());
            assert!(constraint.constraint_type.is_joint());
            assert!(constraint.lower_limit <= constraint.upper_limit);

            let inst = rig
                .joint_instances()
                .into_iter()
                .find(|i| i.name == constraint.joint_ref)
                .expect("constraint must reference a joint instance");
            let joint_type = inst.joint_type.expect("joint type");
            let expected = RangeOfMotion::default_for(joint_type);
            assert!((constraint.lower_limit - expected.min).abs() < 1.0e-6);
            assert!((constraint.upper_limit - expected.max).abs() < 1.0e-6);
            let axis = inst.axis.expect("axis");
            assert!((constraint.axis[0] - axis.x).abs() < 1.0e-6);
            assert!((constraint.axis[1] - axis.y).abs() < 1.0e-6);
            assert!((constraint.axis[2] - axis.z).abs() < 1.0e-6);
        }

        // hinge 缺省范围 -π/2 .. π/2
        let hinge = constraints
            .iter()
            .find(|c| c.constraint_type == RigPrimitive::Hinge)
            .expect("hinge constraint must exist");
        assert!((hinge.lower_limit + std::f32::consts::FRAC_PI_2).abs() < 1.0e-6);
        assert!((hinge.upper_limit - std::f32::consts::FRAC_PI_2).abs() < 1.0e-6);
    }

    /// 确定性：同一输入两次编译结果逐字段相同
    #[test]
    fn test_compile_is_deterministic() {
        let text = fixture("valid_arm_with_hinge.dsl");
        let first = compile_dsl_text(&text).expect("first compile");
        let second = compile_dsl_text(&text).expect("second compile");
        assert_eq!(first, second);

        let est_a =
            SkinningRegionEstimator::estimate(&first, &three_vertex_mesh()).expect("estimate a");
        let est_b =
            SkinningRegionEstimator::estimate(&second, &three_vertex_mesh()).expect("estimate b");
        assert_eq!(est_a, est_b);
    }

    /// DSL 文本不合法 ⇒ 第 1 段之前的结构化错误
    #[test]
    fn test_invalid_dsl_text_is_reported_as_compile_error() {
        let err = compile_dsl_text("STRUCTURE broken {").expect_err("invalid DSL must fail");
        assert_eq!(err.stage, CompileStage::DslToStructural);
        assert_eq!(err.dsl_fragment_ref, "<dsl>");
    }

    /// 无关节实例 ⇒ 蒙皮估计失败（不产出空估计）
    #[test]
    fn test_skinning_rejects_jointless_rig() {
        let jointless = UniversalRigGraph {
            name: "jointless".to_string(),
            instances: vec![RigInstance {
                instance_id: 0,
                kind: RigPrimitive::Bone,
                name: "b".to_string(),
                part: "p".to_string(),
                joint_type: None,
                dof: Dof {
                    translational: 0,
                    rotational: 0,
                },
                position: Vec3::new(0.0, 0.0, 0.0),
                axis: None,
                source_rule_refs: vec!["r".to_string()],
            }],
            source_rule_refs: vec!["r".to_string()],
        };
        let err = SkinningRegionEstimator::estimate(&jointless, &three_vertex_mesh())
            .expect_err("jointless rig must fail");
        assert_eq!(err.stage, CompileStage::SkinningEstimate);
    }

    /// [`SkeletonExporter`]：重复 `instance_id` 必须报错
    #[test]
    fn test_skeleton_export_rejects_duplicate_instance_id() {
        let mut rig = positioned_rig();
        rig.instances[1].instance_id = rig.instances[0].instance_id;
        let err = SkeletonExporter::export(&rig).expect_err("duplicate id must fail");
        assert_eq!(err.stage, CompileStage::SkeletonExport);
    }

    // ==================== CASE-080 golden snapshot ====================

    /// golden 夹具目录（相对**仓库根**）
    const GOLDEN_DIR: &str = "tests/fixtures/golden";

    /// golden 文件路径（缺失即测试失败，不做内联回退）
    fn golden_path(name: &str) -> std::path::PathBuf {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let candidates = [
            manifest.join(GOLDEN_DIR).join(name),
            manifest.join("..").join(GOLDEN_DIR).join(name),
        ];
        for path in &candidates {
            if path.exists() {
                return path.clone();
            }
        }
        panic!(
            "golden file '{name}' not found; looked in: {}",
            candidates
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    /// CASE-080：端到端编译产物与提交的 baseline **字节级一致**
    ///
    /// 基线更新**不是**默认路径：仅当显式设置 `UAI_UPDATE_GOLDEN=1` 时才重写基线文件
    /// （重写后仍走同一条断言），常规 CI 路径只比对、不写。
    #[test]
    fn test_case_080_golden_snapshot_matches_baseline() {
        let text = std::fs::read_to_string(golden_path("standard_human_arm.dsl"))
            .expect("golden DSL input must be readable");
        let actual = compile_snapshot(&text).expect("golden compile must succeed");
        let baseline_path = golden_path("standard_human_arm.snapshot.json");

        if matches!(std::env::var("UAI_UPDATE_GOLDEN").as_deref(), Ok("1")) {
            std::fs::write(&baseline_path, &actual).expect("baseline must be writable");
        }

        let baseline =
            std::fs::read_to_string(&baseline_path).expect("baseline snapshot must be readable");
        assert_eq!(
            actual, baseline,
            "golden snapshot drift —— 若为**预期**变更，用 UAI_UPDATE_GOLDEN=1 重写基线并**逐行审阅 diff**"
        );
    }

    /// CASE-080 补：同一输入两次快照**逐字节相同**（`UAI-FR-DSL-003` 确定性）
    #[test]
    fn test_case_080_snapshot_is_byte_deterministic() {
        let text = std::fs::read_to_string(golden_path("standard_human_arm.dsl"))
            .expect("golden DSL input must be readable");
        let first = compile_snapshot(&text).expect("first snapshot");
        let second = compile_snapshot(&text).expect("second snapshot");
        assert_eq!(first.as_bytes(), second.as_bytes());
    }

    /// CASE-080 补：快照必须包含四段的**全部**产物（防「只快照了一部分」的假基线）
    #[test]
    fn test_case_080_snapshot_covers_all_four_stages() {
        let text = std::fs::read_to_string(golden_path("standard_human_arm.dsl"))
            .expect("golden DSL input must be readable");
        let snapshot = compile_snapshot(&text).expect("snapshot must compile");
        let value: serde_json::Value =
            serde_json::from_str(&snapshot).expect("snapshot must be valid JSON");
        let object = value.as_object().expect("snapshot must be a JSON object");
        for key in [
            "structural",
            "articulation",
            "rig",
            "skeleton",
            "constraints",
        ] {
            assert!(
                object.contains_key(key),
                "snapshot must carry stage product '{key}'"
            );
        }

        // 结构图节点数 = 4 PART + 7 SEGMENT
        let nodes = object["structural"]["nodes"]
            .as_array()
            .expect("structural.nodes must be an array");
        assert_eq!(nodes.len(), 11);
        // 边 = 7 条 PartOf + 2 条 SymmetricWith（shoulder=hub、hand=extremity 各 1 对）
        let edges = object["structural"]["edges"]
            .as_array()
            .expect("structural.edges must be an array");
        assert_eq!(edges.len(), 9);
        // 实例 = 4 part bone + 7 segment bone + 4 关节
        let instances = object["rig"]["instances"]
            .as_array()
            .expect("rig.instances must be an array");
        assert_eq!(instances.len(), 15);
        // 关节 4 个（ball / hinge / hinge / fixed）
        let joints = instances.iter().filter(|i| i["kind"] != "Bone").count();
        assert_eq!(joints, 4);
        // 约束与关节一一对应
        let constraints = object["constraints"]
            .as_array()
            .expect("constraints must be an array");
        assert_eq!(constraints.len(), 4);
    }
}
