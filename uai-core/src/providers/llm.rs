//! # LLM Provider 端口
//!
//! trait 层次依据 [`UAI-Class-Hierarchy-Design` §5.1]，
//! 方法签名依据 [`UAI-MOCK-001` §C.1]。
//!
//! [`UAI-Class-Hierarchy-Design` §5.1]: ../../docs/03-detailed-design/UAI-Class-Hierarchy-Design.md
//! [`UAI-MOCK-001` §C.1]: ../../docs/06-mock-testing/UAI-Mock-Test-Project-Design.md

use serde::{Deserialize, Serialize};

/// DSL 候選（LLM 输出的结构假设）
///
/// 对应 `UAI-MOCK-001` §C.1 的 `preset_hypotheses` 元素。
/// `is_primary` 落实 `UAI-FR-AI-003`（主假设与备选假设）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DslCandidate {
    /// 候選 ID（稳定，便于断言与追踪）
    pub id: String,
    /// DSL 文本
    pub dsl: String,
    /// LLM 自报置信度
    pub self_confidence: f32,
    /// 是否为主假设
    pub is_primary: bool,
}

/// LLM 调用失败
///
/// 错误码语义对应 `UAI-ERR-001` 的 3xxx 段：
/// `UAI-E-3010` 超时 / `UAI-E-3011` 速率限制 / `UAI-E-3012` 响应非法。
/// 可经 `From` 汇入 `UaiError`（`ErrorCategory::Provider`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LlmError {
    /// [UAI-E-3010] 推理超时
    Timeout {
        /// 超时的毫秒数
        ms: u64,
    },
    /// [UAI-E-3011] 速率限制
    RateLimited {
        /// 建议重试等待毫秒数
        retry_after_ms: u64,
    },
    /// [UAI-E-3012] 响应格式错误
    InvalidResponse {
        /// 附加上下文
        reason: String,
    },
}

impl LlmError {
    /// 错误码字符串（与 `UaiError::code()` 同形，便于日志聚合与断言）
    pub fn code(&self) -> &'static str {
        match self {
            Self::Timeout { .. } => "UAI-E-3010",
            Self::RateLimited { .. } => "UAI-E-3011",
            Self::InvalidResponse { .. } => "UAI-E-3012",
        }
    }
}

impl std::fmt::Display for LlmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Timeout { ms } => write!(f, "[UAI-E-3010] LLM timeout after {ms}ms"),
            Self::RateLimited { retry_after_ms } => {
                write!(
                    f,
                    "[UAI-E-3011] LLM rate limited, retry after {retry_after_ms}ms"
                )
            }
            Self::InvalidResponse { reason } => {
                write!(f, "[UAI-E-3012] Invalid LLM response: {reason}")
            }
        }
    }
}

impl std::error::Error for LlmError {}

/// LLM 推理端口
///
/// 处理契约（`UAI-MOCK-001` §C.1）：
/// ```text
/// invoke(evidence_summary, timeout_ms) -> Result<List<DslCandidate>, LlmError>
/// ```
///
/// `Send + Sync` 依据 `UAI-Class-Hierarchy-Design` §5.1 / §5.4：
/// 使 `Arc<dyn LlmProvider>` 的多线程持有方式成立。
pub trait LlmProvider: Send + Sync {
    /// 执行一次推理
    ///
    /// # Errors
    /// 超时 / 速率限制 / 响应非法时返回对应的 [`LlmError`]。
    fn invoke(
        &self,
        evidence_summary: &str,
        timeout_ms: u64,
    ) -> Result<Vec<DslCandidate>, LlmError>;

    /// Provider 名称（用于日志与注册表）
    fn name(&self) -> &'static str;
}
