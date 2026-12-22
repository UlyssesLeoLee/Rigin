//! # UAI Mock Providers
//!
//! 4 类外部 Provider 的 Mock 实现（`PoC` 阶段），依 [`UAI-MOCK-001` §C.1-§C.3]：
//! - [`llm::MockLlmProvider`] — LLM 推理（YAML 驱动）
//! - [`physics::MockPhysicsProvider`] — 物理验证（位姿检查）
//! - [`vector::MockVectorStore`] — 向量检索（预置 Top-K 候选）
//! - [`graph::MockGraphStore`] — 图模式匹配（预置匹配结果）
//!
//! 另附 2 个**参考实现**（非 mock 契约的一部分，用于交叉校验 mock 的行为）：
//! - [`vector::InMemoryVectorProvider`] — 真实暴力 L2 检索
//! - [`graph::PetgraphGraphProvider`] — 真实 petgraph 后端
//!
//! 端口 (trait) 定义在域层 [`uai_core::providers`]，本 crate 是**基础设施层**实现。
//! YAML 场景资产集中存放在 [`fixtures/`](fixtures/) 目录（测试资产集中一处，不进产品代码）。
//!
//! [`UAI-MOCK-001` §C.1-§C.3]: ../../docs/06-mock-testing/UAI-Mock-Test-Project-Design.md
//! [`uai_core::providers`]: ../uai-core/src/providers/mod.rs

#![warn(missing_docs)]
#![deny(rust_2018_idioms)]
#![forbid(unsafe_code)]

pub mod graph;
pub mod llm;
pub mod physics;
pub mod registry;
pub mod vector;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uai_core::error::UaiError;

pub use graph::{MockGraphStore, PetgraphGraphProvider};
pub use llm::MockLlmProvider;
pub use physics::MockPhysicsProvider;
pub use registry::{
    mock_backend_id, BackendRegistry, MockPort, BACKEND_LOCAL_GRAPH, BACKEND_LOCAL_VECTOR,
};
pub use vector::{InMemoryVectorProvider, MockVectorStore};

/// 仓库内 YAML 场景资产（**测试资产**，供跨 crate 集成测试引用）
///
/// 与本文件内的单元测试共用同一份资产，避免"测试用的配置与产品用的配置漂移"。
pub const MOCK_SCENARIOS_YAML: &str = include_str!("fixtures/mock_scenarios.yaml");

/// 不可解析的 DSL 样例（`mode = UnparsableDsl` 场景返回）
///
/// 交由下游 `DslValidator` 触发解析失败——**本 Provider 不自行判定**，
/// 以保持"错误发生在真正拥有解析规则的层"这一分层原则。
pub const UNPARSABLE_DSL: &str = "module unclosed { dsl = ";

/// Mock 配置解析失败
#[derive(Debug)]
pub enum MockConfigError {
    /// [UAI-E-5021] Mock 配置文件解析失败
    ConfigParse {
        /// 附加上下文
        reason: String,
    },
    /// [UAI-E-5001] 必需配置缺失（请求的场景不存在）
    MissingConfig {
        /// 场景 ID
        scenario_id: String,
    },
}

impl MockConfigError {
    /// 错误码字符串
    pub fn code(&self) -> &'static str {
        match self {
            Self::ConfigParse { .. } => "UAI-E-5021",
            Self::MissingConfig { .. } => "UAI-E-5001",
        }
    }
}

impl std::fmt::Display for MockConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConfigParse { reason } => {
                write!(f, "[UAI-E-5021] Mock config parse error: {reason}")
            }
            Self::MissingConfig { scenario_id } => {
                write!(f, "[UAI-E-5001] Mock scenario not found: {scenario_id}")
            }
        }
    }
}

impl std::error::Error for MockConfigError {}

/// mock 配置错误统一汇入 `UaiError`（`ErrorCategory::Config`）
///
/// 依据 `UAI-Coding-Standards` §5.4「错误转换用 `From` 实现」。
///
/// **本 impl 落在基础设施层（本 crate）而非 `uai-core`**：`MockConfigError` 是本 crate 的
/// 本地类型，孤儿规则不允许在 `uai-core` 里为它实现外部 trait。
/// 语义归属不变（配置错误仍由基础设施层产生），只是**汇入统一错误通道**，
/// 使调用方可以用同一套 `code()` / `category()` 处理。
impl From<MockConfigError> for UaiError {
    fn from(e: MockConfigError) -> Self {
        match e {
            MockConfigError::ConfigParse { reason } => Self::ConfigParseError { reason },
            MockConfigError::MissingConfig { scenario_id } => Self::MissingConfig { scenario_id },
        }
    }
}

/// LLM 响应模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LlmMode {
    /// 正常返回预置假设
    Normal,
    /// 阻塞至超时后返回 `LlmError::Timeout`
    Timeout,
    /// 返回语法非法的 DSL 文本
    UnparsableDsl,
}

