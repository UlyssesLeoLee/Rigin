//! # Skeleton 模块 (Phase 23)
//!
//! Universal Rig 骨架组装, 详见 `UAI-Logic-Design §4.13-§4.14`、
//! `UAI-Data-Dictionary §9.4-§9.5 / §10.3 / §12.1`。
//!
//! ## 公开 API
//!
//! - [`build_skeleton`] — 单父树骨架组装 (§4.13)
//! - [`compute_confidence`] — 置信度加权聚合 (§4.14 / D-21)
//! - [`to_rig_output`] — 主输出组装 (§12.1)
//! - [`RigOutput::stats`] — `metadata` 的类型化视图 ([`RigStats`])
//! - [`RigOutput::to_json_pretty`] — CLI / 落盘用的 JSON 序列化
//!
//! ## 与设计文档的偏离
//!
//! 1. §4.14 的 `physics_score = IF validation.passed THEN 1.0 ELSE 0.5` 需要
//!    `ValidationReport`, 而物理验证属 Provider 层 (集成阶段接线)。本模块的
//!    纯几何路径取 `physics_score = 0.5` 并在 `RigOutput.metadata` 写入
//!    `degraded_mode_flags = ["PhysicsSkipped"]`
//!    (对齐 `UAI-Detailed-Design §3.7` 的降级路径记录)。
//! 2. §12.1 的 `metadata` 类型是 `BTreeMap<String, Value>`。本实现用
//!    `serde_json::Value`, 使 `RigOutput` 可直接 `to_string()`。
//! 3. `SkeletonId` 在字典中未给出底层类型, 本实现取 `u64`。

use crate::error::{Result, UaiError};
use crate::evidence::GeometryEvidence;
use crate::joint::{validate_joint_hierarchy, Joint, JointId};
use crate::mesh::{Mat4, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use tracing::{debug, instrument};

/// `usize` → `f32` 的显式转换 (置信度聚合的计数分量)
#[allow(clippy::cast_precision_loss)]
fn count_f32(n: usize) -> f32 {
    n as f32
}

/// 输出格式版本 (`UAI-Data-Dictionary §12.1` / `UAI-DB-Detailed-Design §5.3`)
pub const RIG_OUTPUT_FORMAT_VERSION: &str = "uai-rig-0.1";

/// 降级模式标记: 物理验证被跳过
pub const DEGRADED_PHYSICS_SKIPPED: &str = "PhysicsSkipped";

// ============================================================
// 骨架 ID 与骨骼 (UAI-Data-Dictionary §9.4 / §9.5)
// ============================================================

/// 骨架 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SkeletonId(pub u64);

impl fmt::Display for SkeletonId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "S{}", self.0)
    }
}

/// 骨骼 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BoneId(pub u32);

impl fmt::Display for BoneId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "B{}", self.0)
    }
}

/// 骨骼 (连接父关节与子关节)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bone {
    /// 骨骼 ID
    pub id: BoneId,
    /// 骨骼名
    pub name: String,
    /// 头部关节
    pub head_joint: JointId,
    /// 尾部关节
    pub tail_joint: JointId,
    /// 长度 (m, 缓存)
    pub length: f32,
    /// 静止方向 (单位向量)
    pub rest_direction: Vec3,
}

/// 可信度 (`UAI-Data-Dictionary §10.3`)
///
/// 不变量: `value ∈ [0,1]`, 各分项 `∈ [0,1]`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Confidence {
    /// 分值
    pub value: f32,
    /// 分项来源
    pub source_breakdown: BTreeMap<String, f32>,
}

impl Default for Confidence {
    fn default() -> Self {
        Self {
            value: 0.0,
            source_breakdown: BTreeMap::new(),
        }
    }
}

impl Confidence {
    /// 构造并把分项钳制到 \[0,1\]
    pub fn new(value: f32, source_breakdown: BTreeMap<String, f32>) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            source_breakdown: source_breakdown
                .into_iter()
                .map(|(k, v)| (k, v.clamp(0.0, 1.0)))
                .collect(),
        }
    }
}

