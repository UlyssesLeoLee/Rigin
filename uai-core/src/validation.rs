//! # 物理验证（`UAI-BD-FUNC-007` / `UAI-DD-MOD-009`）
//!
//! 依 `UAI-BD-FUNC-007 §5.7`：对每个 Rig 假设执行 Motion Probe，
//! 驱动物理仿真，检测 Penetration / Stretching / Joint Instability，
//! 输出**每假设一份**的 Validation Report（含通过/失败项与量化分数）。
//!
//! ## 降级语义（`UAI-DD-SEQ §5.2`，CASE-084）
//!
//! 物理引擎不可用时，报告必须表达"**没做**"而不是"**做失败了**"：
//!
//! | 字段 | 物理可用 | 物理不可用（降级） |
//! |---|---|---|
//! | `validation_skipped` | `false` | `true` |
//! | `overall_pass` | `Some(bool)` | **`None`**（不是 `Some(false)`） |
//! | `degraded_mode_flags` | 空 | 含 `PhysicsSkipped` |
//!
//! 把"跳过"写成"失败"会污染下游（失败会触发返工，"跳过"只应触发告警）；
//! 把"跳过"写成"通过"更糟（虚报置信度）。
//!
//! ## 判定阈值（本实现的**明确口径**）
//!
//! | 检查项 | 失败条件 |
//! |---|---|
//! | 穿透（Penetration） | `metrics.penetration == true` |
//! | 拉伸（Stretching） | `metrics.stretching_score > 0.5` |
//! | 关节不稳定（Joint Instability） | `metrics.joint_instability_score > 0.5` |
//!
//! 阈值 `0.5` 是 MVP 阶段的保守缺省，**不是**测量结果。

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

use crate::hypothesis::Hypothesis;
use crate::providers::{MotionProbe, PhysicsProvider, RigHypothesis, ValidationMetrics};
use crate::rig::Joint;
use crate::rig_types::DegradedMode;

/// 失败项的严重度阈值
pub const SCORE_THRESHOLD: f32 = 0.5;

/// 物理验证报告
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidationReport {
    /// 对应的假设 ID
    pub hypothesis_id: String,
    /// 是否通过（**降级时为 `None`** —— "没做" ≠ "失败"）
    pub overall_pass: Option<bool>,
    /// 本次验证是否被跳过
    pub validation_skipped: bool,
    /// 量化指标（MVP 三项恒存在）
    pub metrics: ValidationMetrics,
    /// 失败原因（空 = 通过）
    pub failure_reasons: Vec<String>,
    /// 降级模式标志
    pub degraded_mode_flags: Vec<DegradedMode>,
    /// 执行验证的 Provider 名
    pub provider: String,
}

impl ValidationReport {
    /// 失败项数量
    pub fn failure_count(&self) -> usize {
        self.failure_reasons.len()
    }

    /// 是否处于降级模式
    pub fn is_degraded(&self) -> bool {
        !self.degraded_mode_flags.is_empty()
    }

    /// 物理得分（`[0, 1]`，越大越好）
    ///
    /// 口径：穿透明记扣 0.5，拉伸与关节不稳定各按分值扣减，最后截断到 `[0, 1]`。
    /// **降级（跳过）时返回 `None`** —— 没有数据就没有得分，
    /// 不得用 0.0 或 1.0 冒充"已验证"。
    pub fn physics_score(&self) -> Option<f32> {
        if self.validation_skipped {
            return None;
        }
        let mut score = 1.0f32;
        if self.metrics.penetration {
            score -= 0.5;
        }
        score -= self.metrics.stretching_score;
        score -= self.metrics.joint_instability_score;
        Some(score.clamp(0.0, 1.0))
    }
}

/// 运动探针生成器（`UAI-DD-MOD-009` / CASE-081）
///
/// 对每个关节至少生成 1 个探针（轴向旋转），因此
/// **探针数 ≥ 关节数**。
pub fn generate_motion_probes(joints: &[Joint]) -> Vec<MotionProbe> {
    let mut probes = Vec::with_capacity(joints.len());
    for joint in joints {
        probes.push(MotionProbe {
            name: format!("joint_{}_axis", joint.id),
            axis: [joint.axis.x, joint.axis.y, joint.axis.z],
            magnitude: 1.0,
        });
        if joint.dof.translational > 0 {
            probes.push(MotionProbe {
                name: format!("joint_{}_translation", joint.id),
                axis: [joint.axis.x, joint.axis.y, joint.axis.z],
                magnitude: 0.1,
            });
        }
    }
    probes
}

