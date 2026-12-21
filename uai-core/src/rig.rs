//! # Rig 结果导出（`UAI-BD-FUNC-011`）
//!
//! 把 **DSL 编译产物**（[`crate::dsl::CompiledRig`]）与**拓扑图**、
//! **结构分区图**（[`crate::partition::StructuralPartGraph`]）合成
//! **Universal Rig 的 Skeleton 子集**：关节（位置 / 轴 / DOF / 活动范围）、
//! 骨骼（父子链）与规则引用。
//!
//! 依据 `UAI-FR-RIG-003~006`（Rig 结果输出范围分级，附录 A.2 MVP 子集）与
//! `UAI-BD-FUNC-011`（"将 Universal Rig Graph 导出为 Skeleton"）。
//!
//! ## 命名约定（本实现的**明确口径**）
//!
//! DSL 的 `PART` / `SEGMENT` 标识符与拓扑图节点 ID 的对应关系：
//!
//! | DSL 标识符 | 含义 | 拓扑节点 ID |
//! |---|---|---|
//! | `part_<region_id>` | 结构分区中的一个区域 | 区域 ID（`StructuralPartGraph`） |
//! | `seg_<node_id>` | 区域内的图节点 | `TopologyGraph` 的 `NodeId` |
//!
//! `JOINT` 在 DSL 中**没有标识符**（语法为 `JOINT <joint_type>`），
//! 其身份由位置决定：`CompiledJoint.name == "<part>.<joint_index>"`。
//!
//! ## 活动范围（Range of Motion）口径
//!
//! MVP 阶段没有真实关节限位数据，按关节类型给出**保守缺省**：
//!
//! | 关节类型 | 范围（弧度） |
//! |---|---|
//! | `fixed` | `0.0 .. 0.0` |
//! | `rotational` / `hinge` | `-π/2 .. π/2` |
//! | `ball` | `-π .. π` |
//! | `slider` | `0.0 .. 1.0`（归一化行程） |
//!
//! 这些是**缺省值**而非测量值；一旦有真实限位数据，应由外部覆盖。

#![allow(dead_code)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::dsl::CompiledRig;
use crate::error::UaiError;
use crate::mesh::Vec3;
use crate::partition::StructuralPartGraph;
use crate::rig_types::{Dof, JointType};
use crate::topology::{NodeId, TopologyGraph};

/// 关节活动范围（弧度）
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RangeOfMotion {
    /// 最小值（弧度）
    pub min: f32,
    /// 最大值（弧度）
    pub max: f32,
}

impl RangeOfMotion {
    /// 按关节类型取缺省范围
    pub fn default_for(joint_type: JointType) -> Self {
        let (min, max) = match joint_type {
            JointType::Fixed => (0.0, 0.0),
            JointType::Rotational | JointType::Hinge => {
                (-std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2)
            }
            JointType::Ball => (-std::f32::consts::PI, std::f32::consts::PI),
            JointType::Slider => (0.0, 1.0),
        };
        Self { min, max }
    }
}

/// 导出后的关节
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Joint {
    /// 关节 ID（在骨架内唯一，从 0 递增）
    pub id: u64,
    /// 关节名（来自 DSL 的 part 序位）
    pub name: String,
    /// 世界位置
    pub position: Vec3,
    /// 关节轴（单位向量）
    pub axis: Vec3,
    /// 自由度
    pub dof: Dof,
    /// 活动范围
    pub range_of_motion: RangeOfMotion,
    /// 父关节 ID（根关节为 `None`）
    pub parent: Option<u64>,
    /// 所属区域 ID
    pub region_id: Option<u64>,
    /// 触发的规则引用（`UAI-DD-DSL-005`）
    pub source_rule_refs: Vec<String>,
}

