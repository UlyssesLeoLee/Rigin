//! # 跨 crate 集成测试 (`PoC` stub)
//!
//! `PoC` 阶段仅验证 uai-core + uai-mock-providers 的最小协作.
use std::path::{Path, PathBuf};
use uai_core::{Mesh, MeshInput};

/// 测试资产路径（**不依赖当前工作目录**）
///
/// 夹具集中存放在仓库根的 `tests/fixtures/`；用编译期 `CARGO_MANIFEST_DIR`
/// 锚定，避免相对路径随运行目录漂移。
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn test_parse_cube_via_public_api() {
    let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
    let mesh = Mesh::parse(&input).expect("cube.obj must parse");
    assert_eq!(mesh.vertex_count(), 8);
    assert_eq!(mesh.triangle_count(), 12);
}

// ============================================================
// UAI-UT-001 (UAI-Unit-Test-Design.md v0.1) 跨模块 smoke
//   用 uai-core 公开 API 验证 CASE-001 / CASE-005 端到端路径
// ============================================================

/// UAI-UT-CASE-001 跨模块 smoke: 公开 API 路径解析 OBJ
///
/// per UAI-UT-001 §MOD-001 CASE-001 (happy-path)
/// 跨 crate 等价: `uai_tests` → `uai_core::Mesh::parse`
#[test]
fn test_case_001_cross_crate_obj_parse() {
    let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
    let mesh = Mesh::parse(&input).expect("cube.obj must parse via public API");
    assert_eq!(mesh.vertex_count(), 8);
    assert_eq!(mesh.triangle_count(), 12);
    // 与单元测试 (mesh.rs) 行为一致: 公开 API 无内部字段访问限制
    assert_eq!(mesh.name.as_deref(), Some("cube"));
}

/// `UAI-UT-CASE-005` 跨模块 smoke: `validate()` 返回退化警告
///
/// per UAI-UT-001 §MOD-001 CASE-005 (edge)
/// 跨 crate 等价: 构造含退化 triangle 的 mesh, 通过 `uai_core::Mesh::validate`
/// 验证 `MeshWarning::DegenerateTriangle` 警告可被外部 crate 消费
#[test]
fn test_case_005_cross_crate_degenerate_warning() {
    use uai_core::mesh::{MeshWarning, Triangle, Vec3};
    let v0 = Vec3::new(0.0, 0.0, 0.0);
    let v1 = Vec3::new(1.0, 0.0, 0.0);
    let v2 = Vec3::new(2.0, 0.0, 0.0); // 共线退化
    let v3 = Vec3::new(0.0, 1.0, 0.0);
    let tri_normal = Triangle::new(v0, v1, v3);
    let tri_degenerate = Triangle::new(v0, v1, v2);
    let mesh = Mesh::new(vec![v0, v1, v2, v3], vec![tri_normal, tri_degenerate])
        .expect("Mesh::new accepts non-empty input");
    let warnings = mesh.validate();
    let has_degenerate = warnings
        .iter()
        .any(|w| matches!(w, MeshWarning::DegenerateTriangle { .. }));
    assert!(
        has_degenerate,
        "expected DegenerateTriangle warning, got {warnings:?}"
    );
}
