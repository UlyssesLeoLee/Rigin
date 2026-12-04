//! # 向量 + 图联合检索（`UAI-BD-FUNC-004` / `UAI-DD-MOD-005`）
//!
//! 依 `UAI-BD-FUNC-004 §5.4`：先执行向量近似最近邻检索获得候选相似历史 Region 集合，
//! 再对候选集合执行 Graph Matching，输出结构化 Similar Pattern 候选列表。
//!
//! ## 两阶段**有依赖**，不可并行（CASE-047）
//!
//! | 阶段 | 端口 | 输入 | 依赖 |
//! |---|---|---|---|
//! | 1. 向量检索 | [`VectorProvider`] | 区域特征向量 | 无 |
//! | 2. 图匹配 | [`GraphProvider`] | **向量候选集合** + 结构分区图 | 依赖阶段 1 |
//!
//! 规格要求「Vector 必先调用，Graph 调用次数 ≤ Vector 返回数」。
//! 因此：向量候选为空时**根本不调用**图端口（0 ≤ 0）；
//! 有候选时调用**一次**（1 ≤ N）。
//!
//! ## 输出字段（CASE-049）
//!
//! 每个候选含 `pattern_ref` / `vector_similarity` / `graph_match_score` /
//! `source_instance_id`。
//!
//! ## 边界
//!
//! - `top_k = 0` → 返回**空**（CASE-046）；
//! - Provider 返回的候选数少于 `top_k` → 原样返回，不报错（CASE-050）；
//! - 两个端口都缺失 → 返回**空**（该阶段未参与，不是失败）。

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

use crate::evidence::GeometryEvidence;
use crate::partition::StructuralPartGraph;
use crate::providers::{GraphProvider, ScoredRef, SubgraphQuery, VectorProvider};

/// 相似模式候选
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimilarPattern {
    /// 匹配到的模式引用
    pub pattern_ref: String,
    /// 向量相似度 `[0, 1]`
    pub vector_similarity: f32,
    /// 图匹配度；未参与图匹配时为 `None`
    pub graph_match_score: Option<f32>,
    /// 来源实例 ID
    pub source_instance_id: String,
}

impl SimilarPattern {
    /// 综合分（向量与图匹配各占一半；缺图匹配时**只计向量**）
    ///
    /// 口径（CASE-045）：`final_score = α·sim + β·match_score`，**α + β = 1.0**。
    /// 缺图匹配时取 `α = 1.0, β = 0.0` ——
    /// 否则权重会随"有没有图匹配"漂移（0.5/0.5 vs 0.5/0.0），
    /// 候选之间**不可比**（同一份向量相似度在不同候选上得分不同）。
    pub fn combined_score(&self) -> f32 {
        match self.graph_match_score {
            Some(graph) => (self.vector_similarity * 0.5 + graph * 0.5).clamp(0.0, 1.0),
            None => self.vector_similarity.clamp(0.0, 1.0),
        }
    }
}

/// 联合检索器
pub struct PatternRetriever<'a> {
    vector: Option<&'a dyn VectorProvider>,
    graph: Option<&'a dyn GraphProvider>,
    top_k: usize,
}

impl<'a> PatternRetriever<'a> {
    /// 新建
    pub fn new(
        vector: Option<&'a dyn VectorProvider>,
        graph: Option<&'a dyn GraphProvider>,
        top_k: usize,
    ) -> Self {
        Self {
            vector,
            graph,
            top_k,
        }
    }

