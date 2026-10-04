//! # Evidence 模块 (`PoC` stub)
//!
//! Phase 19-20: 结构证据生成 + 特征提取.
//! `PoC` 阶段仅占位, 实际实装见 [`UAI-Logic-Design §4.8-§4.9`].

// 注: `#[allow(dead_code)]` 由 `lib.rs` 在 `pub mod evidence;` 处统一施加,
// 此处不再重复内联 `#![allow(dead_code)]` (重复属性会被 clippy 判为冗余)。

#[cfg(test)]
mod tests {
    // ============================================================
    // UAI-UT-001 (UAI-Unit-Test-Design.md v0.1) module_skeleton 占位
    //   CASE 019, 020 落在 evidence.rs (MOD-002 Geometry Feature Engine)
    //   业务实装在 V1+ (Phase 19-20), 此处仅验证 mod 是 pub 路径
    // ============================================================

    /// UAI-UT-CASE-019: 单 region 失败不阻断其他 (`module_skeleton`)
    ///
    /// per UAI-UT-001 §MOD-002 CASE-019
    /// 已知缺口: `GeometryEvidenceAggregator` 的 Partial Result 行为在 V1+
    /// (UAI-DD-SEQ-§5.2 故障隔离)
    #[test]
    fn test_case_019_module_skeleton_partial_result() {}

    /// UAI-UT-CASE-020: `GeometryEvidence` `schema_version` 一致 (`module_skeleton`)
    ///
    /// per UAI-UT-001 §MOD-002 CASE-020 (contract)
    /// 已知缺口: `GeometryEvidence` / `schema_version` 常量在 V1+
    /// (UAI-DD-DATA-§3.2); 当前 evidence mod 为空, 无 `schema_version` 字段
    #[test]
    fn test_case_020_module_skeleton_schema_version() {}
}