/// 物理验证器
pub struct PhysicsValidator<'a> {
    physics: Option<&'a dyn PhysicsProvider>,
    timeout_ms: u64,
}

impl<'a> PhysicsValidator<'a> {
    /// 新建
    pub fn new(physics: Option<&'a dyn PhysicsProvider>, timeout_ms: u64) -> Self {
        Self {
            physics,
            timeout_ms,
        }
    }

    /// 执行验证
    ///
    /// 返回 `None` 表示**没有物理 Provider**（该阶段未参与），
    /// 这不是失败，而是"未启用"。调用方据此置 `PhysicsSkipped` 降级标志。
    ///
    /// # Errors
    /// 当前实现**不返回错误**：仿真失败被表达为降级报告
    /// （`validation_skipped = true`，`overall_pass = None`）。
    pub fn validate(&self, hypothesis: &Hypothesis, joints: &[Joint]) -> Option<ValidationReport> {
        let physics = self.physics?;
        let probes = generate_motion_probes(joints);
        let rig = RigHypothesis {
            id: hypothesis.id.clone(),
            dsl: hypothesis.dsl.clone(),
        };
        match physics.simulate(&rig, &probes, self.timeout_ms) {
            Ok(metrics) => Some(build_report(&hypothesis.id, metrics, physics.name())),
            Err(e) => {
                // 物理引擎不可用 → 降级（"没做"），**不是**"做失败"（CASE-084）。
                tracing::warn!(hypothesis = %hypothesis.id, error = %e, "physics validation degraded");
                Some(ValidationReport {
                    hypothesis_id: hypothesis.id.clone(),
                    overall_pass: None,
                    validation_skipped: true,
                    metrics: ValidationMetrics {
                        penetration: false,
                        stretching_score: 0.0,
                        joint_instability_score: 0.0,
                        overall_pass: false,
                    },
                    failure_reasons: vec![format!("{e}")],
                    degraded_mode_flags: vec![DegradedMode::PhysicsSkipped],
                    provider: physics.name().to_string(),
                })
            }
        }
    }
}

/// 依据指标构建报告
fn build_report(
    hypothesis_id: &str,
    metrics: ValidationMetrics,
    provider: &str,
) -> ValidationReport {
    let mut failure_reasons = Vec::new();
    if metrics.penetration {
        failure_reasons.push("penetration detected".to_string());
    }
    if metrics.stretching_score > SCORE_THRESHOLD {
        failure_reasons.push(format!(
            "stretching score {} exceeds threshold {SCORE_THRESHOLD}",
            metrics.stretching_score
        ));
    }
    if metrics.joint_instability_score > SCORE_THRESHOLD {
        failure_reasons.push(format!(
            "joint instability score {} exceeds threshold {SCORE_THRESHOLD}",
            metrics.joint_instability_score
        ));
    }
    // Provider 自报的 overall_pass 只作为**附加**条件：
    // 即使 Provider 说通过，只要本地检查发现失败项，仍判失败（避免"报喜不报忧"）。
    let passed = failure_reasons.is_empty() && metrics.overall_pass;
    ValidationReport {
        hypothesis_id: hypothesis_id.to_string(),
        overall_pass: Some(passed),
        validation_skipped: false,
        metrics,
        failure_reasons,
        degraded_mode_flags: Vec::new(),
        provider: provider.to_string(),
    }
}

