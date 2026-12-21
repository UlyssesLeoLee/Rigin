//! # Joint 模块
//!
//! 依 [`UAI-Logic-Design` §4.10] 实现关节假设生成，并提供
//! §4.10 依赖的**中轴结构**抽取（`MedialStructureExtractor`）。
//!
//! 覆盖 `UAI-UT-001` 的 CASE-017（此前为 `#[ignore]` 占位，现为实断言）。
//!
//! [`UAI-Logic-Design` §4.10]: ../../docs/03-detailed-design/UAI-Logic-Design.md

#![allow(dead_code)]

use crate::mesh::Vec3;
use crate::topology::{self, MedialSummary, NodeId, TopologyGraph};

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

/// 关节假设
///
/// 不变量: `axis` 是**单位向量** (`‖axis‖ ≈ 1`)。
///
/// 轴由 [`infer_joint_candidates`] 一次性 PCA 求得后共享给全部候选:
/// 主轴存在时取 [`crate::topology::principal_axes`] 的第一主方向 (nalgebra
/// `SymmetricEigen` 的特征向量, 按构造已归一化), 否则退化为 `Vec3::z()`。
///
/// 活动范围不在本类型内 —— 关节类型与缺省活动范围分别由
/// [`crate::rig_types::JointType`] 与 [`crate::rig::RangeOfMotion`] 给出。
#[derive(Debug, Clone, PartialEq)]
pub struct JointHypothesis {
    /// 关节 ID
    pub id: u64,
    /// 关节位置
    pub position: Vec3,
    /// 关节轴方向
    pub axis: Vec3,
    /// 自由度
    pub dof: u32,
    /// 置信度
    pub confidence: f32,
}

/// 关节候选（**非 LLM 启发式路径**）
///
/// 依据 `UAI-Logic-Design` §4.5 的瓶颈启发式：局部曲率高且度数高的节点
/// 视为关节候选。`UAI-MOCK-001` 的 LLM 增强路径（§4.10 的 DSL 解析）
/// 依赖尚不存在的 DSL 编译器（`UAI-BD-FUNC-006`），故本函数**明确不含** LLM 环节。
pub fn infer_joint_candidates(graph: &TopologyGraph, min_curvature: f32) -> Vec<JointHypothesis> {
    let positions = graph.nodes.values().map(|n| n.position).collect::<Vec<_>>();
    let principal = topology::principal_axes(&positions);
    let axis = principal.map_or(Vec3::z(), |p| p.directions[0]);

    let mut out: Vec<JointHypothesis> = Vec::new();
    for node in graph.nodes.values() {
        let curvature = node.curvature.unwrap_or(0.0);
        if curvature < min_curvature {
            continue;
        }
        out.push(JointHypothesis {
            id: u64::from(node.id),
            position: node.position,
            axis,
            dof: 1,
            confidence: (curvature / (curvature + 1.0)).clamp(0.0, 1.0),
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

/// 与某节点邻接的节点（供关节邻域查询）
pub fn neighborhood(graph: &TopologyGraph, id: NodeId) -> Vec<NodeId> {
    graph.neighbors(id)
}

/// 模块实现状态标记
///
/// 业务实现落地时**必须**同步更新本常量与
/// [`test_module_joint_status_marker`] 中的期望值——两处不一致即测试失败。
pub(crate) const MODULE_STATUS: &str = "implemented: 中轴结构抽取与关节候选已实装 (CASE 017)";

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

    /// 关节候选：曲率高的节点才成为候选
    #[test]
    fn test_joint_candidates_require_high_curvature() {
        let mesh = tube_mesh(10.0, 0.5);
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
    /// ① 候选集合**恰好**等于"曲率 >= 阈值"的节点集合（不是"至少"）；
    /// ② 阈值高于最大曲率时集合为空（证明过滤器真的在过滤）；
    /// ③ 输出按 (置信度降序, id 升序) 排序 —— 同分时靠 id 兜底，这是
    ///    D-43 确定性要求的一部分；
    /// ④ 所有候选共享同一条主轴，且该轴是单位向量；
    /// ⑤ 同输入两次调用 ⇒ 逐位相同的输出（D-43）。
    #[test]
    fn test_joint_candidates_filter_by_curvature_and_are_deterministic() {
        let mesh = tube_mesh(10.0, 0.5);
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");

        let curvature_by_id: std::collections::BTreeMap<u64, f32> = graph
            .nodes
            .values()
            .map(|n| (u64::from(n.id), n.curvature.unwrap_or(0.0)))
            .collect();
        let stats = crate::topology::curvature_stats(&graph);

        // 曲率由 `acos` 与均值得到, 必为有限值。若出现 NaN, 下面"恰好相等"
        // 的断言会因 NaN 的比较语义而失真, 故先显式排除该情形。
        assert!(
            curvature_by_id.values().all(|c| c.is_finite()),
            "curvature must be finite for the threshold filter to be well-defined"
        );

        // ① 候选集合必须恰好等于"曲率 >= 阈值"的节点集合
        let candidates_for = |threshold: f32| -> Vec<JointHypothesis> {
            let candidates = infer_joint_candidates(&graph, threshold);
            let expected: Vec<u64> = curvature_by_id
                .iter()
                .filter(|(_, c)| **c >= threshold)
                .map(|(id, _)| *id)
                .collect();
            assert_eq!(
                candidates.len(),
                expected.len(),
                "threshold {threshold}: candidate count must match the curvature filter"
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
            }
            candidates
        };

        // 阈值 0.0 ⇒ 全部节点（曲率缺省值 0.0 也满足阈值）
        let all = candidates_for(0.0);
        assert_eq!(
            all.len(),
            graph.nodes.len(),
            "threshold 0.0 must admit every node"
        );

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

        // ④ 所有候选共享同一条主轴，且该轴是单位向量
        let positions: Vec<Vec3> = graph.nodes.values().map(|n| n.position).collect();
        let expected_axis =
            crate::topology::principal_axes(&positions).map_or(Vec3::z(), |p| p.directions[0]);
        for cand in &all {
            assert_eq!(
                cand.axis, expected_axis,
                "all candidates must share the global principal axis"
            );
        }
        assert!(
            (expected_axis.norm() - 1.0).abs() < 1e-3,
            "principal axis must be a unit vector, got norm {}",
            expected_axis.norm()
        );

        // ⑤ 确定性：同输入 ⇒ 逐位相同的输出（D-43）
        let again = infer_joint_candidates(&graph, 0.0);
        assert_eq!(all.len(), again.len());
        for (a, b) in all.iter().zip(again.iter()) {
            assert_eq!(a.id, b.id);
            assert_eq!(a.confidence, b.confidence);
            assert_eq!(a.position, b.position);
            assert_eq!(a.axis, b.axis);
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
