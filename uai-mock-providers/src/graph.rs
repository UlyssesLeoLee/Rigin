//! # 图模式匹配 Mock 与参考实现
//!
//! 依 [`UAI-MOCK-001` §C.3]：Mock 返回**预置匹配结果**；
//! 另附 `PetgraphGraphProvider` 作为**参考实现**，执行真实 petgraph 遍历，
//! 使 `petgraph` 依赖由"仅声明"变为"实际使用"。

use uai_core::providers::{GraphProvider, ScoredRef, SubgraphQuery};

use crate::{MockConfigError, ScenarioConfig};

/// 图模式匹配 Mock（预置匹配结果）
pub struct MockGraphStore {
    scenario_id: String,
    config: ScenarioConfig,
}

impl MockGraphStore {
    /// 用 YAML 与场景 ID 构造
    ///
    /// # Errors
    /// YAML 解析失败（含未知字段）或场景不存在时返回错误。
    pub fn from_yaml(yaml: &str, scenario_id: &str) -> Result<Self, MockConfigError> {
        let cfg = crate::MockProviderConfig::from_yaml(yaml)?;
        let scenario = cfg.scenario(scenario_id)?;
        Ok(Self::with_config(scenario_id, scenario.clone()))
    }

    /// 用预置配置构造
    pub fn with_config(scenario_id: impl Into<String>, config: ScenarioConfig) -> Self {
        Self {
            scenario_id: scenario_id.into(),
            config,
        }
    }

    /// 场景 ID
    pub fn scenario_id(&self) -> &str {
        &self.scenario_id
    }
}

impl GraphProvider for MockGraphStore {
    fn match_pattern(&self, _query_subgraph: &SubgraphQuery) -> Vec<ScoredRef> {
        self.config
            .preset_matches
            .clone()
            .unwrap_or_default()
            .into_iter()
            .filter(|m| m.score.is_finite())
            .collect()
    }

    fn name(&self) -> &'static str {
        "MockGraphStore"
    }
}

/// 真实 petgraph 后端图匹配（参考实现）
///
/// 与 [`MockGraphStore`] 的区别：执行真实图遍历。
pub struct PetgraphGraphProvider {
    graph: petgraph::graph::DiGraph<String, String>,
}

impl PetgraphGraphProvider {
    /// 新建空图
    pub fn new() -> Self {
        Self {
            graph: petgraph::graph::DiGraph::new(),
        }
    }

    /// 添加节点（标签）
    pub fn add_node(&mut self, label: impl Into<String>) -> petgraph::graph::NodeIndex {
        self.graph.add_node(label.into())
    }

    /// 添加边（类型）
    pub fn add_edge(
        &mut self,
        from: petgraph::graph::NodeIndex,
        to: petgraph::graph::NodeIndex,
        edge_type: impl Into<String>,
    ) -> petgraph::graph::EdgeIndex {
        self.graph.add_edge(from, to, edge_type.into())
    }

    /// 节点数
    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    /// 边数
    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }
}

impl Default for PetgraphGraphProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphProvider for PetgraphGraphProvider {
    fn match_pattern(&self, query_subgraph: &SubgraphQuery) -> Vec<ScoredRef> {
        let mut out: Vec<ScoredRef> = Vec::new();
        // 节点匹配: 标签命中 → 分数 1.0
        for idx in self.graph.node_indices() {
            let label = &self.graph[idx];
            if query_subgraph.node_labels.is_empty()
                || query_subgraph.node_labels.iter().any(|l| l == label)
            {
                out.push(ScoredRef {
                    reference: format!("node:{label}"),
                    score: 1.0,
                });
            }
        }
        // 边匹配: 类型命中 → 分数 0.5
        for idx in self.graph.edge_indices() {
            let edge_type = &self.graph[idx];
            if query_subgraph.edge_types.is_empty()
                || query_subgraph.edge_types.iter().any(|t| t == edge_type)
            {
                out.push(ScoredRef {
                    reference: format!("edge:{edge_type}"),
                    score: 0.5,
                });
            }
        }
        // 确定性排序: 分数降序, 同分按 reference 升序
        out.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.reference.cmp(&b.reference))
        });
        out
    }

    fn name(&self) -> &'static str {
        "PetgraphGraphProvider"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("fixtures/mock_scenarios.yaml");

    #[test]
    fn test_mock_graph_store_returns_preset_matches() {
        let p = MockGraphStore::from_yaml(FIXTURE, "graph").expect("scenario must exist");
        let out = p.match_pattern(&SubgraphQuery::default());
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].reference, "sub-1");
        assert_eq!(p.name(), "MockGraphStore");
    }

    #[test]
    fn test_petgraph_provider_matches_nodes_and_edges() {
        let mut p = PetgraphGraphProvider::new();
        let a = p.add_node("rig");
        let b = p.add_node("joint");
        p.add_edge(a, b, "connects");
        assert_eq!(p.node_count(), 2);
        assert_eq!(p.edge_count(), 1);

        let out = p.match_pattern(&SubgraphQuery {
            node_labels: vec!["rig".into()],
            edge_types: vec!["connects".into()],
        });
        assert_eq!(out.len(), 2);
        // 节点匹配分高于边匹配分
        assert_eq!(out[0].reference, "node:rig");
        assert_eq!(out[1].reference, "edge:connects");
        assert!(out[0].score > out[1].score);
        assert_eq!(p.name(), "PetgraphGraphProvider");
    }

    /// 排序不变量（分数非增 + 同分按 reference 升序）。
    /// 比"两次调用相等"更强——后者对纯函数恒真，不构成约束。
    #[test]
    fn test_petgraph_provider_ordering_is_monotonic_and_stable() {
        let mut p = PetgraphGraphProvider::new();
        let a = p.add_node("z");
        let b = p.add_node("a");
        p.add_edge(a, b, "e");
        let out = p.match_pattern(&SubgraphQuery::default());
        assert!(out.len() >= 2);
        for w in out.windows(2) {
            assert!(w[0].score >= w[1].score, "scores must be non-increasing");
            if (w[0].score - w[1].score).abs() < f32::EPSILON {
                assert!(
                    w[0].reference <= w[1].reference,
                    "ties must be ordered by reference"
                );
            }
        }
    }
}