/// 导出后的骨骼
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bone {
    /// 骨骼 ID
    pub id: u64,
    /// 骨骼名
    pub name: String,
    /// 父关节 ID
    pub parent_joint: Option<u64>,
    /// 子关节 ID
    pub child_joint: Option<u64>,
    /// 骨骼长度
    pub length: f32,
    /// 骨骼头位置
    pub head: Vec3,
    /// 骨骼尾位置
    pub tail: Vec3,
}

/// 导出的骨架
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Skeleton {
    /// 骨架 ID（内容哈希，见 [`crate::pipeline`]）
    pub id: u64,
    /// 骨架名
    pub name: String,
    /// 关节列表（按 ID 升序）
    pub joints: Vec<Joint>,
    /// 骨骼列表（按 ID 升序）
    pub bones: Vec<Bone>,
    /// **未能解析到拓扑节点**的 DSL 标识符（诊断用，不阻断导出）
    pub unresolved_names: Vec<String>,
    /// 规则引用并集
    pub source_rule_refs: Vec<String>,
}

impl Skeleton {
    /// 关节数
    pub fn joint_count(&self) -> usize {
        self.joints.len()
    }

    /// 骨骼数
    pub fn bone_count(&self) -> usize {
        self.bones.len()
    }

    /// 总自由度
    pub fn total_dof(&self) -> u32 {
        self.joints.iter().map(|j| j.dof.total()).sum()
    }

    /// 根关节（父为 `None` 的关节）
    pub fn root_joints(&self) -> Vec<&Joint> {
        self.joints.iter().filter(|j| j.parent.is_none()).collect()
    }
}

/// 从 DSL 标识符解析拓扑节点 ID（`seg_12` → `12`）
fn parse_node_id(name: &str) -> Option<NodeId> {
    name.strip_prefix("seg_")
        .and_then(|rest| rest.parse::<NodeId>().ok())
}

/// 从 DSL 标识符解析区域 ID（`part_3` → `3`）
fn parse_region_id(name: &str) -> Option<u64> {
    name.strip_prefix("part_")
        .and_then(|rest| rest.parse::<u64>().ok())
}