/// Universal Rig 骨架 (`UAI-Data-Dictionary §9.5`)
///
/// 不变量: 单棵树; 所有骨骼的 head/tail 关节在 `joints` 中; 所有姿态变换
/// 在 `joints` 中有对应关节。D-20 要求 rest + current 都存。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Skeleton {
    /// 骨架 ID
    pub id: SkeletonId,
    /// 骨架名
    pub name: String,
    /// 根关节
    pub root_joint: JointId,
    /// 关节 (按 ID 有序)
    pub joints: BTreeMap<JointId, Joint>,
    /// 骨骼列表 (按 ID 有序)
    pub bones: Vec<Bone>,
    /// 静止姿态
    pub rest_pose: BTreeMap<JointId, Mat4>,
    /// 当前姿态 (初始 = rest)
    pub current_pose: BTreeMap<JointId, Mat4>,
    /// 骨架整体可信度
    pub confidence: Confidence,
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

    /// 校验 `UAI-Data-Dictionary §9.5` 列出的三条不变量
    pub fn validate(&self) -> Result<()> {
        if self.joints.is_empty() {
            return Err(UaiError::SkeletonGenerationFailed {
                details: "skeleton has no joints".into(),
            });
        }
        if !self.joints.contains_key(&self.root_joint) {
            return Err(UaiError::SkeletonGenerationFailed {
                details: format!("root joint {} is not in the joint map", self.root_joint),
            });
        }
        for bone in &self.bones {
            if !self.joints.contains_key(&bone.head_joint) {
                return Err(UaiError::SkeletonGenerationFailed {
                    details: format!("bone {} head {} is unknown", bone.id, bone.head_joint),
                });
            }
            if !self.joints.contains_key(&bone.tail_joint) {
                return Err(UaiError::SkeletonGenerationFailed {
                    details: format!("bone {} tail {} is unknown", bone.id, bone.tail_joint),
                });
            }
            if bone.head_joint == bone.tail_joint {
                return Err(UaiError::SkeletonGenerationFailed {
                    details: format!("bone {} connects a joint to itself", bone.id),
                });
            }
        }
        for id in self.rest_pose.keys().chain(self.current_pose.keys()) {
            if !self.joints.contains_key(id) {
                return Err(UaiError::SkeletonGenerationFailed {
                    details: format!("pose references unknown joint {id}"),
                });
            }
        }
        Ok(())
    }
}

// ============================================================
// §4.13 骨架组装
// ============================================================

/// 骨架组装 (`UAI-Logic-Design §4.13`)
///
/// 1. 先 `validate_joint_hierarchy` (D-18 单父树);
/// 2. 每个非根关节生成一根连接父 → 子的骨骼;
/// 3. `rest_pose` = 各关节的静止变换, `current_pose` 初值相同 (D-20)。
#[instrument(skip(joints), fields(joint_count = joints.len()))]
pub fn build_skeleton(joints: &[Joint], skeleton_id: SkeletonId) -> Result<Skeleton> {
    validate_joint_hierarchy(joints)?;
    let mut map: BTreeMap<JointId, Joint> = BTreeMap::new();
    for joint in joints {
        map.insert(joint.id, joint.clone());
    }
    let root = joints
        .iter()
        .find(|j| j.parent_joint.is_none())
        .map(|j| j.id)
        .ok_or_else(|| UaiError::SkeletonGenerationFailed {
            details: "no root joint (parent_joint.is_none())".into(),
        })?;

    let mut bones: Vec<Bone> = Vec::new();
    for joint in joints {
        let Some(parent_id) = joint.parent_joint else {
            continue;
        };
        let parent = map
            .get(&parent_id)
            .ok_or_else(|| UaiError::SkeletonGenerationFailed {
                details: format!("joint {} references unknown parent {parent_id}", joint.id),
            })?;
        let delta = joint.position - parent.position;
        let length = delta.norm();
        if !(length > 0.0) {
            return Err(UaiError::SkeletonGenerationFailed {
                details: format!(
                    "bone {parent_id} -> {} has zero length; `UAI-Data-Dictionary §9.4` requires length > 0",
                    joint.id
                ),
            });
        }
        bones.push(Bone {
            id: BoneId(u32::try_from(bones.len()).unwrap_or(u32::MAX)),
            name: format!("{}_{}", parent.name, joint.name),
            head_joint: parent_id,
            tail_joint: joint.id,
            length,
            rest_direction: delta / length,
        });
    }

    let rest_pose: BTreeMap<JointId, Mat4> =
        joints.iter().map(|j| (j.id, j.rest_transform)).collect();

    let skeleton = Skeleton {
        id: skeleton_id,
        name: "UAI-Generated-Skeleton".to_string(),
        root_joint: root,
        joints: map,
        bones,
        current_pose: rest_pose.clone(),
        rest_pose,
        confidence: Confidence::default(),
    };
    skeleton.validate()?;
    debug!(
        skeleton = %skeleton.id,
        joints = skeleton.joint_count(),
        bones = skeleton.bone_count(),
        "skeleton assembled"
    );
    Ok(skeleton)
}

