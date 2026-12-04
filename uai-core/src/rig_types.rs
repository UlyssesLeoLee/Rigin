//! # Rig 领域共享词表 (Shared Rig Vocabulary)
//!
//! 本模块承载 **跨模块共享** 的词表类型，避免 `dsl` / `partition` / `rig` 之间
//! 出现重复定义（重复定义会让同一个概念有两个真值来源，审计时必然出现漂移）。
//!
//! 依据：
//! - `UAI-BD-DSL-002`（`role` 属性：`hub` / `appendage` / `trunk` / `extremity`）
//! - `UAI-BD-DSL-003`（`JOINT` 类型标注）
//! - `UAI-DD-DSL-006`（语义校验须在编译前独立执行）

use serde::{Deserialize, Serialize};

/// 部件角色（`UAI-BD-DSL-002`）
///
/// 承载 Structural Grammar 中 Hub Rule 等规则的语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PartRole {
    /// `hub` — 中心枢纽部件（连接多个附属部件）
    Hub,
    /// `appendage` — 附属部件（从主体伸出的肢体）
    Appendage,
    /// `trunk` — 主体部件
    Trunk,
    /// `extremity` — 末端部件
    Extremity,
}

impl PartRole {
    /// DSL 字面量
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Hub => "hub",
            Self::Appendage => "appendage",
            Self::Trunk => "trunk",
            Self::Extremity => "extremity",
        }
    }

    /// 由 DSL 字面量解析（未知值返回 `None`）
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "hub" => Some(Self::Hub),
            "appendage" => Some(Self::Appendage),
            "trunk" => Some(Self::Trunk),
            "extremity" => Some(Self::Extremity),
            _ => None,
        }
    }
}

/// 关节类型（`UAI-BD-DSL-003`）
///
/// 编译时映射至 Universal Rig Graph 的关节原语。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum JointType {
    /// `rotational` — 绕主轴旋转
    Rotational,
    /// `hinge` — 单轴铰接
    Hinge,
    /// `ball` — 球形关节
    Ball,
    /// `slider` — 滑动关节
    Slider,
    /// `fixed` — 固定（焊接）
    Fixed,
}

impl JointType {
    /// DSL 字面量
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Rotational => "rotational",
            Self::Hinge => "hinge",
            Self::Ball => "ball",
            Self::Slider => "slider",
            Self::Fixed => "fixed",
        }
    }

    /// 由 DSL 字面量解析（未知值返回 `None`）
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "rotational" => Some(Self::Rotational),
            "hinge" => Some(Self::Hinge),
            "ball" => Some(Self::Ball),
            "slider" => Some(Self::Slider),
            "fixed" => Some(Self::Fixed),
            _ => None,
        }
    }

    /// 该关节类型的**默认自由度**（旋转自由度 / 平移自由度）
    ///
    /// 依据 `UAI-FR-RIG-001~003` 的关节原语语义。
    pub fn default_dof(&self) -> (u32, u32) {
        match self {
            Self::Rotational | Self::Hinge => (0, 1),
            Self::Ball => (0, 3),
            Self::Slider => (1, 0),
            Self::Fixed => (0, 0),
        }
    }
}

/// 关节自由度
///
/// `rotational` 为旋转自由度个数，`translational` 为平移自由度个数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dof {
    /// 平移自由度
    pub translational: u32,
    /// 旋转自由度
    pub rotational: u32,
}

impl Dof {
    /// 由关节类型取默认自由度
    pub fn from_joint_type(joint_type: JointType) -> Self {
        let (translational, rotational) = joint_type.default_dof();
        Self {
            translational,
            rotational,
        }
    }

    /// 总自由度
    pub fn total(&self) -> u32 {
        self.translational + self.rotational
    }
}

/// 降级模式标志
///
/// 对应 `UAI-DD-SEQ §5.2` 的降级语义：**降级不等于失败，但也不等于通过**。
/// 携带这些标志的置信度分量会被**降权**（而不是置零），
/// 见 [`crate::confidence`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DegradedMode {
    /// LLM 不可用，已回退到规则驱动假设
    LlmDegraded,
    /// 物理验证被跳过（物理引擎不可用）
    PhysicsSkipped,
}

impl DegradedMode {
    /// 标志字符串（与 `UAI-DD-SEQ §5.2` 命名一致）
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::LlmDegraded => "LlmDegraded",
            Self::PhysicsSkipped => "PhysicsSkipped",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_role_round_trip() {
        for r in [
            PartRole::Hub,
            PartRole::Appendage,
            PartRole::Trunk,
            PartRole::Extremity,
        ] {
            assert_eq!(PartRole::parse(r.as_str()), Some(r));
        }
        assert_eq!(PartRole::parse("nope"), None);
    }

    #[test]
    fn test_joint_type_round_trip() {
        for j in [
            JointType::Rotational,
            JointType::Hinge,
            JointType::Ball,
            JointType::Slider,
            JointType::Fixed,
        ] {
            assert_eq!(JointType::parse(j.as_str()), Some(j));
        }
        assert_eq!(JointType::parse("nope"), None);
    }

    #[test]
    fn test_dof_defaults_are_sane() {
        assert_eq!(Dof::from_joint_type(JointType::Ball).total(), 3);
        assert_eq!(Dof::from_joint_type(JointType::Fixed).total(), 0);
        assert_eq!(
            Dof::from_joint_type(JointType::Slider),
            Dof {
                translational: 1,
                rotational: 0
            }
        );
    }
}