/// 导出骨架
///
/// # Errors
/// 拓扑图与分区图不一致（分区引用了不存在的节点）时返回
/// [`UaiError::JointInferenceFailed`]。
///
/// **确定性**：相同输入 → 相同输出（关节按 (part 序位, joint 序位) 排序）。
pub fn export_skeleton(
    compiled: &CompiledRig,
    graph: &TopologyGraph,
    part_graph: &StructuralPartGraph,
) -> Result<Skeleton, UaiError> {
    let mut unresolved_names: Vec<String> = Vec::new();
    let mut joints: Vec<Joint> = Vec::new();
    let mut next_joint_id = 0u64;

    // 区域 → 关节列表（用于建立父子关系）
    let mut joints_by_region: BTreeMap<u64, Vec<u64>> = BTreeMap::new();

    for part in &compiled.parts {
        let region_id = parse_region_id(&part.name);
        // 关节挂在该 part 的**最后一个 SEGMENT** 上（与 DSL 语义一致：
        // JOINT 必须跟在 SEGMENT 之后）。
        let segment = part.segments.last();
        let node_id = segment.and_then(|s| parse_node_id(&s.name));
        let node = node_id.and_then(|id| graph.nodes.get(&id));

        let Some(node) = node else {
            // 解析不到拓扑节点：记录并跳过该 part 的关节（不静默丢弃）。
            if let Some(seg) = segment {
                unresolved_names.push(seg.name.clone());
            } else {
                unresolved_names.push(part.name.clone());
            }
            continue;
        };

        let position = node.position;
        let axis = node.normal.unwrap_or_else(|| {
            let positions: Vec<Vec3> = graph.nodes.values().map(|n| n.position).collect();
            crate::topology::principal_axes(&positions).map_or(Vec3::z(), |a| a.directions[0])
        });

        for (index, joint) in part_joints(compiled, &part.name).into_iter().enumerate() {
            let id = next_joint_id;
            next_joint_id += 1;
            let mut refs = joint.source_rule_refs.clone();
            refs.extend(part.source_rule_refs.iter().cloned());
            joints.push(Joint {
                id,
                name: format!("{}.{}", part.name, index),
                position,
                axis,
                dof: Dof::from_joint_type(joint.joint_type),
                range_of_motion: RangeOfMotion::default_for(joint.joint_type),
                parent: None,
                region_id,
                source_rule_refs: dedup_preserve_order(refs),
            });
            if let Some(r) = region_id {
                joints_by_region.entry(r).or_default().push(id);
            }
        }
    }

    // 建立父子关系：关节的父 = 其区域**最近的含关节祖先区域**中的第一个关节
    assign_parents(&mut joints, &joints_by_region, part_graph);

    // 骨骼：每个非根关节连一条到父关节的骨
    let mut bones: Vec<Bone> = Vec::new();
    let mut next_bone_id = 0u64;
    for joint in &joints {
        let Some(parent_id) = joint.parent else {
            continue;
        };
        let Some(parent) = joints.iter().find(|j| j.id == parent_id) else {
            continue;
        };
        let length = (joint.position - parent.position).norm();
        // 零长度骨骼必须被拒绝（`UAI-E-2030` / `UAI-Data-Dictionary` §9.4 `length > 0`）：
        // 父关节与子关节落在同一点 ⇒ 骨骼长度 0，下游的蒙皮权重分配与 FK 传播都会退化
        // （除零 / 无穷传播）。移植自 dev 的骨架生成校验。
        if length <= 0.0 {
            return Err(UaiError::SkeletonGenerationFailed {
                reason: format!("零长度骨骼: {} -> {}", parent.name, joint.name),
            });
        }
        bones.push(Bone {
            id: next_bone_id,
            name: format!("{}_to_{}", parent.name, joint.name),
            parent_joint: Some(parent.id),
            child_joint: Some(joint.id),
            length,
            head: parent.position,
            tail: joint.position,
        });
        next_bone_id += 1;
    }

    let source_rule_refs = dedup_preserve_order(compiled.source_rule_refs.clone());

    Ok(Skeleton {
        id: 0, // 由 pipeline 在装配完成后填入内容哈希
        name: compiled.name.clone(),
        joints,
        bones,
        unresolved_names: dedup_preserve_order(unresolved_names),
        source_rule_refs,
    })
}

/// 取出属于指定 part 的关节（保持 DSL 声明顺序）
fn part_joints(compiled: &CompiledRig, part_name: &str) -> Vec<crate::dsl::CompiledJoint> {
    compiled
        .joints
        .iter()
        .filter(|j| j.part == part_name)
        .cloned()
        .collect()
}

/// 为关节建立父子关系
///
/// 父关节 = 关节所属区域的**最近祖先区域**（`StructuralPartGraph` 的父链）
/// 中第一个关节；找不到祖先含关节的区域时，关节保持为根。
fn assign_parents(
    joints: &mut [Joint],
    joints_by_region: &BTreeMap<u64, Vec<u64>>,
    part_graph: &StructuralPartGraph,
) {
    for joint in joints.iter_mut() {
        let Some(region_id) = joint.region_id else {
            continue;
        };
        let mut cursor = part_graph.regions.get(&region_id).and_then(|r| r.parent);
        // 步数上限：region 链**最多**走 `regions.len()` 步。
        //
        // `StructuralPartGraph` / `Region.parent` 都是 `pub`，调用方可构造**环形**父链；
        // 旧实现只靠"找到别的关节就 break"退出，遇到"唯一候选祖先的关节恰是自己"
        // 时会**无限循环**（独立审核 PROBE6 实测：5 秒未返回，进程被 abort）。
        // 流水线内的 region 树由 proptest 保证无环，但**公开 API** 不得依赖调用方的善意。
        let mut steps = 0usize;
        while let Some(pid) = cursor {
            if steps > part_graph.regions.len() {
                break; // 环形父链：放弃挂接，关节保持为根
            }
            steps += 1;
            if let Some(ids) = joints_by_region.get(&pid) {
                if let Some(first) = ids.first() {
                    if *first != joint.id {
                        joint.parent = Some(*first);
                        break;
                    }
                }
            }
            cursor = part_graph.regions.get(&pid).and_then(|r| r.parent);
        }
    }
}

