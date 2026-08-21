//! # 跨 crate 集成测试 (PoC stub)
//!
//! PoC 阶段仅验证 uai-core + uai-mock-providers 的最小协作.
use uai_core::{Mesh, MeshInput};

#[test]
fn test_parse_cube_via_public_api() {
    let input = MeshInput::from_file("../tests/fixtures/cube.obj")
        .expect("cube.obj must be present");
    let mesh = Mesh::parse(&input).expect("cube.obj must parse");
    assert_eq!(mesh.vertex_count(), 8);
    assert_eq!(mesh.triangle_count(), 12);
}