/// 模块实现状态标记
pub(crate) const MODULE_STATUS: &str = "implemented: 物理验证编排已实装 (FUNC-007 / MOD-009)";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::PhysicsError;

    struct StubPhysics {
        result: std::result::Result<ValidationMetrics, PhysicsError>,
    }

    impl PhysicsProvider for StubPhysics {
        fn simulate(
            &self,
            _rig: &RigHypothesis,
            _probes: &[MotionProbe],
            _timeout_ms: u64,
        ) -> std::result::Result<ValidationMetrics, PhysicsError> {
            self.result.clone()
        }

        fn name(&self) -> &'static str {
            "StubPhysics"
        }
    }

    fn hypothesis() -> Hypothesis {
        Hypothesis {
            id: "h1".into(),
            dsl: "STRUCTURE s {}".into(),
            confidence: 0.8,
            is_primary: true,
            source_rule_refs: vec![],
            origin: crate::hypothesis::HypothesisOrigin::Llm,
            rank: None,
        }
    }

    fn joint(id: u64) -> Joint {
        Joint {
            id,
            name: format!("j{id}"),
            position: crate::mesh::Vec3::new(0.0, 0.0, 0.0),
            axis: crate::mesh::Vec3::new(0.0, 0.0, 1.0),
            dof: crate::rig_types::Dof {
                translational: 0,
                rotational: 1,
            },
            range_of_motion: crate::rig::RangeOfMotion::default_for(JointType::Hinge),
            parent: None,
            region_id: None,
            source_rule_refs: vec![],
        }
    }

    use crate::rig_types::JointType;

    #[test]
    fn test_passing_metrics_produce_passing_report() {
        let p = StubPhysics {
            result: Ok(ValidationMetrics {
                penetration: false,
                stretching_score: 0.1,
                joint_instability_score: 0.1,
                overall_pass: true,
            }),
        };
        let v = PhysicsValidator::new(Some(&p), 10);
        let report = v.validate(&hypothesis(), &[joint(0)]).expect("report");
        assert_eq!(report.overall_pass, Some(true));
        assert!(!report.validation_skipped);
        assert_eq!(report.failure_count(), 0);
        assert!(report.physics_score().expect("score") > 0.7);
    }

    #[test]
    fn test_penetration_fails_report() {
        let p = StubPhysics {
            result: Ok(ValidationMetrics {
                penetration: true,
                stretching_score: 0.0,
                joint_instability_score: 0.0,
                overall_pass: true,
            }),
        };
        let v = PhysicsValidator::new(Some(&p), 10);
        let report = v.validate(&hypothesis(), &[joint(0)]).expect("report");
        assert_eq!(report.overall_pass, Some(false));
        assert_eq!(report.failure_count(), 1);
    }

    /// CASE-084: 物理引擎不可用 → `validation_skipped=true`，`overall_pass=**None**`，
    /// 且带 `PhysicsSkipped` 降级标志。
    #[test]
    fn test_case_084_physics_unavailable_is_skipped_not_failed() {
        let p = StubPhysics {
            result: Err(PhysicsError::SimulationFailed {
                reason: "engine offline".into(),
            }),
        };
        let v = PhysicsValidator::new(Some(&p), 10);
        let report = v
            .validate(&hypothesis(), &[joint(0)])
            .expect("report must exist");
        assert!(report.validation_skipped);
        assert_eq!(
            report.overall_pass, None,
            "skipped must be None, not Some(false)"
        );
        assert!(report
            .degraded_mode_flags
            .contains(&DegradedMode::PhysicsSkipped));
        assert!(
            report.physics_score().is_none(),
            "skipped validation has no score"
        );
    }

    /// CASE-081: 探针数 ≥ 关节数，每个关节至少 1 个探针。
    #[test]
    fn test_case_081_motion_probes_cover_every_joint() {
        let joints = vec![joint(0), joint(1), joint(2)];
        let probes = generate_motion_probes(&joints);
        assert!(probes.len() >= joints.len());
        for joint in &joints {
            assert!(
                probes
                    .iter()
                    .any(|p| p.name.contains(&joint.id.to_string())),
                "joint {} must have at least one probe",
                joint.id
            );
        }
    }

    /// 无 Provider 时返回 None（"未参与" != "失败"）。
    #[test]
    fn test_no_provider_returns_none() {
        let v = PhysicsValidator::new(None, 10);
        assert!(v.validate(&hypothesis(), &[joint(0)]).is_none());
    }

    /// 守卫测试：本模块**已实装**
    #[test]
    fn test_module_validation_status_marker() {
        assert!(
            crate::validation::MODULE_STATUS.starts_with("implemented: "),
            "已实装功能的模块必须自称 implemented: got {:?}",
            crate::validation::MODULE_STATUS
        );
    }
}
