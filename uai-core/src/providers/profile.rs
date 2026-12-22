//! # Provider 配置档（仅配置切换的载体）
//!
//! `UAI-POC-EXIT-008`：「全部 Mock Provider 严格实现 `UAI-MOCK-001` 定义的契约，
//! **替换为真实 Provider 时核心模块代码不需要修改（仅配置切换）**」。
//! 本模块是该准则的**域层载体**：把"哪个端口绑定哪个实现"从代码里抽成**数据**。
//!
//! ## 分层
//!
//! 域层（`uai-core`）只定义**配置的数据形状**与**装配的契约**，**不知道**有哪些具体实现：
//!
//! - [`ProviderProfile`] —— 每个端口一个**不透明后端标识**（[`BackendId`]）；
//! - [`ProviderRegistry`](crate::providers::registry::ProviderRegistry) ——「按标识取出端口实现」的端口定义。
//!
//! 具体实现由基础设施层（`uai-mock-providers`）注册。依赖方向仍是 **外层 → 内层**。
//!
//! ## 不透明性（重要）
//!
//! 后端标识对本模块是**纯字符串**：域层不解析、不校验其结构，
//! 也不假设"mock"与"真实"实现有何差别 —— 它只负责把标识**原样**转交注册表。
//! 这样"换成真实 Provider"才真的只是**改一个字符串**。
//!
//! ## 配置档为空时
//!
//! 四端口全为 `None` 即 [`ProviderProfile::empty`]，装配结果是"全部端口未配置"
//! ⇒ 流水线走**降级路径**（与 [`crate::pipeline::PipelineProviders::default`] 同义）。
//!
//! [`UAI-POC-EXIT-008`]: ../../docs/04-poc-plan/05-exit-criteria.md

use serde::{Deserialize, Serialize};

/// 后端标识（**不透明字符串**）
///
/// 由基础设施层解释：域层既不校验其结构，也不假设它指向 mock 还是真实实现。
pub type BackendId = String;

/// Provider 配置档：每个端口一个后端标识
///
/// `None` = 该端口**不装配**（调用方须自行处理"端口缺失"这一降级分支）；
/// `Some(id)` = 该端口绑定到标识为 `id` 的实现。
///
/// `deny_unknown_fields`：拼错的键必须**报错**，不得静默忽略 ——
/// 否则"本想切换到真实 Provider"的配置会退化成"什么都没切换"，
/// 而配置本身看起来完全正常（与 mock 侧 `deny_unknown_fields` 的同一原则）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderProfile {
    /// LLM 推理端口的后端标识
    #[serde(default)]
    pub llm: Option<BackendId>,
    /// 物理验证端口的后端标识
    #[serde(default)]
    pub physics: Option<BackendId>,
    /// 向量检索端口的后端标识
    #[serde(default)]
    pub vector: Option<BackendId>,
    /// 图匹配端口的后端标识
    #[serde(default)]
    pub graph: Option<BackendId>,
}

impl ProviderProfile {
    /// 四端口全部不装配的配置档
    pub fn empty() -> Self {
        Self::default()
    }

    /// 是否四端口全空
    pub fn is_empty(&self) -> bool {
        self.llm.is_none()
            && self.physics.is_none()
            && self.vector.is_none()
            && self.graph.is_none()
    }

    /// 逐端口列出（标识，端口名）——供注册表自检与诊断输出使用
    ///
    /// 顺序固定为 **LLM → 物理 → 向量 → 图**，保证遍历结果确定。
    pub fn backends(&self) -> Vec<(&'static str, Option<&BackendId>)> {
        vec![
            ("llm", self.llm.as_ref()),
            ("physics", self.physics.as_ref()),
            ("vector", self.vector.as_ref()),
            ("graph", self.graph.as_ref()),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_profile_has_no_backends() {
        let p = ProviderProfile::empty();
        assert!(p.is_empty());
        assert_eq!(p.backends().len(), 4);
        assert!(p.backends().iter().all(|(_, id)| id.is_none()));
    }

    /// 端口顺序必须固定 —— 否则"配置档遍历"的输出顺序会随实现变动。
    #[test]
    fn test_backends_order_is_fixed() {
        let p = ProviderProfile {
            llm: Some("a".into()),
            physics: Some("b".into()),
            vector: Some("c".into()),
            graph: Some("d".into()),
        };
        let names: Vec<&str> = p.backends().iter().map(|(n, _)| *n).collect();
        assert_eq!(names, vec!["llm", "physics", "vector", "graph"]);
        assert!(!p.is_empty());
    }

    /// 未知键必须报错 —— 否则"拼错的配置"会静默退化成"没切换"。
    #[test]
    fn test_profile_rejects_unknown_field() {
        let err = serde_json::from_str::<ProviderProfile>(r#"{"llm":"x","llmm":"y"}"#)
            .expect_err("unknown field must be rejected");
        assert!(err.to_string().contains("llmm"));
    }

    /// 合法配置可往返序列化 —— 配置档要能被外部系统写出来再读回去。
    #[test]
    fn test_profile_round_trips_through_json() {
        let p = ProviderProfile {
            llm: Some("mock:llm/normal".into()),
            physics: None,
            vector: Some("local:vector".into()),
            graph: None,
        };
        let text = serde_json::to_string(&p).expect("serialize");
        let back: ProviderProfile = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(p, back);
    }
}
