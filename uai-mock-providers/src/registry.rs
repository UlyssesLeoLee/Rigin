//! # 后端注册表（基础设施层）
//!
//! 把**后端标识**装配成端口实现 —— `UAI-POC-EXIT-008`
//! 「替换为真实 Provider 时核心模块代码不需要修改（仅配置切换）」的**基础设施侧**。
//!
//! ## 职责边界
//!
//! - **域层**（`uai-core`）定义 [`uai_core::providers::ProviderProfile`]（配置）与
//!   [`uai_core::providers::ProviderRegistry`]（装配契约）；
//! - **本 crate**（基础设施层）注册**具体实现**：mock 场景 ＋ 真实本地参考实现。
//!
//! 核心模块只看见 `&dyn XxxProvider`，因此把 `mock:vector/vector` 换成
//! `local:vector` **只是换一个字符串**，核心代码一行不动。
//!
//! ## 后端标识命名
//!
//! `mock:<端口>/<场景>`（如 `mock:llm/normal`）与 `local:<端口>`（如 `local:vector`）。
//! 标识对域层**不透明**；域层原样转交注册表，注册表按**端口分别查表** ——
//! 于是"标识注册在错误的端口下"是可检出的错误（查不到 ⇒ `UAI-E-3001`），
//! 而不是悄悄生效。
//!
//! ## 端口归属的推导规则（mock 场景）
//!
//! 场景配置里**哪些预置字段存在**，决定它能支撑哪个端口：
//!
//! | 字段 | 端口 |
//! |---|---|
//! | `mode` | LLM |
//! | `preset_penetration` / `preset_stretching_score` / `preset_joint_instability_score` / `preset_overall_pass` | 物理 |
//! | `preset_candidates` | 向量 |
//! | `preset_matches` | 图 |
//!
//! 一个场景可同时支撑多个端口（如既有 `mode` 又有 `preset_candidates`），
//! 此时**每个**受影响的端口都会注册一个后端。

use std::collections::BTreeMap;

use uai_core::error::UaiError;
use uai_core::evidence::EVIDENCE_DIM;
use uai_core::providers::{
    GraphProvider, LlmProvider, PhysicsProvider, ProviderRegistry, VectorProvider,
};

use crate::graph::{MockGraphStore, PetgraphGraphProvider};
use crate::llm::MockLlmProvider;
use crate::physics::MockPhysicsProvider;
use crate::vector::{InMemoryVectorProvider, MockVectorStore};
use crate::{MockConfigError, MockProviderConfig, ScenarioConfig};

/// 真实本地向量实现的后端标识
pub const BACKEND_LOCAL_VECTOR: &str = "local:vector";
/// 真实本地图实现的后端标识
pub const BACKEND_LOCAL_GRAPH: &str = "local:graph";

/// mock 场景可支撑的端口
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MockPort {
    /// LLM 推理端口
    Llm,
    /// 物理验证端口
    Physics,
    /// 向量检索端口
    Vector,
    /// 图匹配端口
    Graph,
}

impl MockPort {
    /// 端口名（用于拼装后端标识）
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Llm => "llm",
            Self::Physics => "physics",
            Self::Vector => "vector",
            Self::Graph => "graph",
        }
    }
}

/// 由端口与场景 ID 拼出 mock 后端标识（`mock:<端口>/<场景>`）
pub fn mock_backend_id(port: MockPort, scenario_id: &str) -> String {
    format!("mock:{}/{}", port.as_str(), scenario_id)
}

/// 由场景配置推导它能支撑的端口
///
/// 规则见[模块文档](self)；**空场景**（没有任何预置字段）支撑不了任何端口 ——
/// 它既没有 LLM 的 `mode`，也没有物理/向量/图的预置数据。
pub fn ports_of(config: &ScenarioConfig) -> Vec<MockPort> {
    let mut ports = Vec::new();
    if config.mode.is_some() {
        ports.push(MockPort::Llm);
    }
    if config.preset_penetration.is_some()
        || config.preset_stretching_score.is_some()
        || config.preset_joint_instability_score.is_some()
        || config.preset_overall_pass.is_some()
    {
        ports.push(MockPort::Physics);
    }
    if config.preset_candidates.is_some() {
        ports.push(MockPort::Vector);
    }
    if config.preset_matches.is_some() {
        ports.push(MockPort::Graph);
    }
    ports
}