// ============================================================
// §4.14 置信度
// ============================================================

/// 几何一致性分项: 证据齐全度 + 区域证据完整率
///
/// 设计文档把 `topology_score` 写作 `compute_topology_consistency(evidences)`
/// 但未定义算法; 本实现用"无降级证据的比例"作为可解释的替代。
fn topology_score(evidences: &[GeometryEvidence]) -> f32 {
    if evidences.is_empty() {
        return 0.0;
    }
    let complete = evidences.iter().filter(|e| !e.evidence_incomplete).count();
    count_f32(complete) / count_f32(evidences.len())
}

/// 置信度计算 (`UAI-Logic-Design §4.14`, 权重 D-21)
///
/// `value = 0.5·structural + 0.3·physics + 0.2·topology`, 结果钳制到 \[0,1\]。
///
/// `physics` 项在纯几何路径恒为 0.5 (`validation.passed` 的 else 分支),
/// 对应 `UAI-Detailed-Design §3.4` 的 `validation_skipped` 降级语义。
pub fn compute_confidence(evidences: &[GeometryEvidence], physics_score: f32) -> Confidence {
    let structural = if evidences.is_empty() {
        0.0
    } else {
        let sum: f32 = evidences.iter().map(structural_score).sum();
        sum / count_f32(evidences.len())
    };
    let topology = topology_score(evidences);
    let value =
        (structural * 0.5 + physics_score.clamp(0.0, 1.0) * 0.3 + topology * 0.2).clamp(0.0, 1.0);
    let mut breakdown = BTreeMap::new();
    breakdown.insert("structural".to_string(), structural.clamp(0.0, 1.0));
    breakdown.insert("physics".to_string(), physics_score.clamp(0.0, 1.0));
    breakdown.insert("topology".to_string(), topology.clamp(0.0, 1.0));
    Confidence::new(value, breakdown)
}

/// 单条证据的结构分: 关节倾向的证据强度
///
/// `0.5·bottleneck_score + 0.5·(1 − elongation)`, 均为 \[0,1\] 量纲。
pub fn structural_score(evidence: &GeometryEvidence) -> f32 {
    (evidence.bottleneck_score * 0.5 + (1.0 - evidence.elongation) * 0.5).clamp(0.0, 1.0)
}

// ============================================================
// §12.1 RigOutput
// ============================================================

/// 骨架生成结果 (`UAI-Data-Dictionary §12.1`)
///
/// 序列化: JSON (D-47), 字段名 `snake_case`。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigOutput {
    /// 生成的骨架
    pub skeleton: Skeleton,
    /// 关联证据 (按 `RegionId` 升序)
    pub evidence: Vec<GeometryEvidence>,
    /// 整体可信度
    pub confidence: Confidence,
    /// 元数据 (处理统计 / 降级标记等)
    pub metadata: BTreeMap<String, serde_json::Value>,
    /// 输出格式版本
    pub format_version: String,
}

/// 主输出的确定性处理统计 (`UAI-Data-Dictionary §12.1` `metadata` 的类型化视图)
///
/// 每个字段都从 `RigOutput` 里已有的确定性内容派生, 因此 [`RigOutput::stats`]
/// 本身不引入新的不确定性。
///
/// **为什么没有 `elapsed_ms`**: 壁钟时间不是确定性内容 —— 把它写进 `RigOutput`
/// 会直接让"同输入 + 同配置 ⇒ 字节级相同输出" (D-43 / QA-20) 失效。各阶段耗时
/// 由 `tracing` span 单独输出, 不进入产物。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RigStats {
    /// 区域数 (来自 `metadata["region_count"]`, 缺失时为 0)
    pub region_count: usize,
    /// 骨骼数 (= `RigOutput::bone_count()`)
    pub bone_count: usize,
    /// 关节数 (= `RigOutput::joint_count()`)
    pub joint_count: usize,
    /// 输入 mesh 的三角面数 (来自 `metadata["triangle_count"]`, 缺失时为 0)
    pub total_triangles: usize,
}

