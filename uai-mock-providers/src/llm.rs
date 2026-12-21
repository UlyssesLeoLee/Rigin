//! # LLM 推理 Mock
//!
//! 依 [`UAI-MOCK-001` §C.1] 的字段与处理契约实现：按 `scenario_id` 查表。

use std::time::Duration;

use uai_core::providers::{DslCandidate, LlmError, LlmProvider};

use crate::{LlmMode, MockConfigError, ScenarioConfig};

/// LLM 推理 Mock
///
/// 按 `UAI-MOCK-001` §C.1 的处理契约实现：按 `scenario_id` 查表。
/// 场景由**实例**绑定（`scenario_id` 是配置字段），因此 `evidence_summary`
/// 只作为调用方传入的证据摘要，不参与查表。
pub struct MockLlmProvider {
    scenario_id: String,
    config: ScenarioConfig,
}

impl MockLlmProvider {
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

impl LlmProvider for MockLlmProvider {
    fn invoke(
        &self,
        _evidence_summary: &str,
        timeout_ms: u64,
    ) -> Result<Vec<DslCandidate>, LlmError> {
        match self.config.mode.unwrap_or(LlmMode::Normal) {
            LlmMode::Normal => Ok(self.config.preset_hypotheses.clone().unwrap_or_default()),
            LlmMode::Timeout => {
                // 契约要求"阻塞至 timeout_ms 后返回 Timeout"——真实阻塞，不是立即返回
                std::thread::sleep(Duration::from_millis(timeout_ms));
                Err(LlmError::Timeout { ms: timeout_ms })
            }
            LlmMode::UnparsableDsl => Ok(vec![DslCandidate {
                id: "unparsable".to_string(),
                dsl: crate::UNPARSABLE_DSL.to_string(),
                self_confidence: self.config.preset_self_confidence.unwrap_or(0.0),
                is_primary: true,
            }]),
        }
    }

    fn name(&self) -> &'static str {
        "MockLlmProvider"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MockProviderConfig;
    use std::time::Instant;

    const FIXTURE: &str = include_str!("fixtures/mock_scenarios.yaml");

    #[test]
    fn test_mock_llm_normal_returns_preset_hypotheses() {
        let p = MockLlmProvider::from_yaml(FIXTURE, "normal").expect("scenario must exist");
        let out = p.invoke("evidence", 0).expect("normal mode must succeed");
        assert_eq!(out.len(), 2);
        assert!(out[0].is_primary);
        assert_eq!(out[0].id, "h1");
        assert!((out[0].self_confidence - 0.9).abs() < f32::EPSILON);
        assert_eq!(p.name(), "MockLlmProvider");
    }

    #[test]
    fn test_mock_llm_timeout_returns_timeout_error() {
        let p = MockLlmProvider::from_yaml(FIXTURE, "timeout").expect("scenario must exist");
        let err = p.invoke("evidence", 0).expect_err("timeout mode must fail");
        assert_eq!(err, LlmError::Timeout { ms: 0 });
        assert_eq!(err.code(), "UAI-E-3010");
    }

    /// 契约要求 `mode=Timeout` **阻塞至 `timeout_ms`**——必须断言真实阻塞，
    /// 否则把 `sleep` 删掉测试仍会通过（恒真断言）。
    #[test]
    fn test_mock_llm_timeout_actually_blocks() {
        let p = MockLlmProvider::from_yaml(FIXTURE, "timeout").expect("scenario must exist");
        let timeout_ms = 60u64;
        let started = Instant::now();
        let _ = p.invoke("evidence", timeout_ms);
        let elapsed = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        assert!(
            elapsed >= timeout_ms,
            "timeout mode must block at least {timeout_ms}ms, got {elapsed}ms"
        );
    }

    #[test]
    fn test_mock_llm_unparsable_returns_invalid_dsl_text() {
        let p = MockLlmProvider::from_yaml(FIXTURE, "unparsable").expect("scenario must exist");
        let out = p
            .invoke("evidence", 0)
            .expect("unparsable mode returns text");
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].dsl, crate::UNPARSABLE_DSL);
    }

    /// `preset_self_confidence` 的**作用域**必须被夹具兑现。
    ///
    /// 该字段的契约是「仅用于 `mode=UnparsableDsl` 合成候选时的置信度；
    /// `mode=Normal` 时以各 `DslCandidate.self_confidence` 为准，配置级值**不覆盖**」。
    /// 因此:
    ///
    /// - `unparsable` 场景**必须**带 `preset_self_confidence`，否则合成候选退回 0.0；
    /// - `normal` 场景**不得**靠它表达置信度——那与各候选自带的 `self_confidence`
    ///   冲突，且在代码里根本读不到（死配置）。
    #[test]
    fn test_preset_self_confidence_only_applies_to_unparsable_mode() {
        // 正向：`unparsable` 场景的合成候选取配置级置信度
        let p = MockLlmProvider::from_yaml(FIXTURE, "unparsable").expect("scenario must exist");
        let out = p
            .invoke("evidence", 0)
            .expect("unparsable mode returns text");
        assert_eq!(out.len(), 1);
        let configured = out[0].self_confidence;
        assert!(
            (configured - 0.8).abs() < f32::EPSILON,
            "unparsable candidate must carry the configured confidence, got {configured}"
        );

        // 反向：`normal` 场景即使补上配置级置信度，也**不得**覆盖候选自带值
        let cfg = MockProviderConfig::from_yaml(FIXTURE).expect("fixture must parse");
        let normal = cfg.scenario("normal").expect("scenario must exist");
        let mut scenario = ScenarioConfig::clone(normal);
        scenario.preset_self_confidence = Some(0.1);
        let p = MockLlmProvider::with_config("normal_with_config_confidence", scenario);
        let out = p.invoke("evidence", 0).expect("normal mode must succeed");
        assert_eq!(out.len(), 2);
        let kept = out[0].self_confidence;
        assert!(
            (kept - 0.9).abs() < f32::EPSILON,
            "config-level confidence must not override the candidate's own confidence, got {kept}"
        );
    }

    #[test]
    fn test_mock_config_missing_scenario_is_error() {
        let cfg = MockProviderConfig::from_yaml(FIXTURE).expect("fixture must parse");
        let err = cfg
            .scenario("not_there")
            .expect_err("missing scenario must fail");
        assert_eq!(err.code(), "UAI-E-5001");
    }
}
