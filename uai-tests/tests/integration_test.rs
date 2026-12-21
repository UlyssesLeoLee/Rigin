//! # 跨 crate 集成测试 (cross-crate contract)
//!
//! 本文件是 `uai-tests` 的**跨 crate 契约层**: 验证 `uai-core` 对**外部 crate**
//! 实际暴露的 API 与错误契约, 而不是复述 `uai-core` 内部的单元测试。
//!
//! ## 夹具路径约定
//!
//! 夹具集中存放在 **workspace 根**的 `tests/fixtures/`; 本包用编译期
//! `CARGO_MANIFEST_DIR` 锚定解析, **不依赖当前工作目录**。
//! 该约定由 `UAI-UT-CASE-203` 显式断言, 而不是靠假设。
//!
//! ## 编号约定
//!
//! `docs/07-ut-test-design` 的设计用例注册表已占用 `UAI-UT-CASE-001..170`。
//! 本文件新增的跨 crate 用例使用 **`UAI-UT-CASE-2xx`** 段, 避免与设计注册表冲突。
//! 文件头部保留的 3 条既有用例 (CASE-001 / CASE-005 / cube 解析) 编号不变。
//!
//! ## 范围限制 (不要在此写 pipeline 的新 API 测试)
//!
//! 流水线级契约 (端到端产物 + D-43 确定性) 属于 `pipeline_integration.rs`
//! —— 与本文件的"网格 / 几何 / 错误码契约"分层。
//!
//! ## 反模式: 不固化当前缺陷
//!
//! 任何"当前会失败"的行为都**不写断言**。例如 `quad_face.obj` (n-gon) 当前
//! 解析失败 (`Mesh::parse_obj` 只接受 3 索引面), 这类限制改用
//! `UAI-UT-CASE-202` 的"文件内容"断言来表达, 而**不是**把"解析失败"钉成契约。
use std::path::{Path, PathBuf};

use uai_core::mesh::{Aabb, CoordSystem, LengthUnit, MeshWarning, Triangle, Vec3};
use uai_core::{ErrorCategory, Mesh, MeshFormat, MeshInput, MeshSource, UaiError};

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

/// 构造一个指向 workspace 根 `tests/fixtures/<name>` 的输入
fn fixture_input(name: &str) -> MeshInput {
    MeshInput::from_file(fixture(name))
        .unwrap_or_else(|e| panic!("fixture {name} must be constructible: {e}"))
}

/// 浮点近似断言 (避开 `clippy::float_cmp`)
fn assert_close(actual: f32, expected: f32, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{what}: expected {expected}, got {actual}"
    );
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

// ============================================================
// 以下为 l4 新增: 夹具契约 / validate 契约 / 几何 / 错误契约
// ============================================================

/// UAI-UT-CASE-201: 全部可解析夹具的顶点数/三角形数契约 (表驱动)
///
/// `quad_face.obj` 被**故意排除** —— 它是 n-gon, 当前解析器只接受三角面,
/// 见 CASE-202。
#[rstest::rstest]
#[case("cube.obj", 8usize, 12usize)]
#[case("tetrahedron.obj", 4usize, 4usize)]
#[case("two_boxes.obj", 16usize, 24usize)]
#[case("degenerate.obj", 9usize, 3usize)]
fn case_201_fixture_parse_counts(
    #[case] name: &str,
    #[case] expected_vertices: usize,
    #[case] expected_triangles: usize,
) {
    let input = fixture_input(name);
    let mesh = Mesh::parse(&input).unwrap_or_else(|e| panic!("{name} must parse: {e}"));
    assert_eq!(
        mesh.vertex_count(),
        expected_vertices,
        "{name}: vertex count changed without updating the fixture header"
    );
    assert_eq!(
        mesh.triangle_count(),
        expected_triangles,
        "{name}: triangle count changed without updating the fixture header"
    );
    // 夹具名必须成为 mesh.name (仅文件来源, 字节来源为 None)
    assert_eq!(
        mesh.name.as_deref(),
        Some(name.trim_end_matches(".obj")),
        "{name}: Mesh::parse must derive name from the file stem"
    );
}

