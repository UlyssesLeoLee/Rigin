//! # 向量检索 Provider 端口
//!
//! trait 层次依据 [`UAI-Class-Hierarchy-Design` §5.1]，
//! 方法签名依据 [`UAI-MOCK-001` §C.3]。
//!
//! [`UAI-Class-Hierarchy-Design` §5.1]: ../../docs/03-detailed-design/UAI-Class-Hierarchy-Design.md
//! [`UAI-MOCK-001` §C.3]: ../../docs/06-mock-testing/UAI-Mock-Test-Project-Design.md

use serde::{Deserialize, Serialize};

/// 带分数的候选引用
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoredRef {
    /// 引用标识（fixture / 假设 / 子图 ID）
    pub reference: String,
    /// 匹配分数
    pub score: f32,
}

/// 向量检索端口
///
/// 处理契约（`UAI-MOCK-001` §C.3）：
/// ```text
/// query(vector, top_k) -> List<{ref, score}>
/// ```
///
/// 返回长度**可以小于** `top_k`（用于验证候选不足时的下游处理）。
///
/// **已登记的偏离**：`UAI-Class-Hierarchy-Design` §5.1 另有可写方法
/// `index(&mut self, id: EvidenceId, vector: &Vector)`，其入参依赖 V1+ 的
/// `EvidenceId` / `Vector` 域类型，现阶段不存在，故当前端口为**只读**。
pub trait VectorProvider: Send + Sync {
    /// 返回按分数排序的候选
    fn query(&self, vector: &[f32], top_k: usize) -> Vec<ScoredRef>;

    /// Provider 名称（用于日志与注册表）
    fn name(&self) -> &'static str;
}