impl RigOutput {
    /// 关节数
    pub fn joint_count(&self) -> usize {
        self.skeleton.joint_count()
    }

    /// 骨骼数
    pub fn bone_count(&self) -> usize {
        self.skeleton.bone_count()
    }

    /// 类型化处理统计 (见 [`RigStats`])
    pub fn stats(&self) -> RigStats {
        RigStats {
            region_count: self.meta_usize("region_count"),
            bone_count: self.bone_count(),
            joint_count: self.joint_count(),
            total_triangles: self.meta_usize("triangle_count"),
        }
    }

    /// 美化 JSON 序列化 (CLI 输出 / 落盘用)
    ///
    /// 序列化失败时不 panic, 返回一行 JSON 错误对象 —— 产物字段全是
    /// `Serialize` 类型, 该分支实际不可达, 仅作 CLI 的兜底。
    pub fn to_json_pretty(&self) -> String {
        serde_json::to_string_pretty(self)
            .unwrap_or_else(|e| format!("{{\"serialization_error\":\"{e}\"}}"))
    }

    /// 降级模式标记 (取自 `metadata["degraded_mode_flags"]`, 缺失/非数组时为空)
    ///
    /// 给 CLI / 上层一个不必直接接触 `serde_json::Value` 的读取口。
    pub fn degraded_flags(&self) -> Vec<&str> {
        self.metadata
            .get("degraded_mode_flags")
            .and_then(serde_json::Value::as_array)
            .map(|flags| flags.iter().filter_map(serde_json::Value::as_str).collect())
            .unwrap_or_default()
    }

    fn meta_usize(&self, key: &str) -> usize {
        self.metadata
            .get(key)
            .and_then(serde_json::Value::as_u64)
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or(0)
    }
}

/// 组装 `RigOutput` (`UAI-Detailed-Design §5.1` 步骤 11)
///
/// `skeleton.confidence` 与 `confidence` 同步为同一加权结果, 避免下游读到
/// 两个不同的可信度。
pub fn to_rig_output(
    mut skeleton: Skeleton,
    evidence: Vec<GeometryEvidence>,
    confidence: Confidence,
    metadata: BTreeMap<String, serde_json::Value>,
) -> Result<RigOutput> {
    skeleton.confidence = confidence.clone();
    skeleton.validate()?;
    Ok(RigOutput {
        skeleton,
        evidence,
        confidence,
        metadata,
        format_version: RIG_OUTPUT_FORMAT_VERSION.to_string(),
    })
}

/// 把 `f32` 元数据值写入 `BTreeMap<String, Value>`
pub fn meta_f32(metadata: &mut BTreeMap<String, serde_json::Value>, key: &str, value: f32) {
    let value = if value.is_finite() { value } else { 0.0 };
    metadata.insert(key.to_string(), serde_json::json!(value));
}