/// 去重并保持首次出现顺序
fn dedup_preserve_order(items: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if seen.insert(item.clone()) {
            out.push(item);
        }
    }
    out
}

/// 模块实现状态标记
pub(crate) const MODULE_STATUS: &str = "implemented: Rig 结果导出已实装 (FUNC-011)";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsl::{
        CompiledConstraint, CompiledJoint, CompiledPart, CompiledSegment, ConstraintKind,
    };
    use crate::mesh::{Mesh, Triangle};
    use crate::partition::PartitionConfig;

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

    fn compiled_with(segments: &[&str], joint_type: JointType) -> CompiledRig {
        let parts: Vec<CompiledPart> = segments
            .iter()
            .enumerate()
            .map(|(i, name)| CompiledPart {
                name: format!("part_{i}"),
                role: None,
                segments: vec![CompiledSegment {
                    name: (*name).to_string(),
                    part: format!("part_{i}"),
                    source_rule_refs: vec![],
                }],
                source_rule_refs: vec![],
            })
            .collect();
        let joints: Vec<CompiledJoint> = segments
            .iter()
            .enumerate()
            .map(|(i, name)| CompiledJoint {
                name: format!("part_{i}.0"),
                joint_type,
                part: format!("part_{i}"),
                segment: Some((*name).to_string()),
                source_rule_refs: vec![],
            })
            .collect();
        CompiledRig {
            name: "test".into(),
            parts,
            joints,
            constraints: vec![CompiledConstraint {
                kind: ConstraintKind::Hierarchy,
                targets: vec![],
                source_rule_refs: vec![],
            }],
            skinning_regions: vec![],
            source_rule_refs: vec![],
        }
    }

    #[test]
    fn test_export_skeleton_resolves_nodes_and_dof() {
        let mesh = cube_mesh();
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");
        let part_graph =
            crate::partition::partition_graph(&graph, &PartitionConfig::default()).expect("parts");
        let compiled = compiled_with(&["seg_0", "seg_1"], JointType::Ball);
        let skel = export_skeleton(&compiled, &graph, &part_graph).expect("skeleton");
        assert_eq!(skel.joint_count(), 2);
        assert_eq!(skel.joints[0].dof.rotational, 3);
        assert!(skel.unresolved_names.is_empty());
        assert!(skel.total_dof() >= 6);
    }

    #[test]
    fn test_export_skeleton_records_unresolved_names() {
        let mesh = cube_mesh();
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");
        let part_graph =
            crate::partition::partition_graph(&graph, &PartitionConfig::default()).expect("parts");
        let compiled = compiled_with(&["seg_999"], JointType::Hinge);
        let skel = export_skeleton(&compiled, &graph, &part_graph).expect("skeleton");
        assert!(
            skel.joint_count() == 0,
            "unresolved node must not create a joint"
        );
        assert_eq!(skel.unresolved_names, vec!["seg_999".to_string()]);
    }

    #[test]
    fn test_range_of_motion_defaults() {
        assert!((RangeOfMotion::default_for(JointType::Fixed).max - 0.0).abs() < f32::EPSILON);
        assert!(RangeOfMotion::default_for(JointType::Ball).max > 1.0);
        assert!(RangeOfMotion::default_for(JointType::Hinge).min < 0.0);
    }

    /// 守卫测试：本模块**已实装**
    #[test]
    fn test_module_rig_status_marker() {
        assert!(
            crate::rig::MODULE_STATUS.starts_with("implemented: "),
            "已实装功能的模块必须自称 implemented: got {:?}",
            crate::rig::MODULE_STATUS
        );
    }
}