    /// 执行检索（两阶段，Vector 先于 Graph）
    pub fn retrieve(
        &self,
        evidence: &GeometryEvidence,
        part_graph: &StructuralPartGraph,
    ) -> Vec<SimilarPattern> {
        if self.top_k == 0 {
            // CASE-046: top_k = 0 → 空结果，且不触碰任何端口
            return Vec::new();
        }
        let Some(vector) = self.vector else {
            return Vec::new();
        };

        // 阶段 1: 向量检索
        let vector_hits = vector.query(&evidence.vector, self.top_k);
        if vector_hits.is_empty() {
            // 无向量候选 → 不调用图端口（CASE-047 的依赖约束）
            return Vec::new();
        }

        // 阶段 2: 图匹配（依赖阶段 1 的候选集合）
        let graph_hits: Vec<ScoredRef> = match self.graph {
            Some(graph) => {
                let query = build_subgraph_query(part_graph, &vector_hits);
                graph.match_pattern(&query)
            }
            None => Vec::new(),
        };

        // 合并
        let mut merged: std::collections::BTreeMap<String, SimilarPattern> =
            std::collections::BTreeMap::new();
        for hit in &vector_hits {
            merged.insert(
                hit.reference.clone(),
                SimilarPattern {
                    pattern_ref: hit.reference.clone(),
                    vector_similarity: hit.score.clamp(0.0, 1.0),
                    graph_match_score: None,
                    source_instance_id: source_instance_id(&hit.reference),
                },
            );
        }
        for hit in &graph_hits {
            let score = hit.score.clamp(0.0, 1.0);
            match merged.get_mut(&hit.reference) {
                Some(existing) => existing.graph_match_score = Some(score),
                None => {
                    merged.insert(
                        hit.reference.clone(),
                        SimilarPattern {
                            pattern_ref: hit.reference.clone(),
                            vector_similarity: 0.0,
                            graph_match_score: Some(score),
                            source_instance_id: source_instance_id(&hit.reference),
                        },
                    );
                }
            }
        }

        let mut out: Vec<SimilarPattern> = merged.into_values().collect();
        // 排序：综合分降序，同分按 `pattern_ref` 升序（确定性，CASE-045）
        out.sort_by(|a, b| {
            b.combined_score()
                .partial_cmp(&a.combined_score())
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.pattern_ref.cmp(&b.pattern_ref))
        });
        out.truncate(self.top_k);
        out
    }
}

/// 从引用推导来源实例 ID
///
/// 当前端口契约（`UAI-MOCK-001` §C.3）只返回单一 `reference`，
/// 不区分"模式"与"来源实例"。本实现按**首个分隔符**切分：
/// 含 `/` 或 `:` 时取前缀为实例 ID，否则实例 ID 等于引用本身。
/// 该口径已登记为**已登记偏离**（待端口扩展后替换）。
pub fn source_instance_id(reference: &str) -> String {
    for sep in ['/', ':'] {
        if let Some((head, _)) = reference.split_once(sep) {
            if !head.is_empty() {
                return head.to_string();
            }
        }
    }
    reference.to_string()
}

/// 由结构分区图与**向量候选**构造图匹配查询
///
/// `node_labels` = 向量候选的引用（去重、排序）；
/// `edge_types` = `"adjacency"`（区域父子关系）。
pub fn build_subgraph_query(
    part_graph: &StructuralPartGraph,
    vector_hits: &[ScoredRef],
) -> SubgraphQuery {
    let mut node_labels: Vec<String> = vector_hits.iter().map(|h| h.reference.clone()).collect();
    node_labels.sort();
    node_labels.dedup();

    let mut edge_types = vec!["adjacency".to_string()];
    edge_types.sort();
    edge_types.dedup();
    let _ = part_graph; // 分区图当前只贡献边类型；节点标签来自向量候选

    SubgraphQuery {
        node_labels,
        edge_types,
    }
}

