//! # 物理验证 Mock
//!
//! 依 [`UAI-MOCK-001` §C.2] 的字段与处理契约实现：按 `scenario_id` 查表，
//! **不执行真实仿真**。

use uai_core::providers::{
    MotionProbe, PhysicsError, PhysicsProvider, RigHypothesis, ValidationMetrics,
};

use crate::{MockConfigError, ScenarioConfig};

/// 物理验证 Mock
pub struct MockPhysicsProvider {
    scenario_id: String,
    config: ScenarioConfig,
}

impl MockPhysicsProvider {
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

impl PhysicsProvider for MockPhysicsProvider {
    fn simulate(
        &self,
        _rig_hypothesis: &RigHypothesis,
        _motion_probes: &[MotionProbe],
        _timeout_ms: u64,
    ) -> Result<ValidationMetrics, PhysicsError> {
        let metrics = ValidationMetrics {
            penetration: self.config.preset_penetration.unwrap_or(false),
            stretching_score: self.config.preset_stretching_score.unwrap_or(0.0),
            joint_instability_score: self.config.preset_joint_instability_score.unwrap_or(0.0),
            // 缺省 = false（保守）：未声明"通过"就不得报通过
            overall_pass: self.config.preset_overall_pass.unwrap_or(false),
        };
        // 预置值出现 NaN 时按 UAI-E-3021 处理（不静默通过）
        if metrics.stretching_score.is_nan() || metrics.joint_instability_score.is_nan() {
            return Err(PhysicsError::NotANumber);
        }
        Ok(metrics)
    }

    fn name(&self) -> &'static str {
        "MockPhysicsProvider"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("fixtures/mock_scenarios.yaml");

    fn hypothesis() -> RigHypothesis {
        RigHypothesis {
            id: "h1".into(),
            dsl: "module main {}".into(),
        }
    }

    #[test]
    fn test_mock_physics_returns_preset_metrics() {
        let p =
            MockPhysicsProvider::from_yaml(FIXTURE, "physics_fail").expect("scenario must exist");
        let m = p.simulate(&hypothesis(), &[], 0).expect("preset metrics");
        assert!(m.penetration);
        assert!(!m.overall_pass);
        assert!((m.stretching_score - 0.9).abs() < f32::EPSILON);
        assert_eq!(p.name(), "MockPhysicsProvider");
    }

    /// 缺省 `preset_overall_pass` 时必须**不通过**——避免"缺字段 = 默认健康"的假绿。
    #[test]
    fn test_mock_physics_absent_overall_pass_defaults_to_fail() {
        let cfg = ScenarioConfig {
            preset_penetration: Some(true),
            ..ScenarioConfig::default()
        };
        let p = MockPhysicsProvider::with_config("no_overall_pass", cfg);
        let m = p.simulate(&hypothesis(), &[], 0).expect("metrics");
        assert!(
            !m.overall_pass,
            "absent preset_overall_pass must not default to pass"
        );
    }

    /// 预置 NaN 必须按 UAI-E-3021 报错，不得静默通过。
    #[test]
    fn test_mock_physics_nan_preset_yields_error_not_silent_pass() {
        let cfg = ScenarioConfig {
            preset_stretching_score: Some(f32::NAN),
            preset_overall_pass: Some(true),
            ..ScenarioConfig::default()
        };
        let p = MockPhysicsProvider::with_config("nan_case", cfg);
        let err = p
            .simulate(&hypothesis(), &[], 0)
            .expect_err("NaN preset must not pass silently");
        assert_eq!(err, PhysicsError::NotANumber);
        assert_eq!(err.code(), "UAI-E-3021");
    }
}
