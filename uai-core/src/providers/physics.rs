//! # 物理验证 Provider 端口
//!
//! trait 层次依据 [`UAI-Class-Hierarchy-Design` §5.1]，
//! 方法签名依据 [`UAI-MOCK-001` §C.2]。
//!
//! [`UAI-Class-Hierarchy-Design` §5.1]: ../../docs/03-detailed-design/UAI-Class-Hierarchy-Design.md
//! [`UAI-MOCK-001` §C.2]: ../../docs/06-mock-testing/UAI-Mock-Test-Project-Design.md

use serde::{Deserialize, Serialize};

/// 骨架假设（物理验证的输入）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigHypothesis {
    /// 假设 ID
    pub id: String,
    /// 对应的 DSL 文本
    pub dsl: String,
}

/// 运动探针（物理验证的激励）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MotionProbe {
    /// 探针名
    pub name: String,
    /// 作用轴（单位向量）
    pub axis: [f32; 3],
    /// 激励幅值
    pub magnitude: f32,
}

/// 物理验证指标
///
/// 对应 `UAI-MOCK-001` §C.2 的预置字段。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ValidationMetrics {
    /// 是否发生穿透
    pub penetration: bool,
    /// 拉伸得分
    pub stretching_score: f32,
    /// 关节不稳定得分
    pub joint_instability_score: f32,
    /// 是否整体通过
    pub overall_pass: bool,
}

/// 物理仿真失败
///
/// 对应 `UAI-E-3020` 仿真失败 / `UAI-E-3021` 产生 NaN。
/// 可经 `From` 汇入 `UaiError`（`ErrorCategory::Provider`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhysicsError {
    /// [UAI-E-3020] 物理仿真失败
    SimulationFailed {
        /// 附加上下文
        reason: String,
    },
    /// [UAI-E-3021] 物理仿真产生 NaN
    NotANumber,
}

impl PhysicsError {
    /// 错误码字符串（与 `UaiError::code()` 同形）
    pub fn code(&self) -> &'static str {
        match self {
            Self::SimulationFailed { .. } => "UAI-E-3020",
            Self::NotANumber => "UAI-E-3021",
        }
    }
}

impl std::fmt::Display for PhysicsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SimulationFailed { reason } => {
                write!(f, "[UAI-E-3020] Physics simulation failed: {reason}")
            }
            Self::NotANumber => write!(f, "[UAI-E-3021] Physics simulation produced NaN"),
        }
    }
}

impl std::error::Error for PhysicsError {}

/// 物理验证端口
///
/// 处理契约（`UAI-MOCK-001` §C.2）：
/// ```text
/// simulate(rig_hypothesis, motion_probes, timeout_ms) -> Result<ValidationMetrics, PhysicsError>
/// ```
pub trait PhysicsProvider: Send + Sync {
    /// 执行一次物理验证
    ///
    /// # Errors
    /// 仿真失败或产生 NaN 时返回对应的 [`PhysicsError`]。
    fn simulate(
        &self,
        rig_hypothesis: &RigHypothesis,
        motion_probes: &[MotionProbe],
        timeout_ms: u64,
    ) -> Result<ValidationMetrics, PhysicsError>;

    /// Provider 名称（用于日志与注册表）
    fn name(&self) -> &'static str;
}