/// 后端注册表：把后端标识解析成端口实现
///
/// 分端口各持一张表（标识 → 实现）。用 `BTreeMap` 而非 `HashMap`：
/// 遍历顺序必须确定（诊断输出、注册自检都依赖它）。
pub struct BackendRegistry {
    llm: BTreeMap<String, Box<dyn LlmProvider>>,
    physics: BTreeMap<String, Box<dyn PhysicsProvider>>,
    vector: BTreeMap<String, Box<dyn VectorProvider>>,
    graph: BTreeMap<String, Box<dyn GraphProvider>>,
}

impl Default for BackendRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl BackendRegistry {
    /// 空注册表（无任何后端）
    pub fn new() -> Self {
        Self {
            llm: BTreeMap::new(),
            physics: BTreeMap::new(),
            vector: BTreeMap::new(),
            graph: BTreeMap::new(),
        }
    }

    /// 注册 YAML 中的全部 mock 场景
    ///
    /// 每个场景按 [`ports_of`] 的规则，为其支撑的**每个**端口注册一个后端，
    /// 标识形如 `mock:<端口>/<场景>`。
    ///
    /// # Errors
    /// YAML 解析失败（含未知字段）时返回 [`MockConfigError::ConfigParse`]。
    pub fn with_mock_scenarios(yaml: &str) -> Result<Self, MockConfigError> {
        let cfg = MockProviderConfig::from_yaml(yaml)?;
        let mut registry = Self::new();
        for (scenario_id, scenario) in &cfg.scenarios {
            for port in ports_of(scenario) {
                let backend = mock_backend_id(port, scenario_id);
                match port {
                    MockPort::Llm => {
                        registry.llm.insert(
                            backend,
                            Box::new(MockLlmProvider::with_config(scenario_id, scenario.clone())),
                        );
                    }
                    MockPort::Physics => {
                        registry.physics.insert(
                            backend,
                            Box::new(MockPhysicsProvider::with_config(
                                scenario_id,
                                scenario.clone(),
                            )),
                        );
                    }
                    MockPort::Vector => {
                        registry.vector.insert(
                            backend,
                            Box::new(MockVectorStore::with_config(scenario_id, scenario.clone())),
                        );
                    }
                    MockPort::Graph => {
                        registry.graph.insert(
                            backend,
                            Box::new(MockGraphStore::with_config(scenario_id, scenario.clone())),
                        );
                    }
                }
            }
        }
        Ok(registry)
    }

    /// 注册**真实本地参考实现**（`local:vector` / `local:graph`）
    ///
    /// 这两个实现执行**真实计算**（暴力 L2 / petgraph 遍历），
    /// 与 mock 的"预置查表"形成对照 —— 它们是 `UAI-IT-CASE-026`
    /// 「Provider 切换: Mock ↔ Real 集成等价」里 "Real-Local" 那一侧。
    ///
    /// 语料与 mock 场景 `vector` / `graph` 的**引用名对齐**（`ref-a` / `ref-b`），
    /// 使"切换前后返回结构一致"可被断言；但**分数来源不同**
    /// （mock = 预置值，local = 真实计算值）—— 这正是 IT 规格允许的差异。
    ///
    /// **语料维度必须等于 [`EVIDENCE_DIM`]**：`InMemoryVectorProvider::query`
    /// 会过滤掉维度不匹配的条目（`v.len() == vector.len()`），
    /// 维度错了 ⇒ 真实实现返回**空候选** ⇒ 检索链路在阶段 1 就短路，
    /// 集成点根本走不到图端口（那不是"切换失败"，是语料根本没被用上）。
    pub fn register_local_reference_impls(&mut self) -> &mut Self {
        let mut vector = InMemoryVectorProvider::new();
        vector.insert("ref-a", vec![0.25; EVIDENCE_DIM]);
        vector.insert("ref-b", vec![0.75; EVIDENCE_DIM]);
        self.vector
            .insert(BACKEND_LOCAL_VECTOR.to_string(), Box::new(vector));

        let mut graph = PetgraphGraphProvider::new();
        let a = graph.add_node("ref-a");
        let b = graph.add_node("ref-b");
        graph.add_edge(a, b, "connects");
        self.graph
            .insert(BACKEND_LOCAL_GRAPH.to_string(), Box::new(graph));

        self
    }