/// 把 `usize` 元数据值写入 `BTreeMap<String, Value>`
pub fn meta_usize(metadata: &mut BTreeMap<String, serde_json::Value>, key: &str, value: usize) {
    metadata.insert(key.to_string(), serde_json::json!(value));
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
    use crate::evidence::ThicknessStats;
    use crate::joint::{infer_joints, JointOptions};
    use crate::mesh::{Mesh, MeshInput};
    use crate::topology::{
        build_topology_graph, detect_bottlenecks, partition_regions, CurvatureStats,
        TopologyOptions,
    };

    fn load(path: &str) -> Mesh {
        let input = MeshInput::from_file(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        Mesh::parse(&input).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// 构造两个子关节挂在同一父下的合法树
    fn branching_joints() -> Vec<Joint> {
        use crate::joint::{JointAxis, JointId};
        let axis = JointAxis::with_axis(Vec3::new(0.0, 1.0, 0.0));
        let mut root = Joint::new(JointId(0), "root".into(), Vec3::new(0.0, 0.0, 0.0), axis);
        root.confidence = 0.8;
        let mut left = Joint::new(JointId(1), "left".into(), Vec3::new(-1.0, 0.0, 0.0), axis);
        left.parent_joint = Some(JointId(0));
        left.confidence = 0.6;
        let mut right = Joint::new(JointId(2), "right".into(), Vec3::new(1.0, 0.0, 0.0), axis);
        right.parent_joint = Some(JointId(0));
        right.confidence = 0.7;
        root.child_joints = vec![JointId(1), JointId(2)];
        vec![root, left, right]
    }

    /// 骨架组装: 骨骼数 = 关节数 − 1, 长度与方向正确
    #[test]
    fn test_build_skeleton_from_branching_tree() {
        let joints = branching_joints();
        let skeleton = build_skeleton(&joints, SkeletonId(42)).expect("skeleton");

        assert_eq!(skeleton.id, SkeletonId(42));
        assert_eq!(skeleton.root_joint, crate::joint::JointId(0));
        assert_eq!(skeleton.joint_count(), 3);
        assert_eq!(skeleton.bone_count(), 2, "3 joints in a tree => 2 bones");
        skeleton.validate().expect("invariants");

        // 每根骨骼连接 root 与其子节点
        for bone in &skeleton.bones {
            assert_eq!(bone.head_joint, skeleton.root_joint);
            assert_ne!(bone.head_joint, bone.tail_joint);
            assert!(
                (bone.length - 1.0).abs() < 1e-5,
                "bone length should be 1.0, got {}",
                bone.length
            );
            assert!((bone.rest_direction.norm() - 1.0).abs() < 1e-5);
        }
        // rest + current 都存且初始相等 (D-20)
        assert_eq!(skeleton.rest_pose.len(), 3);
        assert_eq!(skeleton.current_pose, skeleton.rest_pose);
    }

    /// 非法层级必须被骨架组装拒绝 (UAI-E-2021 / UAI-E-2030)
    #[test]
    fn test_build_skeleton_rejects_invalid_hierarchy() {
        let mut joints = branching_joints();
        joints[1].parent_joint = Some(joints[1].id); // 自环
        let err = build_skeleton(&joints, SkeletonId(1)).expect_err("must fail");
        assert_eq!(err.code(), "UAI-E-2021");

        // 零长度骨骼 (父子同位置) 必须被拒绝 (§9.4: length > 0)
        //
        // 注意: 不要动 `child_joints`。`branching_joints()` 里两个子关节都已
        // 挂到 root 上, 把 `child_joints` 改成 `vec![JointId(1)]` 会让 joint 2
        // "有 parent 却不在 parent 的 child 列表里", 于是**层级一致性**校验先
        // 触发并返回 UAI-E-2021, 零长度这条分支根本走不到。
        let mut coincident = branching_joints();
        coincident[1].position = coincident[0].position;
        let err = build_skeleton(&coincident, SkeletonId(2)).expect_err("must fail");
        assert_eq!(err.code(), "UAI-E-2030");
    }

    /// 置信度: 权重公式 (D-21) + 值域不变量 (§10.3)
    #[test]
    fn test_compute_confidence_weighted() {
        let joint = crate::evidence::GeometryEvidence {
            schema_version: crate::evidence::GEOMETRY_EVIDENCE_SCHEMA_VERSION,
            region_id: None,
            curvature_stats: CurvatureStats::default(),
            thickness_stats: ThicknessStats::default(),
            volume: 1.0,
            elongation: 0.2,
            symmetry_score: 1.0,
            geodesic_adjacency: Vec::new(),
            medial_summary: None,
            connectivity_component_id: 0,
            boundary_flag: false,
            branch_count: 0,
            loop_count: 0,
            bottleneck_score: 0.8,
            evidence_incomplete: false,
            features: BTreeMap::new(),
            vector: crate::evidence::Vector::new(Vec::new(), crate::evidence::EvidenceId(0)),
        };
        let structural = structural_score(&joint);
        assert!(
            (structural - (0.8 * 0.5 + 0.8 * 0.5)).abs() < 1e-6,
            "structural score = {structural}"
        );

        let confidence = compute_confidence(std::slice::from_ref(&joint), 0.5);
        let expected = (structural * 0.5 + 0.5 * 0.3 + 1.0 * 0.2).clamp(0.0, 1.0);
        assert!(
            (confidence.value - expected).abs() < 1e-6,
            "confidence {} vs expected {expected}",
            confidence.value
        );
        assert_eq!(confidence.source_breakdown.len(), 3);
        assert!((0.0..=1.0).contains(&confidence.value));
        for (key, value) in &confidence.source_breakdown {
            assert!((0.0..=1.0).contains(value), "{key} = {value} out of range");
        }

        // 降级证据会拉低 topology 分项
        let mut degraded = joint;
        degraded.evidence_incomplete = true;
        let confidence = compute_confidence(&[degraded], 0.5);
        assert!(
            (confidence.source_breakdown["topology"] - 0.0).abs() < 1e-6,
            "incomplete evidence must zero the topology component"
        );

        // 空输入不得 panic
        let empty = compute_confidence(&[], 0.5);
        assert!((0.0..=1.0).contains(&empty.value));
    }

    /// `RigOutput`: 格式版本 + JSON 往返 + 骨架可信度同步
    #[test]
    fn test_rig_output_round_trip() {
        let joints = branching_joints();
        let skeleton = build_skeleton(&joints, SkeletonId(7)).expect("skeleton");
        let confidence = compute_confidence(&[], 0.5);
        let mut metadata = BTreeMap::new();
        meta_usize(&mut metadata, "joint_count", 3);
        meta_f32(&mut metadata, "confidence", confidence.value);

        let output = to_rig_output(skeleton, Vec::new(), confidence, metadata).expect("rig output");
        assert_eq!(output.format_version, RIG_OUTPUT_FORMAT_VERSION);
        assert_eq!(output.joint_count(), 3);
        assert_eq!(output.bone_count(), 2);
        assert_eq!(
            output.skeleton.confidence.value, output.confidence.value,
            "skeleton and output confidence must agree"
        );

        let json = serde_json::to_string(&output).expect("RigOutput serializes");
        let restored: RigOutput = serde_json::from_str(&json).expect("RigOutput deserializes");
        assert_eq!(restored, output, "JSON round-trip must be lossless");
        assert_eq!(restored.metadata["joint_count"], serde_json::json!(3));
    }

    /// 端到端: 从夹具到 `RigOutput` 的真实几何路径
    #[test]
    fn test_skeleton_from_cylinder_fixture() {
        let mesh = load("../tests/fixtures/edge_cases/cylinder_long.obj");
        let topology = TopologyOptions::default();
        let graph = build_topology_graph(&mesh, &topology).expect("graph");
        let analysis = detect_bottlenecks(&graph, &topology);
        let regions = partition_regions(&graph, &analysis, &topology).expect("regions");
        let report = crate::evidence::extract_geometry(
            &mesh,
            &graph,
            &regions,
            &analysis.candidates,
            &crate::evidence::GeometryOptions::default(),
        )
        .expect("evidence");

        let joints = infer_joints(
            &graph,
            &regions,
            &analysis.candidates,
            &report.evidences,
            &JointOptions::default(),
        )
        .expect("joints");
        let skeleton = build_skeleton(&joints, SkeletonId(1)).expect("skeleton");

        assert!(!joints.is_empty());
        assert_eq!(skeleton.bone_count(), skeleton.joint_count() - 1);
        // 所有骨骼长度 > 0 且有限
        for bone in &skeleton.bones {
            assert!(bone.length > 0.0 && bone.length.is_finite());
        }
        let confidence =
            compute_confidence(&report.evidences.values().cloned().collect::<Vec<_>>(), 0.5);
        let mut metadata = BTreeMap::new();
        meta_usize(&mut metadata, "region_count", regions.len());
        let output = to_rig_output(
            skeleton,
            report.evidences.values().cloned().collect(),
            confidence,
            metadata,
        )
        .expect("rig output");
        assert_eq!(output.evidence.len(), report.evidences.len());
    }

    /// 骨架必须是一棵树: 单根、无环、每个非根关节恰有一个父, 且父先于子出现
    #[test]
    fn test_skeleton_forms_a_valid_tree() {
        let joints = branching_joints();
        let skeleton = build_skeleton(&joints, SkeletonId(3)).expect("skeleton");

        // (1) 恰有一个根
        let roots: Vec<JointId> = joints
            .iter()
            .filter(|j| j.parent_joint.is_none())
            .map(|j| j.id)
            .collect();
        assert_eq!(roots, vec![JointId(0)], "exactly one root joint");
        assert_eq!(skeleton.root_joint, JointId(0));

        // (2) 每个非根关节恰有一个有效父 (指回已存在的关节, 且不自环)
        for joint in &joints {
            if joint.id == skeleton.root_joint {
                assert!(joint.parent_joint.is_none(), "root must have no parent");
                continue;
            }
            let parent = joint
                .parent_joint
                .expect("every non-root joint has exactly one parent");
            assert_ne!(parent, joint.id, "joint must not be its own parent");
            assert!(
                skeleton.joints.contains_key(&parent),
                "parent {parent} of {} must exist",
                joint.id
            );
        }

        // (3) 无环: 沿 parent 链上溯必须终止于根 (步数 <= 关节数)
        for joint in &joints {
            let mut cursor = joint.id;
            let mut steps = 0;
            while let Some(parent) = skeleton.joints[&cursor].parent_joint {
                cursor = parent;
                steps += 1;
                assert!(
                    steps <= skeleton.joint_count(),
                    "cycle detected walking up from {}",
                    joint.id
                );
            }
            assert_eq!(
                cursor, skeleton.root_joint,
                "walking up from {} must land on the root",
                joint.id
            );
        }

        // (4) 骨骼与父子边一一对应, 方向为子 − 父
        assert_eq!(skeleton.bone_count(), skeleton.joint_count() - 1);
        for bone in &skeleton.bones {
            let head = &skeleton.joints[&bone.head_joint];
            let tail = &skeleton.joints[&bone.tail_joint];
            let delta = tail.position - head.position;
            assert!(bone.length > 0.0, "bone {} has zero length", bone.id);
            assert!(
                (bone.length - delta.norm()).abs() < 1e-5,
                "cached length must match head->tail distance"
            );
            assert!(
                (bone.rest_direction - delta / bone.length).norm() < 1e-5,
                "rest_direction must be the unit head->tail vector"
            );
            assert!(
                (bone.rest_direction.norm() - 1.0).abs() < 1e-5,
                "rest_direction must be a unit vector"
            );
        }
    }

    /// 更大的真实树上重复树不变式 (不只 3 节点的玩具树)
    #[test]
    fn test_skeleton_tree_invariants_hold_on_real_fixture() {
        let mesh = load("../tests/fixtures/edge_cases/symmetric_arms.obj");
        let topology = TopologyOptions::default();
        let graph = build_topology_graph(&mesh, &topology).expect("graph");
        let analysis = detect_bottlenecks(&graph, &topology);
        let regions = partition_regions(&graph, &analysis, &topology).expect("regions");
        let report = crate::evidence::extract_geometry(
            &mesh,
            &graph,
            &regions,
            &analysis.candidates,
            &crate::evidence::GeometryOptions::default(),
        )
        .expect("evidence");
        let joints = infer_joints(
            &graph,
            &regions,
            &analysis.candidates,
            &report.evidences,
            &JointOptions::default(),
        )
        .expect("joints");
        let skeleton = build_skeleton(&joints, SkeletonId(11)).expect("skeleton");

        // 树的基本形状
        assert!(
            skeleton.joint_count() > 1,
            "symmetric_arms should yield a branching rig, got {} joints",
            skeleton.joint_count()
        );
        assert_eq!(skeleton.bone_count(), skeleton.joint_count() - 1);
        assert_eq!(
            skeleton
                .joints
                .values()
                .filter(|j| j.parent_joint.is_none())
                .count(),
            1,
            "exactly one root"
        );

        // 子关节列表与 parent 字段双向一致 (rebuild_children 的契约)
        for (id, joint) in &skeleton.joints {
            for child in &joint.child_joints {
                let actual = skeleton.joints[child]
                    .parent_joint
                    .expect("child must name a parent");
                assert_eq!(actual, *id, "child {child} must point back to {id}");
            }
        }

        // 确定性: 同一关节列表两次组装完全一致
        let again = build_skeleton(&joints, SkeletonId(11)).expect("second build");
        assert_eq!(skeleton, again, "build_skeleton must be deterministic");

        // 骨名唯一 (下游按名寻址骨骼, 重名会静默覆盖)
        let mut names: Vec<&str> = skeleton.bones.iter().map(|b| b.name.as_str()).collect();
        names.sort_unstable();
        let count = names.len();
        names.dedup();
        assert_eq!(names.len(), count, "bone names must be unique");
    }
}