/// UAI-UT-CASE-202: n-gon 夹具以"文件内容"被断言
///
/// **刻意不写** "`quad_face.obj` 解析失败 / 解析成功" 的断言: main 的
/// `Mesh::parse_obj` 对 `indices.len() != 3` 直接返回 `FileReadError`, 而
/// n-gon 三角化尚未实装 —— 把当前行为钉成断言会让一条**临时限制**变成契约。
/// 这里只锁定"夹具确实含 4 索引面"这一事实, 使限制在 CI 上可见。
#[test]
fn case_202_quad_face_fixture_documents_ngon_limitation() {
    let raw = std::fs::read_to_string(fixture("quad_face.obj"))
        .expect("quad_face.obj must be present and valid UTF-8");
    let quad_lines: Vec<&str> = raw
        .lines()
        .filter(|l| {
            let t = l.trim();
            t.starts_with("f ") && t.split_whitespace().count() == 5 // "f" + 4 indices
        })
        .collect();
    assert_eq!(
        quad_lines.len(),
        1,
        "quad_face.obj must contain exactly one 4-index face line, found {quad_lines:?}"
    );
    assert_eq!(
        quad_lines[0].trim(),
        "f 4 8 7 3",
        "quad_face.obj must keep its 4-index face line stable"
    );
}

/// UAI-UT-CASE-203: 夹具路径约定确实可解析
///
/// 把"夹具放在 workspace 根的 `tests/fixtures/`、由包根目录
/// `CARGO_MANIFEST_DIR` 锚定解析"这一**约定**变成显式断言, 而不是靠假设。
///
/// 同时钉住 "cargo test 把测试进程的 CWD 设为包根目录" 这一**事实** ——
/// 相对写法 `../tests/fixtures/` 只有在该前提下才可解析。
#[test]
fn case_203_fixture_path_convention_resolves() {
    let anchored = fixture("cube.obj");
    assert!(
        anchored.is_file(),
        "CARGO_MANIFEST_DIR-anchored fixture path must resolve: {anchored:?}"
    );
    // 同一个夹具: `CARGO_MANIFEST_DIR` 锚定路径 与 包根相对路径 必须指向同一文件
    let relative = Path::new("../tests/fixtures/cube.obj");
    assert!(
        relative.is_file(),
        "cargo test CWD must be the package root so `../tests/fixtures/` resolves"
    );
    assert_eq!(
        std::fs::read(&anchored).expect("anchored read"),
        std::fs::read(relative).expect("relative read"),
        "both path conventions must resolve to the same fixture file"
    );
}

