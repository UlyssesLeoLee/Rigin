//! # Joint 模块 (`PoC` stub)
//!
//! Phase 23: 关节假设生成 + DOF 表达.
//! `PoC` 阶段仅占位, 实际实装见 [`UAI-Logic-Design §4.10-§4.12`].

// 注: `#[allow(dead_code)]` 由 `lib.rs` 在 `pub mod joint;` 处统一施加,
// 此处不再重复内联 `#![allow(dead_code)]` (重复属性会被 clippy 判为冗余)。

#[cfg(test)]
mod tests {
    // ============================================================
    // UAI-UT-001 (UAI-Unit-Test-Design.md v0.1) module_skeleton 占位
    //   CASE 017 落在 joint.rs (MOD-002 Geometry Feature Engine)
    //   业务实装在 V1+ (Phase 23), 此处仅验证 mod 是 pub 路径
    // ============================================================

    /// UAI-UT-CASE-017: 中轴提取对管状结构有效 (`module_skeleton`)
    ///
    /// per UAI-UT-001 §MOD-002 CASE-017
    /// 已知缺口: `MedialStructureExtractor` / `medial_summary` 在 V1+
    /// (UAI-Logic-Design §4.6 + UAI-Logic-Design §4.12 关节假设)
    #[test]
    fn test_case_017_module_skeleton_medial_axis() {}
}
