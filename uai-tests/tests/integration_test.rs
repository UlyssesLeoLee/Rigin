//! # 跨 crate 集成测试 (cross-crate contract)
//!
//! 本文件是 `uai-tests` 的**跨 crate 契约层**: 验证 `uai-core` 对**外部 crate**
//! 实际暴露的 API 与错误契约, 而不是复述 `uai-core` 内部的单元测试。
//!
//! ## 夹具路径约定
//!
//! `cargo test` 把测试进程的 CWD 设为**包根目录** (`uai-tests/`), 而夹具放在
//! **workspace 根**的 `tests/fixtures/`。因此 `../tests/fixtures/<name>` 可以解析。
//! 该约定由 `UAI-UT-CASE-203` 显式断言, 而不是靠假设。
//!
//! ## 编号约定
//!
//! `docs/07-ut-test-design` 的设计用例注册表已占用 `UAI-UT-CASE-001..170`。
//! 本文件新增的跨 crate 用例使用 **`UAI-UT-CASE-2xx`** 段, 避免与设计注册表冲突。
//! 文件头部保留的 3 条既有用例 (CASE-001 / CASE-005 / cube 解析) 编号不变。
//!
//! ## 范围
//!
//! 本文件验证 `uai-core` 对**外部 crate** 实际暴露的 API 与错误契约。原先此处
//! 写着"只针对 `d31549e` 已存在的公开 API, lane 2/3 的新 API 测试属合入后下一轮"
//! —— **该限制已失效**: lane 2 (`providers`) 与 lane 3 (pipeline / topology /
//! evidence / joint / skeleton) 的 API 已合入 dev, 因此 `CASE-215..218` 现在
//! 直接对 `ProviderBundle` 接线与 `uai-mock-providers` 的真实 mock 写契约。
//! 保留本段是为了让后来者知道这个范围曾经是临时的。
//!
//! ## 反模式: 不固化当前缺陷
//!
//! 任何"当前会失败"的行为都**不写断言**。例如 `quad_face.obj` (n-gon) 当前
//! 解析失败, 但 lane 3 一旦加入 n-gon 三角化该断言即失效 —— 这类限制改用
//! `UAI-UT-CASE-202` 的"文件内容"断言 + `docs/00-project-mgmt/UAI-Implementation-Status.md`
//! 的文字记录来表达。
use uai_core::{
    evidence::GEOMETRY_EVIDENCE_SCHEMA_VERSION,
    mesh::{Aabb, CoordSystem, LengthUnit, MeshWarning, Vec3},
    run_pipeline, ErrorCategory, Mesh, MeshFormat, MeshInput, MeshSource, PipelineConfig, UaiError,
};

/// 浮点近似断言 (避开 `clippy::float_cmp`, 且不依赖 `Vec3` 的 `PartialEq`)
fn assert_close(actual: f32, expected: f32, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{what}: expected {expected}, got {actual}"
    );
}

/// 构造一个指向 workspace 根 `tests/fixtures/<name>` 的输入
fn fixture_input(name: &str) -> MeshInput {
    MeshInput::from_file(format!("../tests/fixtures/{name}"))
        .unwrap_or_else(|e| panic!("fixture {name} must be constructible: {e}"))
}

#[test]
fn test_parse_cube_via_public_api() {
    let input =
        MeshInput::from_file("../tests/fixtures/cube.obj").expect("cube.obj must be present");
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
    let input =
        MeshInput::from_file("../tests/fixtures/cube.obj").expect("cube.obj must be present");
    let mesh = Mesh::parse(&input).expect("cube.obj must parse via public API");
    assert_eq!(mesh.vertex_count(), 8);
    assert_eq!(mesh.triangle_count(), 12);
    // 与单元测试 (mesh.rs) 行为一致: 公开 API 无内部字段访问限制
    assert_eq!(mesh.name.as_deref(), Some("cube"));
}

