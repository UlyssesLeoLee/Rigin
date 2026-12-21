//! # 向量检索 Mock 与参考实现
//!
//! 依 [`UAI-MOCK-001` §C.3]：Mock 返回**预置固定候选**（不做真实相似度计算）；
//! 另附 `InMemoryVectorProvider` 作为**参考实现**，执行真实暴力 L2。

use uai_core::providers::{ScoredRef, VectorProvider};

use crate::{MockConfigError, ScenarioConfig};

/// 向量检索 Mock（预置 Top-K）
///
/// 返回长度**可以小于** `top_k`，用于验证候选不足时的下游处理。
pub struct MockVectorStore {
    scenario_id: String,
    config: ScenarioConfig,
}

impl MockVectorStore {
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

impl VectorProvider for MockVectorStore {
    fn query(&self, _vector: &[f32], top_k: usize) -> Vec<ScoredRef> {
        self.config
            .preset_candidates
            .clone()
            .unwrap_or_default()
            .into_iter()
            // **顺序要紧**：先过滤非有限分数，再截断到 `top_k`。
            // 反过来的话，一个分数非有限的预置候选会白白占掉一个 `top_k` 名额，
            // 使结果条数少于"本来可给出的候选数"——非法数据不该参与名额分配。
            // 这与参考实现 `InMemoryVectorProvider::query` 的"先过滤、后截断"一致。
            .filter(|c| c.score.is_finite())
            .take(top_k)
            .collect()
    }

    fn name(&self) -> &'static str {
        "MockVectorStore"
    }
}

/// 内存暴力 L2 向量检索（参考实现）
///
/// 与 [`MockVectorStore`] 的区别：**执行真实 L2 距离计算**。
/// 用于交叉校验 mock 的排序语义，不代表生产实现。
pub struct InMemoryVectorProvider {
    entries: Vec<(String, Vec<f32>)>,
}

impl InMemoryVectorProvider {
    /// 新建空索引
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// 插入一条向量
    pub fn insert(&mut self, reference: impl Into<String>, vector: Vec<f32>) {
        self.entries.push((reference.into(), vector));
    }

    /// 条目数
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否为空
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Default for InMemoryVectorProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl VectorProvider for InMemoryVectorProvider {
    fn query(&self, vector: &[f32], top_k: usize) -> Vec<ScoredRef> {
        // 查询向量含非有限分量时**不产出候选**：分数将无法比较，
        // 静默外泄 NaN 会破坏排序并把脏数据交给调用方。
        if !vector.iter().all(|v| v.is_finite()) {
            return Vec::new();
        }
        let mut scored: Vec<ScoredRef> = self
            .entries
            .iter()
            .filter(|(_, v)| v.len() == vector.len() && v.iter().all(|x| x.is_finite()))
            .map(|(reference, v)| {
                let dist_sq: f32 = v
                    .iter()
                    .zip(vector.iter())
                    .map(|(a, b)| (a - b) * (a - b))
                    .sum();
                // 分数 = 1 / (1 + 距离平方)，单调递减且有界
                ScoredRef {
                    reference: reference.clone(),
                    score: 1.0 / (1.0 + dist_sq),
                }
            })
            .collect();
        // 确定性排序: 分数降序, 同分按 reference 升序
        scored.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.reference.cmp(&b.reference))
        });
        scored.truncate(top_k);
        scored
    }

    fn name(&self) -> &'static str {
        "InMemoryVectorProvider"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("fixtures/mock_scenarios.yaml");

    #[test]
    fn test_mock_vector_store_returns_preset_candidates_and_may_be_short() {
        let p = MockVectorStore::from_yaml(FIXTURE, "vector").expect("scenario must exist");
        let out = p.query(&[1.0, 0.0], 10);
        assert_eq!(out.len(), 2);
        // top_k 小于候选数时截断
        assert_eq!(p.query(&[1.0, 0.0], 1).len(), 1);
        assert_eq!(p.name(), "MockVectorStore");
    }

    #[test]
    fn test_mock_vector_store_top_k_zero_returns_empty() {
        let p = MockVectorStore::from_yaml(FIXTURE, "vector").expect("scenario must exist");
        assert!(p.query(&[1.0, 0.0], 0).is_empty());
    }

    /// 分数非有限的预置候选**不得**占用 `top_k` 名额。
    ///
    /// 过滤必须发生在截断**之前**：否则一个 `NaN` 候选会让结果比"实际可用的
    /// 候选数"更短——非法数据本该被剔除，而不是让下游少拿一个有效候选。
    #[test]
    fn test_mock_vector_store_filters_non_finite_scores_before_truncating() {
        let cfg = ScenarioConfig {
            preset_candidates: Some(vec![
                ScoredRef {
                    reference: "bad".to_string(),
                    score: f32::NAN,
                },
                ScoredRef {
                    reference: "good-a".to_string(),
                    score: 0.9,
                },
                ScoredRef {
                    reference: "good-b".to_string(),
                    score: 0.3,
                },
            ]),
            ..ScenarioConfig::default()
        };
        let p = MockVectorStore::with_config("non_finite_score", cfg);
        let out = p.query(&[1.0, 0.0], 2);
        assert_eq!(out.len(), 2, "top_k must count usable candidates");
        assert_eq!(out[0].reference, "good-a");
        assert_eq!(out[1].reference, "good-b");
    }

    #[test]
    fn test_in_memory_vector_provider_computes_real_l2_ranking() {
        let mut p = InMemoryVectorProvider::new();
        p.insert("near", vec![1.0, 0.0]);
        p.insert("far", vec![0.0, 5.0]);
        let out = p.query(&[1.0, 0.0], 2);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].reference, "near");
        assert!(out[0].score > out[1].score);
        // 维度不匹配的条目被排除
        let mut q = InMemoryVectorProvider::new();
        q.insert("dim3", vec![1.0, 0.0, 0.0]);
        assert!(q.query(&[1.0, 0.0], 2).is_empty());
    }

    /// 非有限查询向量**不得**产出候选——否则 NaN 分数会静默外泄并破坏排序。
    #[test]
    fn test_in_memory_vector_provider_rejects_non_finite_query() {
        let mut p = InMemoryVectorProvider::new();
        p.insert("good", vec![1.0, 0.0]);
        let out = p.query(&[f32::NAN, 0.0], 2);
        assert!(out.is_empty(), "non-finite query must not leak NaN scores");
    }

    /// 排序不变量：分数必须**严格非增**且同分按 reference 升序——
    /// 这比"两次调用相等"（纯函数恒真）更能约束实现。
    #[test]
    fn test_in_memory_vector_provider_score_ordering_is_monotonic() {
        let mut p = InMemoryVectorProvider::new();
        p.insert("a", vec![0.0, 0.0]);
        p.insert("b", vec![1.0, 0.0]);
        p.insert("c", vec![2.0, 0.0]);
        let out = p.query(&[0.0, 0.0], 3);
        assert_eq!(out.len(), 3);
        for w in out.windows(2) {
            assert!(
                w[0].score >= w[1].score,
                "scores must be non-increasing: {:?} then {:?}",
                w[0],
                w[1]
            );
        }
        assert_eq!(out[0].reference, "a");
    }
}
