//! # Provider 端口 (Provider Ports)
//!
//! 4 类外部 Provider 的**域层端口**。设计依据：
//! - trait 层次与命名：[`UAI-Class-Hierarchy-Design` §5.1 / §5.3]
//! - mock 侧处理契约：[`UAI-MOCK-001` §C.1-§C.3]
//!
//! ## 分层约定 (依赖性逆転)
//!
//! 本模块是**域层 (uai-core) 的端口 (port)**，实现在**基础设施层**
//! (`uai-mock-providers`)。依赖方向为 **外层 → 内层**。
//!
//! ## 装配路径（`UAI-POC-EXIT-008`）
//!
//! 除 4 个端口 trait 外，本模块另含**装配契约**：
//! [`profile::ProviderProfile`]（配置：哪个端口绑定哪个后端标识）＋
//! [`registry::ProviderRegistry`]（按标识取出端口实现）。
//! 二者共同保证"替换 Provider **只改配置**、核心模块代码不动"。
//!
//! ## 与两份设计文档的关系（重要）
//!
//! 两份设计文档的抽象层次不同，**并非彼此矛盾**，本实现按层次各取其所长：
//!
//! | 维度 | 采用来源 | 说明 |
//! |---|---|---|
//! | trait 名 (`VectorProvider` / `GraphProvider`) | §5.1 | §5 是 trait 层的规范名 |
//! | `Send + Sync` supertrait | §5.1 / §5.4 | 使 `Arc<dyn LlmProvider>` 用法成立 |
//! | `name()` | §5.1 | 4 个 trait 均需 |
//! | 方法签名与返回类型 | §C.1-§C.3 | §C 是 mock 层的处理契约 |
//! | 错误类型 (`LlmError` / `PhysicsError`) | §C.1-§C.2 | 可经 `From` 汇入 `UaiError`（§6 / Coding-Standards §5.4） |
//!
//! ### 已登记的偏离
//!
//! §5.1 的可写方法 `VectorProvider::index` / `GraphProvider::upsert` **未实现**：
//! 二者的入参依赖 `EvidenceId` / `Vector` / `TopologyGraph` 等 V1+ 域类型，
//! 现阶段尚不存在。当前端口为**只读**，写侧待 V1+ 随域类型一并落地。
//! 追踪矩阵 `17-traceability-matrix.md` §17.1 与 `BACKLOG.md` 已登记该偏离。
//!
//! [`UAI-Class-Hierarchy-Design` §5.1 / §5.3]: ../../docs/03-detailed-design/UAI-Class-Hierarchy-Design.md
//! [`UAI-MOCK-001` §C.1-§C.3]: ../../docs/06-mock-testing/UAI-Mock-Test-Project-Design.md

pub mod graph;
pub mod llm;
pub mod physics;
pub mod profile;
pub mod registry;
pub mod vector;

pub use graph::{GraphProvider, SubgraphQuery};
pub use llm::{DslCandidate, LlmError, LlmProvider};
pub use physics::{MotionProbe, PhysicsError, PhysicsProvider, RigHypothesis, ValidationMetrics};
pub use profile::{BackendId, ProviderProfile};
pub use registry::ProviderRegistry;
pub use vector::{ScoredRef, VectorProvider};