/// UAI-UT-CASE-005 跨模块 smoke: `validate()` 返回退化警告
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

// ============================================================
// 以下为 l4 新增: 夹具契约 / validate 契约 / 几何 / 错误契约
// ============================================================

/// UAI-UT-CASE-201: 全部可解析夹具的顶点数/三角形数契约 (表驱动)
///
/// `quad_face.obj` 被**故意排除** —— 它是 n-gon, 当前解析器只接受三角面,
/// 见 CASE-202 与 `UAI-Implementation-Status.md`。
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
/// 本条曾**刻意不写**解析相关断言, 理由是"n-gon 三角化在途, 固化失败会造成
/// 假失败"。**该理由现已失效** —— `Mesh::parse_obj` 早已用扇形三角化处理
/// `n >= 3` 的 `f` 行, 但当时没有任何测试覆盖它, 于是"能解析"这件事随时可能
/// 静默回退且无人察觉。`CASE-219` / `CASE-220` 已补上该覆盖, 本条则退回到
/// 它原本的作用: 锁定"夹具确实含 4 索引面"这一事实。
#[test]
fn case_202_quad_face_fixture_documents_ngon_limitation() {
    let raw = std::fs::read_to_string("../tests/fixtures/quad_face.obj")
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

/// UAI-UT-CASE-219: n-gon 面**能解析** —— 闭合 `RGS-SPEC-P0P1-FIX.md` G-11
///
/// 本条补的是一个**有功能无测试**的缺口: `Mesh::parse_obj` 用扇形三角化处理
/// `n >= 3` 的 `f` 行（`mesh.rs` 的 `indices[1..].windows(2)`），但夹具注释、
/// `RGS-SPEC-P0P1-FIX.md` G-11 与 `UAI-Implementation-Status.md` §5.5 三处都还
/// 写着"今天解析不了"，而 `CASE-202` 只断言文件**内容**稳定、不断言能解析。
/// 一个没有任何测试覆盖的三角化随时可能静默回退。
///
/// **期望值 7 不是 12**: `quad_face.obj` 的 6 个 `f` 行里, 5 个是三角面、只有
/// 1 个 (`f 4 8 7 3`) 是四边形, 故 5×1 + 1×2 = 7。夹具头注释原先写
/// "5 quad faces x 2 + 1 bottom quad x 2 = 12", 把那 5 个三角面也当成了四边形。
/// **不要**拿 `cube.obj` 的 12 来比 —— 见下面关于本夹具非闭合的说明。
#[test]
fn case_219_quad_face_fixture_parses_via_fan_triangulation() {
    let mesh = Mesh::parse(&fixture_input("quad_face.obj"))
        .expect("quad_face.obj must parse: the parser accepts n >= 3 face lines");

    assert_eq!(
        mesh.vertex_count(),
        8,
        "cube corners; triangulation copies vertex coords and never adds vertices"
    );
    assert_eq!(
        mesh.triangle_count(),
        7,
        "5 three-index faces x 1 + the one 4-index face x 2 = 7"
    );

    // 本夹具**不是闭合立方体**: 5 个三角面各自只覆盖对应立方体面的一半
    // (例如 back 的 `f 1 4 3` 缺 v2), 只有顶面是完整四边形。因此不能拿
    // `cube.obj` 的 12 个三角面来对账 —— 那会把"open mesh"误判成回归。
    // 这一点固化为显式注释, 免得后人"顺手修正"这个数字。
    let cube = Mesh::parse(&fixture_input("cube.obj")).expect("cube.obj must parse");
    assert_eq!(cube.triangle_count(), 12);
    assert_ne!(
        mesh.triangle_count(),
        cube.triangle_count(),
        "quad_face.obj is an OPEN mesh (5 half-faces), not a closed cube -- this \
         inequality is expected, do not 'fix' it"
    );
}

/// UAI-UT-CASE-220: 扇形三角化的**真实**局限 —— 扇心看不见整个多边形时算错
///
/// `mesh.rs` 的模块注释自承 "凹面可能产生劣质三角形"。本条把这句话变成可执行的
/// 契约, 但**结论与我最初的假设相反**, 因此分两段记录:
///
/// **(a) 凹 ≠ 一定算错。** L 形 (顶点 0 = (0,0)) 对扇心是 star-shaped 的, 扇形
/// 三角化给出的面积就是真值 3.0。单看"凹"就断言错误, 是错的推断。
///
/// **(b) 真正的失败条件是"扇心不可见"。** U 形 (外框 4x4, 中间挖去 x∈[1,3] /
/// y∈[1,4] 的凹口) 的扇心 (0,0) 看不到凹口底部, 扇形会横跨缺口, 面积被严重
/// 高估。真值 10.0, 扇形结果 19.0。
///
/// 期望值 19.0 是**当前实现的真实契约**, 不是"正确答案"。若将来换成耳切法
/// (ear clipping), 本条会红 —— 那属于算法改进, 届时把期望值改成 10.0 并删除
/// 本条的范围声明, **不是回归**。
#[test]
fn case_220_fan_triangulation_is_exact_only_when_the_fan_vertex_sees_everything() {
    // (a) L 形: 凹, 但对顶点 0 是 star-shaped ⇒ 扇形法给出真值
    let l_shape = "# concave L-shape, star-shaped w.r.t. vertex 0\n\
                   v 0.0 0.0 0.0\n\
                   v 2.0 0.0 0.0\n\
                   v 2.0 1.0 0.0\n\
                   v 1.0 1.0 0.0\n\
                   v 1.0 2.0 0.0\n\
                   v 0.0 2.0 0.0\n\
                   f 1 2 3 4 5 6\n";
    let l_mesh = parse_inline_obj(l_shape);
    assert_eq!(l_mesh.vertex_count(), 6);
    assert_eq!(
        l_mesh.triangle_count(),
        4,
        "fan from vertex 0 over 5 remaining vertices yields 5-1 = 4 triangles"
    );
    // 真值 = 2x1 + 1x1 = 3.0, 扇形法命中
    assert_close(
        total_area(&l_mesh),
        3.0,
        "L-shape: star-shaped w.r.t. vertex 0, so the fan is exact",
    );

    // (b) U 形: 扇心看不见凹口底部 ⇒ 扇形高估
    let u_shape = "# U-shape, vertex 0 CANNOT see into the notch\n\
                   v 0.0 0.0 0.0\n\
                   v 4.0 0.0 0.0\n\
                   v 4.0 4.0 0.0\n\
                   v 3.0 4.0 0.0\n\
                   v 3.0 1.0 0.0\n\
                   v 1.0 1.0 0.0\n\
                   v 1.0 4.0 0.0\n\
                   v 0.0 4.0 0.0\n\
                   f 1 2 3 4 5 6 7 8\n";
    let u_mesh = parse_inline_obj(u_shape);
    assert_eq!(u_mesh.vertex_count(), 8);
    assert_eq!(
        u_mesh.triangle_count(),
        6,
        "fan from vertex 0 over 7 remaining vertices yields 7-1 = 6 triangles"
    );
    // 真值 = 4x4 - 2x3 = 16 - 6 = 10.0
    let fan_area = total_area(&u_mesh);
    assert_close(
        fan_area,
        19.0,
        "U-shape: the fan spans the notch, so this is the KNOWN WRONG value, not the truth",
    );
    // 显式确认"它确实不等于真值" —— 19.0 与 10.0 相差甚远, 故用绝对差判定,
    // 避开 `float_cmp` (精确比较 f32 会被本仓 lint 拒绝, 这里也没有确定性理由
    // 需要 bit 级相等: 这条断言的语义是"差得足够远", 不是"逐位不同")。
    assert!(
        (fan_area - 10.0).abs() > 1.0,
        "sanity: the fan must NOT be near the true U area (10.0); if this ever lands close \
         to 10.0 the algorithm improved (ear clipping) and this scope note must be withdrawn, \
         got {fan_area}"
    );
}

/// 解析一段内联 OBJ 文本 (仅测试用)
fn parse_inline_obj(text: &str) -> Mesh {
    let input = MeshInput {
        source: MeshSource::Bytes(text.as_bytes().to_vec()),
        format: MeshFormat::OBJ,
        coord_system: CoordSystem::YUpZForwardRH,
        length_unit: LengthUnit::Meter,
    };
    Mesh::parse(&input).expect("inline OBJ must parse")
}

/// 网格全部三角面的面积之和
fn total_area(mesh: &Mesh) -> f32 {
    mesh.triangles.iter().map(uai_core::Triangle::area).sum()
}

/// UAI-UT-CASE-203: 夹具相对路径约定 (`../tests/fixtures/`) 确实可解析
///
/// 把"cargo 把 CWD 设为包根"这一**假设**变成显式断言。
#[test]
fn case_203_relative_fixture_path_convention_resolves() {
    let direct = std::path::Path::new("../tests/fixtures/cube.obj");
    assert!(
        direct.is_file(),
        "cargo test CWD must be the package root so `../tests/fixtures/` resolves"
    );
    // 同一个夹具: 相对路径 与 CARGO_MANIFEST_DIR 锚定路径 必须指向同一文件
    let anchored = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("fixtures")
        .join("cube.obj");
    assert!(
        anchored.is_file(),
        "anchored fixture path must also resolve"
    );
    assert_eq!(
        std::fs::read(direct).expect("relative read").len(),
        std::fs::read(&anchored).expect("anchored read").len(),
        "both paths must resolve to the same fixture"
    );
}

/// UAI-UT-CASE-204: `Mesh::validate()` 的 `DegenerateTriangle` / `DuplicateVertex` 契约
///
/// 验证外部 crate 能按 variant 解构警告, 且 `index` / `count` 语义正确:
/// `count` 含报告顶点自身 (= matches + 1), 见 mesh.rs `Mesh::validate`。
#[test]
fn case_204_validate_reports_degenerate_and_duplicate() {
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
    let input = MeshInput::from_file("../tests/fixtures/__no_such_fixture__.obj")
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
    let err = MeshInput::from_file("../tests/fixtures/cube.txt")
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
        coord_system: uai_core::mesh::CoordSystem::YUpZForwardRH,
        length_unit: uai_core::mesh::LengthUnit::Meter,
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
        coord_system: uai_core::mesh::CoordSystem::YUpZForwardRH,
        length_unit: uai_core::mesh::LengthUnit::Meter,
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
        uai_core::mesh::CoordSystem::YUpZForwardRH,
        "coord_system must survive the round-trip"
    );
    assert_eq!(
        back.length_unit,
        uai_core::mesh::LengthUnit::Meter,
        "length_unit must survive the round-trip"
    );
    // 字节来源同样可往返
    let bytes_input = MeshInput {
        source: MeshSource::Bytes(b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n".to_vec()),
        format: MeshFormat::OBJ,
        coord_system: uai_core::mesh::CoordSystem::YUpZForwardRH,
        length_unit: uai_core::mesh::LengthUnit::Meter,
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

/// UAI-UT-CASE-214: `run_pipeline` 端到端产出合法 `RigOutput` (happy-path)
///
/// **本用例已于 2026-10-05 翻转** (原为"断言 stub 返回 `UAI-E-1002`")。翻转
/// 不是因为断言难以维持, 而是因为它固化的是一个**已消失**的实现: lane 3 已把
/// 5 阶段真实管线合入 dev (`3261eb7`), `run_pipeline` 不再无条件返回
/// `EmptyMesh`。把用例留在 stub 断言上, 等于让测试替"未实现"背书。
///
/// 断言分三层, 由弱到强:
/// 1. `Ok(RigOutput)` + 统计量自洽 (三角面数 = 夹具实际值, 区域数 = 1);
/// 2. 产物内部不变式 (`skeleton.validate()` 通过, schema / format 版本号固定);
/// 3. **D-43 确定性**: 同输入两次运行必须**逐字节相同**。这是比任何单字段
///    数值断言都强的性质 —— 只要管线里混进 wall-clock、无种子 RNG 或
///    `HashMap` 迭代顺序, 立刻失败。
#[test]
fn case_214_run_pipeline_produces_valid_rig_output() {
    let input = fixture_input("cube.obj");
    let config = PipelineConfig::default();
    assert_eq!(
        config.seed, 0xDEAD_BEEF,
        "PipelineConfig::default() seed is a documented contract (D-26)"
    );

    let output = run_pipeline(&input, &config).expect("run_pipeline must succeed on cube.obj");

    // (1) 统计量与夹具事实一致
    let stats = output.stats();
    assert_eq!(
        stats.total_triangles, 12,
        "cube.obj is a 6-quad fan = 12 triangles"
    );
    assert_eq!(stats.region_count, 1, "a single closed cube is one region");
    assert!(
        stats.joint_count >= 1,
        "the skeleton must always have at least a root joint, got {}",
        stats.joint_count
    );

    // (2) 产物内部不变式 + 版本号契约
    assert!(
        output.skeleton.validate().is_ok(),
        "emitted skeleton must satisfy its own invariants: {:?}",
        output.skeleton.validate()
    );
    assert_eq!(
        stats.region_count,
        output.evidence.len(),
        "one evidence per region"
    );
    assert_eq!(
        output.skeleton.joint_count(),
        stats.joint_count,
        "skeleton and stats must agree on the joint count"
    );
    assert_eq!(
        output.skeleton.bone_count(),
        stats.bone_count,
        "skeleton and stats must agree on the bone count"
    );
    assert_eq!(
        output.metadata["schema_version"],
        serde_json::json!(GEOMETRY_EVIDENCE_SCHEMA_VERSION),
        "metadata schema_version must match the lib constant"
    );

    // (3) D-43: 同输入必须逐字节可复现。
    // `RigOutput` derive 了 `PartialEq`, 故整份产物直接比较 —— 这比逐字段
    // 断言都强: 只要管线里混进壁钟时间、无种子 RNG、或 BTreeMap 以外的
    // 迭代顺序, 整个比较立刻失败, 不需要为每种新污染单独补断言。
    let again = run_pipeline(&input, &config).expect("second run must also succeed");
    assert_eq!(
        output, again,
        "D-43: two runs on identical input must produce an identical RigOutput"
    );
    assert_eq!(
        serde_json::to_string(&output).expect("serialize"),
        serde_json::to_string(&again).expect("serialize"),
        "D-43: serialised output must be byte-identical across runs"
    );
}

// ============================================================
// G-15: Provider 接线 —— 跨 crate 契约
//
// 上面 uai-core 内部的 stub 证明了逻辑分支; 这里换成 **uai-mock-providers
// 提供的真实实现**, 覆盖库内 stub 碰不到的一层: 公开 re-export 是否可用、
// 真实 provider 的 `name()` / `model_id` 是否如实落进 metadata、以及接线
// 之后 D-43 确定性是否仍然成立。
// ============================================================

/// 从骨架关节位置生成一段 LLM fixture YAML (假设精确落在已知关节上)
fn llm_fixture_yaml_at_joints(output: &uai_core::RigOutput) -> String {
    use std::fmt::Write as _;

    let mut yaml =
        String::from("- name: anchors\n  model_id: integration-fixture-v1\n  proposals:\n");
    for (i, joint) in output.skeleton.joints.values().enumerate() {
        write!(
            yaml,
            "    - label: anchor_{i}\n      position: [{:.9}, {:.9}, {:.9}]\n      confidence: 0.9\n      rationale: cross-crate fixture\n",
            joint.position.x, joint.position.y, joint.position.z
        )
        .expect("writing into a String cannot fail");
    }
    yaml
}

/// UAI-UT-CASE-215: 真实 `MockLlmProvider` 的假设被记录并与几何关节交叉核对
#[test]
fn case_215_real_mock_llm_is_wired_and_cross_checked() {
    use uai_core::{run_pipeline_with_providers, ProviderBundle};
    use uai_mock_providers::MockLlmProvider;

    let input = fixture_input("edge_cases/wedge.obj");
    let config = PipelineConfig::default();

    // 先跑纯几何路径取真实关节位置, 再让 mock 照着这些位置发假设 ——
    // "是否吻合" 因此是已知答案, 不需要反推容差。
    let baseline = run_pipeline(&input, &config).expect("baseline run");
    let joint_count = baseline.joint_count();
    assert!(joint_count > 0, "wedge.obj must yield at least one joint");

    let llm = MockLlmProvider::from_yaml(&llm_fixture_yaml_at_joints(&baseline))
        .expect("fixture YAML must be accepted by the real mock");
    assert_eq!(llm.fixture_count(), 1, "mock must be in fixture mode");

    let output = run_pipeline_with_providers(&input, &config, &ProviderBundle::with_llm(&llm))
        .expect("provider-backed run must succeed");

    // 假设条数与吻合条数都等于关节总数 (假设就落在关节上)
    assert_eq!(
        output.metadata["llm_proposal_count"].as_u64(),
        Some(joint_count as u64),
        "every injected hypothesis must be recorded"
    );
    assert_eq!(
        output.metadata["llm_agreed_count"].as_u64(),
        Some(joint_count as u64),
        "a hypothesis placed exactly on a joint must be counted as agreeing"
    );
    // 真实 provider 的名字与模型标识必须如实落进产物
    assert_eq!(
        output.metadata["llm_provider"].as_str(),
        Some(MockLlmProvider::NAME),
        "metadata must carry the real provider name, not a placeholder"
    );
    assert_eq!(
        output.metadata["llm_model_id"].as_str(),
        Some("integration-fixture-v1"),
        "metadata must carry the model id returned by the provider"
    );
    // UAI-FR-TOP-006: 假设是假设, 不得改写骨架
    assert_eq!(
        baseline.skeleton.joints, output.skeleton.joints,
        "LLM hypotheses must not alter the geometric skeleton"
    );
    // 交叉核对本身是纯读操作, 不得留下降级标记
    assert!(
        !output.degraded_flags().contains(&"LlmSeamPending"),
        "seam is wired, got {:?}",
        output.degraded_flags()
    );
}

/// UAI-UT-CASE-216: 真实 `MockPhysicsProvider` 清掉跳过标记并如实记账
#[test]
fn case_216_real_mock_physics_clears_skip_flag() {
    use uai_core::{run_pipeline_with_providers, ProviderBundle};
    use uai_mock_providers::MockPhysicsProvider;

    let input = fixture_input("edge_cases/wedge.obj");
    let config = PipelineConfig::default();
    let baseline = run_pipeline(&input, &config).expect("baseline run");
    let joint_count = baseline.joint_count();

    let physics = MockPhysicsProvider::new();
    let output =
        run_pipeline_with_providers(&input, &config, &ProviderBundle::with_physics(&physics))
            .expect("provider-backed run must succeed");

    assert_eq!(
        output.metadata["physics_checked_count"].as_u64(),
        Some(joint_count as u64),
        "every joint must have been submitted to the physics provider"
    );
    assert_eq!(
        output.metadata["physics_provider"].as_str(),
        Some(MockPhysicsProvider::NAME),
        "metadata must carry the real provider name"
    );
    let flags = output.degraded_flags();
    assert!(
        !flags.contains(&"PhysicsSkipped"),
        "physics actually ran, so the skip marker must be gone, got {flags:?}"
    );
    assert!(
        flags.contains(&"LlmSeamPending"),
        "no LLM was supplied, so the seam marker must still be reported, got {flags:?}"
    );

    // 关节位置来自网格顶点或区域质心, 按定义落在网格包围盒内 (边界算在内),
    // 旋转是单位四元数, 因此真实 mock 不应拒绝任何关节。这条断言的推理依据
    // 写在注释里 —— 若将来 `infer_joints` 引入包围盒外的锚点, 它会红, 那
    // 说明锚点逻辑变了, 需要重新评估而不是放宽断言。
    assert_eq!(
        output.metadata["physics_rejected_count"].as_u64(),
        Some(0),
        "joints are mesh vertices / region centroids, hence inside the world AABB"
    );
    // 物理校验是只读的
    assert_eq!(baseline.skeleton.joints, output.skeleton.joints);
    assert_eq!(baseline.evidence, output.evidence);
}

/// UAI-UT-CASE-217: 接入**真实** provider 后 D-43 确定性仍成立
#[test]
fn case_217_provider_backed_runs_are_deterministic() {
    use uai_core::{run_pipeline_with_providers, ProviderBundle};
    use uai_mock_providers::{MockLlmProvider, MockPhysicsProvider};

    let input = fixture_input("edge_cases/cylinder_long.obj");
    let config = PipelineConfig::default();
    let llm = MockLlmProvider::from_yaml(
        "- name: one\n  model_id: determinism-v1\n  proposals:\n    - label: c\n      position: [0.0, 0.0, 0.0]\n      confidence: 0.5\n      rationale: r\n",
    )
    .expect("fixture YAML");
    let physics = MockPhysicsProvider::new();
    let bundle = ProviderBundle::new(&llm, &physics);

    let first = run_pipeline_with_providers(&input, &config, &bundle).expect("first run");
    let second = run_pipeline_with_providers(&input, &config, &bundle).expect("second run");

    // 整份 `RigOutput` 直接比较 —— provider 接进来之后, 任何壁钟时间、
    // 无种子 RNG 或非 BTreeMap 迭代顺序都会让这个比较立刻失败。
    assert_eq!(
        first, second,
        "D-43: provider-backed runs must be byte-identical across runs"
    );
    assert_eq!(
        serde_json::to_string(&first).expect("serialize"),
        serde_json::to_string(&second).expect("serialize"),
        "D-43: serialised provider-backed output must be byte-identical"
    );
    // 不得把任何壁钟/耗时字段混进 metadata
    for key in first.metadata.keys() {
        assert!(
            !key.contains("elapsed") && !key.contains("duration"),
            "provider metadata must not carry a wall-clock field, got {key:?}"
        );
    }
}

/// UAI-UT-CASE-218: 空 `ProviderBundle` 走老路径 (公开 re-export 可用性)
#[test]
fn case_218_empty_provider_bundle_takes_the_legacy_path() {
    use uai_core::{run_pipeline_with_providers, ProviderBundle};

    let config = PipelineConfig::default();
    for name in [
        "cube.obj",
        "edge_cases/wedge.obj",
        "edge_cases/unit_sphere.obj",
    ] {
        let input = fixture_input(name);
        let legacy = run_pipeline(&input, &config).expect("legacy entry");
        let empty = run_pipeline_with_providers(&input, &config, &ProviderBundle::none())
            .expect("empty bundle entry");
        assert_eq!(
            serde_json::to_string(&legacy).expect("serialize"),
            serde_json::to_string(&empty).expect("serialize"),
            "{name}: an empty ProviderBundle must produce the same output as the legacy entry"
        );
        assert_eq!(
            empty.degraded_flags(),
            vec!["PhysicsSkipped", "LlmSeamPending"],
            "{name}: with no provider the degradation markers must stay exactly as before"
        );
    }
}