/// UAI-UT-CASE-204: `Mesh::validate()` 的退化面 / 重复顶点契约
///
/// 外部 crate 必须能**匹配**这两种 `MeshWarning` 变体 —— 它们是 `pub` 的,
/// 这正是本条要钉的跨 crate 契约。
#[test]
fn case_204_validate_reports_degenerate_and_duplicate_vertices() {
    let mesh = Mesh::parse(&fixture_input("degenerate.obj")).expect("degenerate.obj must parse");
    let warnings = mesh.validate();

    let degenerate: Vec<(usize, f32)> = warnings
        .iter()
        .filter_map(|w| match w {
            MeshWarning::DegenerateTriangle { index, area } => Some((*index, *area)),
            _ => None,
        })
        .collect();
    assert_eq!(
        degenerate.len(),
        1,
        "exactly one face is collinear in degenerate.obj, got {degenerate:?}"
    );
    assert_eq!(degenerate[0].0, 0, "degenerate face is `f 1 2 3`, index 0");
    assert_close(degenerate[0].1, 0.0, "degenerate triangle area");

    let duplicates: Vec<(f32, f32, f32, u32)> = warnings
        .iter()
        .filter_map(|w| match w {
            MeshWarning::DuplicateVertex { position, count } => {
                Some((position.x, position.y, position.z, *count))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        duplicates.len(),
        2,
        "verts 1/8/9 coincide: expect one count=3 group and one count=2 group, got {duplicates:?}"
    );
    for (x, y, z, _) in &duplicates {
        assert_close(*x, 0.0, "duplicate position x");
        assert_close(*y, 0.0, "duplicate position y");
        assert_close(*z, 0.0, "duplicate position z");
    }
    let mut counts: Vec<u32> = duplicates.iter().map(|(_, _, _, c)| *c).collect();
    counts.sort_unstable();
    assert_eq!(
        counts,
        vec![2, 3],
        "count must be `matches + 1`: vert1 finds 2 later matches -> 3, vert8 finds 1 -> 2"
    );
}

/// UAI-UT-CASE-205: `Mesh::filter_degenerate` 移除退化面并产出更小的 mesh
#[test]
fn case_205_filter_degenerate_shrinks_mesh() {
    let mesh = Mesh::parse(&fixture_input("degenerate.obj")).expect("degenerate.obj must parse");
    let before_v = mesh.vertex_count();
    let before_t = mesh.triangle_count();

    let filtered = mesh
        .filter_degenerate(1e-12)
        .expect("degenerate.obj keeps 2 well-formed faces, so filtering must succeed");

    assert!(
        filtered.triangle_count() < before_t,
        "filter must drop at least the collinear face ({before_t} -> {})",
        filtered.triangle_count()
    );
    assert_eq!(
        filtered.triangle_count(),
        before_t - 1,
        "exactly one face is degenerate"
    );
    assert_eq!(
        filtered.vertex_count(),
        before_v,
        "filter_degenerate must not remove vertices"
    );
    // 过滤后不应再有退化面警告 (重复顶点警告与本用例无关, 仍然存在)
    let still_degenerate = filtered
        .validate()
        .iter()
        .any(|w| matches!(w, MeshWarning::DegenerateTriangle { .. }));
    assert!(
        !still_degenerate,
        "filtered mesh must not report DegenerateTriangle anymore"
    );
    // 被保留的面必须仍是有效的非退化面
    for (i, t) in filtered.triangles.iter().enumerate() {
        assert!(
            !t.is_degenerate(1e-12),
            "surviving triangle {i} must be non-degenerate"
        );
    }
}

/// UAI-UT-CASE-206: `Aabb` 几何正确性 (已知立方体)
#[test]
fn case_206_aabb_geometry_on_unit_cube() {
    let mut mesh = Mesh::parse(&fixture_input("cube.obj")).expect("cube.obj must parse");
    let aabb: Aabb = mesh.aabb();

    assert_close(aabb.min.x, -0.5, "cube min.x");
    assert_close(aabb.min.y, -0.5, "cube min.y");
    assert_close(aabb.min.z, -0.5, "cube min.z");
    assert_close(aabb.max.x, 0.5, "cube max.x");
    assert_close(aabb.max.y, 0.5, "cube max.y");
    assert_close(aabb.max.z, 0.5, "cube max.z");

    let center = aabb.center();
    assert_close(center.x, 0.0, "cube center.x");
    assert_close(center.y, 0.0, "cube center.y");
    assert_close(center.z, 0.0, "cube center.z");

    let half = aabb.half_extents();
    assert_close(half.x, 0.5, "cube half.x");
    assert_close(half.y, 0.5, "cube half.y");
    assert_close(half.z, 0.5, "cube half.z");

    // 边长 1.0 的立方体 => 体积 1.0
    assert_close(aabb.volume(), 1.0, "unit cube volume");

    assert!(aabb.contains(center), "center must be contained");
    assert!(
        aabb.contains(Vec3::new(0.5, -0.5, 0.5)),
        "corners are inclusive bounds and must be contained"
    );
    assert!(
        !aabb.contains(Vec3::new(0.51, 0.0, 0.0)),
        "point outside the box must not be contained"
    );
}

/// UAI-UT-CASE-207: `Aabb` 覆盖多区域输入 (`two_boxes.obj`)
///
/// 包围盒必须覆盖**两个**不相连立方体, 证明其不是只算第一个连通分量。
#[test]
fn case_207_aabb_spans_both_components() {
    let mut mesh = Mesh::parse(&fixture_input("two_boxes.obj")).expect("two_boxes.obj must parse");
    let aabb = mesh.aabb();

    assert_close(aabb.min.x, -0.5, "two_boxes min.x (cube A)");
    assert_close(aabb.max.x, 3.5, "two_boxes max.x (cube B)");
    let center = aabb.center();
    assert_close(center.x, 1.5, "two_boxes center.x");
    // 4.0 x 1.0 x 1.0
    assert_close(aabb.volume(), 4.0, "two_boxes volume");
    assert!(
        aabb.contains(Vec3::new(0.0, 0.0, 0.0)),
        "cube A center must be contained"
    );
    assert!(
        aabb.contains(Vec3::new(3.0, 0.0, 0.0)),
        "cube B center must be contained"
    );
}

// ============================================================
// 错误契约: 精确断言 code() 与 category()
// ============================================================

/// UAI-UT-CASE-208: 文件不存在 ⇒ `UAI-E-4001` / `Io`
#[test]
fn case_208_missing_file_error_contract() {
    // from_file 只检查扩展名, 不检查存在性 —— 因此错误在 parse 阶段才产生
    let input = MeshInput::from_file(fixture("__no_such_fixture__.obj"))
        .expect("from_file only validates the extension");
    let err = Mesh::parse(&input).expect_err("parsing a missing file must fail");
    assert_eq!(err.code(), "UAI-E-4001", "missing file error code");
    assert_eq!(err.category(), ErrorCategory::Io, "missing file category");
    assert!(
        matches!(err, UaiError::FileNotFound { .. }),
        "must be the FileNotFound variant, got {err:?}"
    );
}

/// UAI-UT-CASE-209: 不支持的扩展名 ⇒ `UAI-E-1001` / `Parse`
#[test]
fn case_209_unsupported_extension_error_contract() {
    let err = MeshInput::from_file(fixture("cube.txt"))
        .expect_err("unsupported extension must be rejected");
    assert_eq!(err.code(), "UAI-E-1001", "unsupported extension error code");
    assert_eq!(
        err.category(),
        ErrorCategory::Parse,
        "unsupported extension category"
    );
    assert!(
        matches!(err, UaiError::InvalidMeshFormat { .. }),
        "must be the InvalidMeshFormat variant, got {err:?}"
    );
}

/// UAI-UT-CASE-210: 空 OBJ 字节 ⇒ `UAI-E-1002` / `Parse`
///
/// 空输入解析出 0 顶点, 由 `Mesh::new` 拒绝。
#[test]
fn case_210_empty_obj_bytes_error_contract() {
    let input = MeshInput {
        source: MeshSource::Bytes(Vec::new()),
        format: MeshFormat::OBJ,
        coord_system: CoordSystem::YUpZForwardRH,
        length_unit: LengthUnit::Meter,
    };
    let err = Mesh::parse(&input).expect_err("empty OBJ bytes must fail");
    assert_eq!(err.code(), "UAI-E-1002", "empty mesh error code");
    assert_eq!(err.category(), ErrorCategory::Parse, "empty mesh category");
    assert!(
        matches!(err, UaiError::EmptyMesh { .. }),
        "must be the EmptyMesh variant, got {err:?}"
    );
}

/// UAI-UT-CASE-211: 非 UTF-8 字节 ⇒ `UAI-E-4003` / `Io` (**非** 1002)
///
/// 记录一条与直觉相反的事实: 无效 UTF-8 在 `from_utf8` 阶段就失败, 走的是
/// `FileReadError` (4003 / Io), **不会**走到 `EmptyMesh` (1002 / Parse)。
/// 只有"合法但没有几何"的字节才是 1002。
#[test]
fn case_211_non_utf8_bytes_error_contract() {
    let input = MeshInput {
        source: MeshSource::Bytes(vec![0xff, 0xfe, 0x00]),
        format: MeshFormat::OBJ,
        coord_system: CoordSystem::YUpZForwardRH,
        length_unit: LengthUnit::Meter,
    };
    let err = Mesh::parse(&input).expect_err("non-UTF-8 bytes must fail");
    assert_eq!(err.code(), "UAI-E-4003", "non-UTF-8 error code");
    assert_eq!(err.category(), ErrorCategory::Io, "non-UTF-8 category");
}

/// UAI-UT-CASE-212: `MeshInput` JSON serde 往返
///
/// 跨 crate 序列化契约: 外部 crate 能否用 serde 重建完全等价的输入。
#[test]
fn case_212_mesh_input_json_round_trip() {
    let input = fixture_input("cube.obj");
    let json = serde_json::to_string(&input).expect("MeshInput must be serializable");
    let back: MeshInput = serde_json::from_str(&json).expect("MeshInput must be deserializable");

    assert_eq!(
        back, input,
        "JSON round-trip must preserve MeshInput exactly"
    );
    assert_eq!(
        back.format,
        MeshFormat::OBJ,
        "format must survive the round-trip"
    );
    assert_eq!(
        back.coord_system,
        CoordSystem::YUpZForwardRH,
        "coord_system must survive the round-trip"
    );
    assert_eq!(
        back.length_unit,
        LengthUnit::Meter,
        "length_unit must survive the round-trip"
    );
    // 字节来源同样可往返
    let bytes_input = MeshInput {
        source: MeshSource::Bytes(b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n".to_vec()),
        format: MeshFormat::OBJ,
        coord_system: CoordSystem::YUpZForwardRH,
        length_unit: LengthUnit::Meter,
    };
    let json2 = serde_json::to_string(&bytes_input).expect("Bytes source must serialize");
    let back2: MeshInput = serde_json::from_str(&json2).expect("Bytes source must deserialize");
    assert_eq!(
        back2, bytes_input,
        "Bytes-source round-trip must be lossless"
    );
}

/// UAI-UT-CASE-213: `MeshFormat::from_extension` 大小写不敏感 + 未知扩展名
#[rstest::rstest]
#[case("obj", Some(MeshFormat::OBJ))]
#[case("OBJ", Some(MeshFormat::OBJ))]
#[case("Obj", Some(MeshFormat::OBJ))]
#[case("oBj", Some(MeshFormat::OBJ))]
#[case("gltf", Some(MeshFormat::GLTF))]
#[case("GLTF", Some(MeshFormat::GLTF))]
#[case("glb", Some(MeshFormat::GLTF))]
#[case("fbx", Some(MeshFormat::FBX))]
#[case("FBX", Some(MeshFormat::FBX))]
#[case("txt", None)]
#[case("", None)]
fn case_213_from_extension_case_insensitive(
    #[case] ext: &str,
    #[case] expected: Option<MeshFormat>,
) {
    assert_eq!(
        MeshFormat::from_extension(ext),
        expected,
        "from_extension must be case-insensitive and reject unknown extensions"
    );
}