    /// 手工注册一个 LLM 后端
    pub fn register_llm(
        &mut self,
        backend: impl Into<String>,
        provider: Box<dyn LlmProvider>,
    ) -> &mut Self {
        self.llm.insert(backend.into(), provider);
        self
    }

    /// 手工注册一个物理后端
    pub fn register_physics(
        &mut self,
        backend: impl Into<String>,
        provider: Box<dyn PhysicsProvider>,
    ) -> &mut Self {
        self.physics.insert(backend.into(), provider);
        self
    }

    /// 手工注册一个向量后端
    pub fn register_vector(
        &mut self,
        backend: impl Into<String>,
        provider: Box<dyn VectorProvider>,
    ) -> &mut Self {
        self.vector.insert(backend.into(), provider);
        self
    }

    /// 手工注册一个图后端
    pub fn register_graph(
        &mut self,
        backend: impl Into<String>,
        provider: Box<dyn GraphProvider>,
    ) -> &mut Self {
        self.graph.insert(backend.into(), provider);
        self
    }

    /// 已注册的后端标识（全部端口，按端口顺序 llm → physics → vector → graph）
    ///
    /// 四个端口的元素类型互不相同（各自的 trait object），故**逐端口**收集 ——
    /// 不能把四张表放进同一个数组。
    pub fn registered_backends(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        out.extend(self.llm.keys().cloned());
        out.extend(self.physics.keys().cloned());
        out.extend(self.vector.keys().cloned());
        out.extend(self.graph.keys().cloned());
        out
    }
}

impl std::fmt::Debug for BackendRegistry {
    /// 只打印**已注册的后端标识**，不打印实现内部状态
    ///
    /// 四个端口的元素是 trait object（无 `Debug`），故不能 `#[derive]`；
    /// 而"注册了什么"正是排障时唯一有用的信息。
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BackendRegistry")
            .field("backends", &self.registered_backends())
            .finish()
    }
}

impl ProviderRegistry for BackendRegistry {
    fn llm(&self, backend: &str) -> Result<&dyn LlmProvider, UaiError> {
        self.llm
            .get(backend)
            .map(AsRef::as_ref)
            .ok_or_else(|| UaiError::ProviderNotFound {
                name: backend.to_string(),
            })
    }

    fn physics(&self, backend: &str) -> Result<&dyn PhysicsProvider, UaiError> {
        self.physics
            .get(backend)
            .map(AsRef::as_ref)
            .ok_or_else(|| UaiError::ProviderNotFound {
                name: backend.to_string(),
            })
    }

    fn vector(&self, backend: &str) -> Result<&dyn VectorProvider, UaiError> {
        self.vector
            .get(backend)
            .map(AsRef::as_ref)
            .ok_or_else(|| UaiError::ProviderNotFound {
                name: backend.to_string(),
            })
    }

    fn graph(&self, backend: &str) -> Result<&dyn GraphProvider, UaiError> {
        self.graph
            .get(backend)
            .map(AsRef::as_ref)
            .ok_or_else(|| UaiError::ProviderNotFound {
                name: backend.to_string(),
            })
    }
}
