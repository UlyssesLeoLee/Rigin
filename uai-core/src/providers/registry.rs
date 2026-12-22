//! # Provider 注册表端口（按标识装配端口实现）
//!
//! `UAI-POC-EXIT-008` 的**装配契约**：「替换为真实 Provider 时核心模块代码不需要修改
//! （仅配置切换）」。要做到这一点，必须有一条**唯一的**装配路径：
//! 调用方给出**配置**（[`crate::providers::profile::ProviderProfile`]），
//! 由**注册表**把标识解析成端口实现，调用方**不接触任何具体类型**。
//!
//! ## 端口方向
//!
//! 本 trait 定义在**域层**（`uai-core`），实现在**基础设施层**（`uai-mock-providers`）。
//! 依赖方向 **外层 → 内层**：域层定义"如何装配"，基础设施层注册"有哪些实现"。
//!
//! ## 错误语义
//!
//! 标识未注册 ⇒ [`UaiError::ProviderNotFound`]（`UAI-E-3001`，`ErrorCategory::Provider`）。
//! **不得**静默回退到"该端口未配置"——那会让"配置切换失败"被读成"降级路径"，
//! 后者有明确的降级标记，前者没有。

use crate::error::UaiError;
use crate::providers::graph::GraphProvider;
use crate::providers::llm::LlmProvider;
use crate::providers::physics::PhysicsProvider;
use crate::providers::vector::VectorProvider;

/// Provider 注册表：按后端标识取出端口实现
///
/// **每个端口一个查询方法**（而不是一个返回所有端口的枚举）：
/// 端口类型互不相同，无法用同一返回类型表达；而分端口查询让
/// "标识注册在错误的端口下"成为**可检出的错误**（查不到 ⇒ `ProviderNotFound`），
/// 而不是"悄悄生效"。
pub trait ProviderRegistry {
    /// 取 LLM 端口实现
    ///
    /// # Errors
    /// 标识未注册时返回 [`UaiError::ProviderNotFound`]。
    fn llm(&self, backend: &str) -> Result<&dyn LlmProvider, UaiError>;

    /// 取物理验证端口实现
    ///
    /// # Errors
    /// 标识未注册时返回 [`UaiError::ProviderNotFound`]。
    fn physics(&self, backend: &str) -> Result<&dyn PhysicsProvider, UaiError>;

    /// 取向量检索端口实现
    ///
    /// # Errors
    /// 标识未注册时返回 [`UaiError::ProviderNotFound`]。
    fn vector(&self, backend: &str) -> Result<&dyn VectorProvider, UaiError>;

    /// 取图匹配端口实现
    ///
    /// # Errors
    /// 标识未注册时返回 [`UaiError::ProviderNotFound`]。
    fn graph(&self, backend: &str) -> Result<&dyn GraphProvider, UaiError>;
}
