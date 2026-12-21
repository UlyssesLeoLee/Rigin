//! # 图模式匹配 Provider 端口
//!
//! trait 层次依据 [`UAI-Class-Hierarchy-Design` §5.1]，
//! 方法签名依据 [`UAI-MOCK-001` §C.3]。
//!
//! [`UAI-Class-Hierarchy-Design` §5.1]: ../../docs/03-detailed-design/UAI-Class-Hierarchy-Design.md
//! [`UAI-MOCK-001` §C.3]: ../../docs/06-mock-testing/UAI-Mock-Test-Project-Design.md

use serde::{Deserialize, Serialize};

use super::vector::ScoredRef;

/// 子图匹配查询
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SubgraphQuery {
    /// 期望的节点标签
    pub node_labels: Vec<String>,
    /// 期望的边类型
    pub edge_types: Vec<String>,
}

/// 图模式匹配端口
///
/// 处理契约（`UAI-MOCK-001` §C.3）：
/// ```text
/// match_pattern(query_subgraph) -> List<{matched_subgraph_ref, score}>
/// ```
///
/// **已登记的偏离**：`UAI-Class-Hierarchy-Design` §5.1 另有可写方法
/// `upsert(&mut self, graph: &TopologyGraph)`，其入参依赖 V1+ 的 `TopologyGraph`
/// 域类型，现阶段不存在，故当前端口为**只读**。
pub trait GraphProvider: Send + Sync {
    /// 返回匹配的子图引用
    fn match_pattern(&self, query_subgraph: &SubgraphQuery) -> Vec<ScoredRef>;

    /// Provider 名称（用于日志与注册表）
    fn name(&self) -> &'static str;
}