/// 单个场景的预置配置
///
/// 字段对应 `UAI-MOCK-001` §C.1（LLM）、§C.2（物理）、§C.3（向量/图）。
///
/// **`deny_unknown_fields`**：字段名拼错时**必须报错**，不得静默忽略。
/// 静默忽略会让"本应失败的场景"变成假绿。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScenarioConfig {
    /// LLM 响应模式
    #[serde(default)]
    pub mode: Option<LlmMode>,
    /// `mode=Normal` 时的预置 DSL 候选（含主假设与备选假设）
    #[serde(default)]
    pub preset_hypotheses: Option<Vec<uai_core::providers::DslCandidate>>,
    /// 预置的 LLM 自报置信度
    ///
    /// **作用域**：仅用于 `mode=UnparsableDsl` 合成候选时的置信度。
    /// `mode=Normal` 时以各 `DslCandidate.self_confidence` 为准，配置级值**不覆盖**。
    #[serde(default)]
    pub preset_self_confidence: Option<f32>,
    /// 预置穿透结果
    #[serde(default)]
    pub preset_penetration: Option<bool>,
    /// 预置拉伸得分
    #[serde(default)]
    pub preset_stretching_score: Option<f32>,
    /// 预置关节不稳定得分
    #[serde(default)]
    pub preset_joint_instability_score: Option<f32>,
    /// 预置整体是否通过
    ///
    /// **缺省语义 = `false`（保守）**：未声明即"未通过"，
    /// 避免"缺字段"被读成"默认健康"而造成假绿。
    #[serde(default)]
    pub preset_overall_pass: Option<bool>,
    /// 预置向量检索候选
    #[serde(default)]
    pub preset_candidates: Option<Vec<uai_core::providers::ScoredRef>>,
    /// 预置图匹配结果
    #[serde(default)]
    pub preset_matches: Option<Vec<uai_core::providers::ScoredRef>>,
}

/// Mock 配置文件（YAML）
///
/// **`deny_unknown_fields`**：顶层未知键同样报错。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MockProviderConfig {
    /// 场景 ID → 预置配置
    #[serde(default)]
    pub scenarios: BTreeMap<String, ScenarioConfig>,
}

impl MockProviderConfig {
    /// 从 YAML 文本解析
    ///
    /// # Errors
    /// YAML 语法错误或存在未知字段时返回 [`MockConfigError::ConfigParse`]。
    pub fn from_yaml(yaml: &str) -> Result<Self, MockConfigError> {
        serde_yaml::from_str(yaml).map_err(|e| MockConfigError::ConfigParse {
            reason: e.to_string(),
        })
    }

    /// 取场景配置
    ///
    /// # Errors
    /// 场景不存在时返回 [`MockConfigError::MissingConfig`]。
    pub fn scenario(&self, scenario_id: &str) -> Result<&ScenarioConfig, MockConfigError> {
        self.scenarios
            .get(scenario_id)
            .ok_or_else(|| MockConfigError::MissingConfig {
                scenario_id: scenario_id.to_string(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 仓库内 YAML 场景资产（`fixtures/` 目录，与产品代码分离）
    const FIXTURE: &str = include_str!("fixtures/mock_scenarios.yaml");

    fn cfg() -> MockProviderConfig {
        MockProviderConfig::from_yaml(FIXTURE).expect("fixture YAML must parse")
    }

    #[test]
    fn test_mock_config_parses_all_scenarios() {
        let c = cfg();
        // 7 个场景：normal / timeout / unparsable / physics_fail / physics_pass /
        // vector / graph（`physics_pass` 是 EXIT-004 的「物理通过」对照资产）
        assert_eq!(c.scenarios.len(), 7);
        assert!(c.scenario("normal").is_ok());
        assert!(c.scenario("nope").is_err());
    }

    /// 未知字段必须报错——否则拼错的字段会被静默忽略，"应失败的场景"变假绿。
    #[test]
    fn test_mock_config_rejects_unknown_field() {
        let yaml = r"
scenarios:
  broken:
    preset_overall_pas: false
    preset_penetraton: true
";
        let err = MockProviderConfig::from_yaml(yaml).expect_err("unknown field must be rejected");
        assert!(matches!(err, MockConfigError::ConfigParse { .. }));
        assert_eq!(err.code(), "UAI-E-5021");
    }

    #[test]
    fn test_mock_config_rejects_unknown_top_level_key() {
        let yaml = "scenarios: {}\nunknown_root: 1\n";
        let err =
            MockProviderConfig::from_yaml(yaml).expect_err("unknown root key must be rejected");
        assert!(matches!(err, MockConfigError::ConfigParse { .. }));
    }

    /// B-22：两个变体都必须**汇入统一错误通道**，且码 / 分类与转换前一致。
    ///
    /// happy path：`from_yaml` 失败 ⇒ `UAI-E-5021`；`scenario()` 缺失 ⇒ `UAI-E-5001`。
    /// error path：两者**不得互相串码**（否则调用方无法区分「配置缺失」与「解析失败」）。
    #[test]
    fn test_mock_config_error_converts_into_uai_error() {
        let parse_err = MockProviderConfig::from_yaml("scenarios: {}\nunknown_root: 1\n")
            .expect_err("unknown root key must be rejected");
        let converted: UaiError = parse_err.into();
        assert_eq!(converted.code(), "UAI-E-5021");
        assert_eq!(converted.category(), uai_core::error::ErrorCategory::Config);
        assert!(converted.to_string().contains("unknown_root"));

        let missing_err = cfg()
            .scenario("definitely-absent")
            .expect_err("absent scenario must be rejected");
        let converted: UaiError = missing_err.into();
        assert_eq!(converted.code(), "UAI-E-5001");
        assert_eq!(converted.category(), uai_core::error::ErrorCategory::Config);
        assert!(converted.to_string().contains("definitely-absent"));
    }
}