/// 模块实现状态标记
pub(crate) const MODULE_STATUS: &str = "implemented: 向量+图联合检索已实装 (FUNC-004 / MOD-005)";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::GraphProvider;
    use std::sync::Mutex;

    struct StubVector {
        refs: Vec<ScoredRef>,
    }

    impl VectorProvider for StubVector {
        fn query(&self, _vector: &[f32], _top_k: usize) -> Vec<ScoredRef> {
            self.refs.clone()
        }

        fn name(&self) -> &'static str {
            "StubVector"
        }
    }

    /// 记录调用次数的图端口（用于断言依赖顺序）
    struct SpyGraph {
        refs: Vec<ScoredRef>,
        calls: Mutex<usize>,
    }

    impl GraphProvider for SpyGraph {
        fn match_pattern(&self, _query: &SubgraphQuery) -> Vec<ScoredRef> {
            *self.calls.lock().expect("lock") += 1;
            self.refs.clone()
        }

        fn name(&self) -> &'static str {
            "SpyGraph"
        }
    }

    fn sample() -> (
        crate::mesh::Mesh,
        crate::topology::TopologyGraph,
        StructuralPartGraph,
    ) {
        use crate::mesh::{Mesh, Triangle, Vec3};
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
        let mesh = Mesh::new(v.to_vec(), triangles).expect("cube mesh");
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");
        let parts = crate::partition::partition_graph(
            &graph,
            &crate::partition::PartitionConfig::default(),
        )
        .expect("parts");
        (mesh, graph, parts)
    }

    /// CASE-047: Vector 先调用；Graph 调用次数 ≤ Vector 返回数。
    #[test]
    fn test_case_047_graph_depends_on_vector_results() {
        let (mesh, graph, parts) = sample();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let v = StubVector {
            refs: vec![
                ScoredRef {
                    reference: "a".into(),
                    score: 0.6,
                },
                ScoredRef {
                    reference: "b".into(),
                    score: 0.4,
                },
            ],
        };
        let g = SpyGraph {
            refs: vec![],
            calls: Mutex::new(0),
        };
        let r = PatternRetriever::new(Some(&v), Some(&g), 10);
        let out = r.retrieve(&ev, &parts);
        assert_eq!(*g.calls.lock().expect("lock"), 1);
        assert_eq!(out.len(), 2);
    }

    /// CASE-047: 向量无候选 → 根本不调用图端口。
    #[test]
    fn test_case_047_graph_not_called_when_vector_empty() {
        let (mesh, graph, parts) = sample();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let v = StubVector { refs: vec![] };
        let g = SpyGraph {
            refs: vec![],
            calls: Mutex::new(0),
        };
        let r = PatternRetriever::new(Some(&v), Some(&g), 10);
        assert!(r.retrieve(&ev, &parts).is_empty());
        assert_eq!(*g.calls.lock().expect("lock"), 0);
    }

    /// CASE-046: `top_k` = 0 → 空结果。
    #[test]
    fn test_case_046_top_k_zero_returns_empty() {
        let (mesh, graph, parts) = sample();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let v = StubVector {
            refs: vec![ScoredRef {
                reference: "a".into(),
                score: 0.6,
            }],
        };
        let r = PatternRetriever::new(Some(&v), None, 0);
        assert!(r.retrieve(&ev, &parts).is_empty());
    }

    /// CASE-050: 候选数少于 `top_k` → 原样返回，不报错。
    #[test]
    fn test_case_050_fewer_candidates_than_k_is_ok() {
        let (mesh, graph, parts) = sample();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let v = StubVector {
            refs: vec![ScoredRef {
                reference: "only".into(),
                score: 0.6,
            }],
        };
        let r = PatternRetriever::new(Some(&v), None, 10);
        assert_eq!(r.retrieve(&ev, &parts).len(), 1);
    }

    /// CASE-049: 输出字段齐备。
    #[test]
    fn test_case_049_candidate_fields_present() {
        let (mesh, graph, parts) = sample();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let v = StubVector {
            refs: vec![ScoredRef {
                reference: "inst-1/pat-1".into(),
                score: 0.6,
            }],
        };
        let g = SpyGraph {
            refs: vec![ScoredRef {
                reference: "inst-1/pat-1".into(),
                score: 0.8,
            }],
            calls: Mutex::new(0),
        };
        let r = PatternRetriever::new(Some(&v), Some(&g), 10);
        let out = r.retrieve(&ev, &parts);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].pattern_ref, "inst-1/pat-1");
        assert_eq!(out[0].source_instance_id, "inst-1");
        assert!((out[0].vector_similarity - 0.6).abs() < f32::EPSILON);
        assert_eq!(out[0].graph_match_score, Some(0.8));
    }

    #[test]
    fn test_no_providers_returns_empty_not_error() {
        let (mesh, graph, parts) = sample();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let r = PatternRetriever::new(None, None, 5);
        assert!(r.retrieve(&ev, &parts).is_empty());
    }

    /// 守卫测试：本模块**已实装**
    #[test]
    fn test_module_retrieval_status_marker() {
        assert!(
            crate::retrieval::MODULE_STATUS.starts_with("implemented: "),
            "已实装功能的模块必须自称 implemented: got {:?}",
            crate::retrieval::MODULE_STATUS
        );
    }
}
