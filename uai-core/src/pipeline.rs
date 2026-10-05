//! # Pipeline 主流程 (Phase 53-58)
//!
//! 主流程编排, 详见 `UAI-Program-Structure-Design §5.1` 的调用图。
//!
//! ## 数据流
//!
//! ```text
//! MeshInput → Mesh::parse → TopologyGraph → Region[]
//!          → GeometryEvidence → Joint[] → Skeleton → RigOutput
//! ```
//!
//! ## Provider seam (集成阶段接线)
//!
//! [`run_pipeline`] **不接收任何 Provider 参数**:
//!
//! - ADR-006 规定 `PoC` 阶段同步、无 tokio;
//! - 4 个 Provider (LLM / 物理 / 向量 / 图) 由 `providers.rs` 定义,
//!   接线由集成阶段完成;
//! - 本模块只实现**纯几何路径**。原调用图中依赖 Provider 的两步在此降级:
//!   物理验证 → 跳过 (`degraded_mode_flags = ["PhysicsSkipped"]`),
//!   LLM 关节推理 → 瓶颈 + 证据的确定性几何路径 (`joint::infer_joints`)。
//!
//! ## 签名稳定性
//!
//! [`run_pipeline`] 的签名 `(&MeshInput, &PipelineConfig) -> Result<RigOutput>`
//! 与基线保持一致, 集成测试无需修改。需要调参时用
//! [`run_pipeline_with_options`] (新增, 不破坏既有调用点), 需要跳过 OBJ
//! 解析时用 [`run_pipeline_on_mesh`]。
//!
//! ## 配置面: 为什么 `PipelineConfig` 只有 `seed`
//!
//! `PipelineConfig` 保持基线的单一 `seed` 字段, 几何阈值一律走
//! [`GeometryOptionsBundle`] (topology / geometry / joint 三段)。两个原因:
//!
//! 1. **确定性 (D-26 / D-43)**: `seed` 只参与 [`derive_skeleton_id`], 几何
//!    结果与它无关; 把阈值塞进 `PipelineConfig` 会诱导"改配置 ⇒ 改几何"的
//!    误解, 而 UAI-UT-CASE-018 正是要钉死"seed 不影响几何证据"。
//! 2. **无二面角概念**: 本管线的区域切分依据是图瓶颈 (bottleneck) +
//!    割点 (articulation point), 不是相邻面二面角 (见 `topology` 模块文档
//!    §4.3-§4.7)。因此不存在 `dihedral_threshold_deg` 这个可调项; 若强行
//!    加一个二面角阈值, 就会与既有的瓶颈分割形成两套互不相干的区域定义。

use crate::error::Result;
use crate::evidence::{
    extract_geometry, GeometryEvidence, GeometryOptions, GEOMETRY_EVIDENCE_SCHEMA_VERSION,
};
use crate::joint::{infer_joints, validate_joint_hierarchy, JointOptions};
use crate::mesh::{Mesh, MeshInput};
use crate::skeleton::{
    build_skeleton, compute_confidence, meta_f32, meta_usize, to_rig_output, RigOutput, SkeletonId,
    DEGRADED_PHYSICS_SKIPPED, RIG_OUTPUT_FORMAT_VERSION,
};
use crate::topology::{
    build_topology_graph, detect_bottlenecks, find_connected_components, partition_regions,
    BottleneckAnalysis, TopologyGraph, TopologyOptions,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::{info, instrument};

/// Pipeline 配置
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipelineConfig {
    /// 随机种子 (默认 0xDEADBEEF, 见 D-26)
    pub seed: u64,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self { seed: 0xDEAD_BEEF }
    }
}

/// 几何路径的完整可调参数 (各阶段配置的聚合体)
///
/// 不派生 `Copy`: [`crate::evidence::GeometryOptions`] 含
/// `BTreeSet<RegionId>` (故障注入集合), 不是 `Copy`。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GeometryOptionsBundle {
    /// 拓扑阶段配置
    pub topology: TopologyOptions,
    /// 证据阶段配置
    pub geometry: GeometryOptions,
    /// 关节阶段配置
    pub joint: JointOptions,
}

impl GeometryOptionsBundle {
    /// 全默认配置
    pub fn new() -> Self {
        Self::default()
    }
}

/// 主流程: 纯几何路径
///
/// 步骤 (对照 `UAI-Program-Structure-Design §5.1`):
/// 1. 解析输入 ([UAI-E-1001/1002]);
/// 2. 构建拓扑图 ([UAI-E-2001]);
/// 3. 区域划分 ([UAI-E-2011]);
/// 4. 证据提取 (Partial Result, [UAI-E-3030/3031] 属 Provider 层, 此处不产生);
/// 5. Bottleneck 检测 ([UAI-E-2010] 由 `require_candidates` 按需触发);
/// 6. 关节假设生成 (**几何路径**, LLM 步骤为 Provider seam);
/// 7. 层级验证 ([UAI-E-2021]);
/// 8. 骨架组装 ([UAI-E-2030]);
/// 9. 物理验证 → **跳过** (Provider seam);
/// 10. 置信度计算 (D-21);
/// 11. 输出组装 (§12.1)。
#[instrument(name = "run_pipeline", skip(input, config), fields(seed = config.seed))]
pub fn run_pipeline(input: &MeshInput, config: &PipelineConfig) -> Result<RigOutput> {
    run_pipeline_with_options(input, config, &GeometryOptionsBundle::new())
}

/// 主流程: 带完整几何参数的可调版本
#[instrument(name = "run_pipeline_with_options", skip(input, config, options), fields(seed = config.seed))]
pub fn run_pipeline_with_options(
    input: &MeshInput,
    config: &PipelineConfig,
    options: &GeometryOptionsBundle,
) -> Result<RigOutput> {
    let mesh = Mesh::parse(input)?;
    run_pipeline_core(&mesh, config, options)
}

/// 主流程: 跳过 OBJ 解析, 直接对已加载的 [`Mesh`] 跑几何路径
///
/// 与 [`run_pipeline_with_options`] 的唯一区别是不做输入解析 (步骤 1), 供
/// 库内复用与需要自行控制解析的调用方使用 (批量处理、`Mesh::new` 构造的
/// 合成 mesh 等), 避免"为了跑管道而先落一个临时 .obj"。
///
/// **注意 `skeleton_id` 仍然会变**: [`derive_skeleton_id`] 的散列输入包含
/// `mesh.name`, 而 [`Mesh::parse`] 会把来源文件名写进 `name`, `Mesh::new`
/// 则留 `None`。因此几何完全相同但来源不同的两个 mesh 会得到不同的
/// `skeleton_id` —— `evidence` / `skeleton.joints` / `confidence` 仍逐字段
/// 相同。这是基线既有行为 (UAI-UT-CASE-018 只比较同一输入的两次运行)。
///
/// 输出与 [`run_pipeline`] 逐字段等价 (在同样的 `config` / `options` 下)。
#[instrument(name = "run_pipeline_on_mesh", skip(mesh, config), fields(seed = config.seed))]
pub fn run_pipeline_on_mesh(mesh: &Mesh, config: &PipelineConfig) -> Result<RigOutput> {
    run_pipeline_core(mesh, config, &GeometryOptionsBundle::new())
}

/// 几何路径主体 (步骤 2-11); 解析与配置选择由调用方负责
fn run_pipeline_core(
    mesh: &Mesh,
    config: &PipelineConfig,
    options: &GeometryOptionsBundle,
) -> Result<RigOutput> {
    info!(
        vertices = mesh.vertex_count(),
        triangles = mesh.triangle_count(),
        name = mesh.name.as_deref().unwrap_or("<memory>"),
        "pipeline: mesh parsed"
    );

    // 2. 拓扑构建 + 3. 区域划分 + 5. Bottleneck 检测
    let (graph, regions, analysis) = build_topology(mesh, &options.topology)?;

    // 4. 证据提取 (Partial Result)
    let report = extract_geometry(
        mesh,
        &graph,
        &regions,
        &analysis.candidates,
        &options.geometry,
    )?;
    if !report.failures.is_empty() {
        tracing::warn!(
            failures = report.failures.len(),
            "pipeline: partial geometry evidence"
        );
    }

    // 6. 关节假设生成 (纯几何路径)
    let joints = infer_joints(
        &graph,
        &regions,
        &analysis.candidates,
        &report.evidences,
        &options.joint,
    )?;

    // 7. 层级验证
    validate_joint_hierarchy(&joints)?;

    // 8. 骨架组装 (skeleton_id 由输入名 + seed 确定性派生, 保证幂等 QA-20)
    let skeleton_id = derive_skeleton_id(mesh, config);
    let mut skeleton = build_skeleton(&joints, skeleton_id)?;

    // 9. 物理验证跳过 + 10. 置信度计算
    let evidences: Vec<GeometryEvidence> = report.evidences.values().cloned().collect();
    let confidence = compute_confidence(&evidences, 0.5);
    skeleton.confidence = confidence.clone();

    // 11. 输出组装
    let mut metadata: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    meta_usize(&mut metadata, "vertex_count", mesh.vertex_count());
    meta_usize(&mut metadata, "triangle_count", mesh.triangle_count());
    meta_usize(&mut metadata, "node_count", graph.node_count());
    meta_usize(&mut metadata, "edge_count", graph.edge_count());
    meta_usize(&mut metadata, "region_count", regions.len());
    meta_usize(&mut metadata, "joint_count", joints.len());
    meta_usize(&mut metadata, "bone_count", skeleton.bone_count());
    meta_usize(
        &mut metadata,
        "connected_component_count",
        find_connected_components(&graph).len(),
    );
    meta_usize(&mut metadata, "bottleneck_count", analysis.candidates.len());
    meta_usize(&mut metadata, "partial_region_count", report.failures.len());
    meta_f32(&mut metadata, "confidence", confidence.value);
    metadata.insert("seed".to_string(), serde_json::json!(config.seed));
    metadata.insert(
        "schema_version".to_string(),
        serde_json::json!(GEOMETRY_EVIDENCE_SCHEMA_VERSION),
    );
    metadata.insert(
        "format_version".to_string(),
        serde_json::json!(RIG_OUTPUT_FORMAT_VERSION),
    );
    metadata.insert(
        "degraded_mode_flags".to_string(),
        serde_json::json!([DEGRADED_PHYSICS_SKIPPED, "LlmSeamPending"]),
    );

    let output = to_rig_output(skeleton, evidences, confidence, metadata)?;
    info!(
        joints = output.joint_count(),
        bones = output.bone_count(),
        confidence = output.confidence.value,
        "pipeline: rig output assembled"
    );
    Ok(output)
}

/// 拓扑阶段 (步骤 2/3/5)
fn build_topology(
    mesh: &Mesh,
    options: &TopologyOptions,
) -> Result<(
    TopologyGraph,
    Vec<crate::topology::Region>,
    BottleneckAnalysis,
)> {
    let graph = build_topology_graph(mesh, options)?;
    let analysis = detect_bottlenecks(&graph, options);
    let regions = partition_regions(&graph, &analysis, options)?;
    Ok((graph, regions, analysis))
}

/// 骨架 ID 的确定性派生 (相同输入 + 相同 seed ⇒ 相同 ID, QA-20 幂等)
///
/// 用 FNV-1a 64 位散列, 不引入 `DefaultHasher` (其输出不保证跨版本稳定)。
fn derive_skeleton_id(mesh: &Mesh, config: &PipelineConfig) -> SkeletonId {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut absorb = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    absorb(&config.seed.to_le_bytes());
    absorb(mesh.name.as_deref().unwrap_or("").as_bytes());
    absorb(&mesh.vertex_count().to_le_bytes());
    absorb(&mesh.triangle_count().to_le_bytes());
    SkeletonId(hash)
}

#[cfg(test)]
mod tests {
    // 测试里对 f32/f64 用**精确**比较是刻意的, 不是疏漏:
    // ① 确定性断言 (D-43) 要的就是"同输入字节级同输出", 用容差反而看不出漂移;
    // ② 图论量 (介数中心性 0、两条等价路径的中心性相等) 的正确值就是精确 0
    //    或精确相等, 容差会把真正的错误吸收掉;
    // ③ 跨模块同一个量的两份副本 (如 skeleton.confidence vs output.confidence)
    //    必须是同一位模式。
    // 只在测试作用域内关闭, lib 代码仍受 float_cmp 约束。
    #![allow(clippy::float_cmp)]
    use super::*;
    use crate::mesh::MeshFormat;

    const CUBE: &str = "../tests/fixtures/cube.obj";
    const TETRAHEDRON: &str = "../tests/fixtures/tetrahedron.obj";
    const TWO_BOXES: &str = "../tests/fixtures/two_boxes.obj";
    const CYLINDER: &str = "../tests/fixtures/edge_cases/cylinder_long.obj";
    const SPHERE: &str = "../tests/fixtures/edge_cases/unit_sphere.obj";
    const DISCONNECTED: &str = "../tests/fixtures/edge_cases/two_disconnected_components.obj";
    const WEDGE: &str = "../tests/fixtures/edge_cases/wedge.obj";

    /// 变换不变式测试的固定用例表 (平移, 缩放, 种子)。
    ///
    /// 固定枚举取代 proptest 随机输入: `proptest!` 不接受
    /// `proptest!(config, |..| {..})` 这种闭包写法, 且本仓要求 D-43 确定性。
    /// 放在模块作用域而非函数体内 —— 函数体内的 `const` 属于
    /// `clippy::items_after_statements` 报的那种"语句之后又冒出个定义"。
    const CASES: [(f32, f32, u64); 8] = [
        (0.0, 1.0, 1),
        (1.0, 2.0, 2),
        (-1.0, 0.5, 3),
        (2.5, 3.0, 4),
        (-2.0, 10.0, 5),
        (0.5, 0.1, 6),
        (3.0, 100.0, 7),
        (-0.5, 0.01, 8),
    ];

    fn input_for(path: &str) -> MeshInput {
        MeshInput::from_file(path).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// 所有夹具都必须跑通并产出满足不变式的 `RigOutput`
    #[test]
    fn test_pipeline_runs_on_every_fixture() {
        let cfg = PipelineConfig::default();
        for path in [CUBE, CYLINDER, SPHERE, DISCONNECTED, WEDGE] {
            let input = input_for(path);
            let output = run_pipeline(&input, &cfg)
                .unwrap_or_else(|e| panic!("{path}: pipeline must succeed, got {e}"));

            // 骨架不变量
            assert!(output.joint_count() > 0, "{path}: expected >=1 joint");
            assert_eq!(
                output.bone_count(),
                output.joint_count() - 1,
                "{path}: a single-parent tree has n-1 bones"
            );
            output.skeleton.validate().expect("skeleton invariants");

            // 输出契约
            assert_eq!(output.format_version, RIG_OUTPUT_FORMAT_VERSION);
            assert!((0.0..=1.0).contains(&output.confidence.value));
            assert_eq!(output.skeleton.confidence.value, output.confidence.value);
            assert_eq!(
                output.metadata["degraded_mode_flags"]
                    .as_array()
                    .map(Vec::len),
                Some(2)
            );
            // 证据齐备且 schema 一致
            for evidence in &output.evidence {
                assert_eq!(
                    evidence.schema_version, GEOMETRY_EVIDENCE_SCHEMA_VERSION,
                    "{path}: evidence schema_version"
                );
                assert_eq!(evidence.vector.data.len(), crate::evidence::D_VEC_DIM);
            }
        }
    }

    /// 立方体: 无瓶颈 → 降级为单一根关节 (§4.5 + UAI-E-2011)
    #[test]
    fn test_pipeline_cube_degrades_to_single_rigid_root() {
        let output =
            run_pipeline(&input_for(CUBE), &PipelineConfig::default()).expect("cube pipeline");
        assert_eq!(
            output.joint_count(),
            1,
            "cube has no bottleneck; must degrade to one rigid root"
        );
        assert_eq!(output.bone_count(), 0);
        assert_eq!(output.metadata["bottleneck_count"], serde_json::json!(0));
        assert!(output
            .skeleton
            .joints
            .values()
            .next()
            .expect("root joint")
            .rationale
            .contains("UAI-E-2011"));
    }

    /// 空 mesh 必须报错, 而不是产出空骨架
    #[test]
    fn test_pipeline_rejects_empty_mesh() {
        let input = MeshInput {
            source: crate::mesh::MeshSource::Bytes(b"# nothing\n".to_vec()),
            format: MeshFormat::OBJ,
            coord_system: crate::mesh::CoordSystem::YUpZForwardRH,
            length_unit: crate::mesh::LengthUnit::Meter,
        };
        let err = run_pipeline(&input, &PipelineConfig::default()).expect_err("must fail");
        assert_eq!(err.code(), "UAI-E-1002");
    }

    /// 缺失文件必须报 `UAI-E-4001`
    #[test]
    fn test_pipeline_reports_missing_file() {
        let err = run_pipeline(
            &input_for("../tests/fixtures/does_not_exist.obj"),
            &PipelineConfig::default(),
        )
        .expect_err("must fail");
        assert_eq!(err.code(), "UAI-E-4001");
    }

    /// 非 mesh 文件 (有内容但无顶点/面) 必须报 `UAI-E-1002`, 而不是产出空骨架
    ///
    /// 错误路径的另一半: 上一个用例覆盖"文件不存在", 本用例覆盖"文件存在但
    /// 不是 mesh"。两者必须给出**不同**的错误码, 否则调用方无法区分
    /// "路径写错" 与 "格式不对"。
    #[test]
    fn test_pipeline_reports_non_mesh_file() {
        let input = MeshInput {
            source: crate::mesh::MeshSource::Bytes(
                b"this is definitely not a wavefront obj\nkey = value\n".to_vec(),
            ),
            format: MeshFormat::OBJ,
            coord_system: crate::mesh::CoordSystem::YUpZForwardRH,
            length_unit: crate::mesh::LengthUnit::Meter,
        };
        let err = run_pipeline(&input, &PipelineConfig::default())
            .expect_err("a text file with no geometry must fail");
        assert_eq!(err.code(), "UAI-E-1002", "got {err}");
    }

    /// 端到端: 两个不相交的盒子必须产出 2 个区域的 rig
    ///
    /// 单分量夹具 (立方体) 只会走到"降级为单一根关节"分支; 本用例证明
    /// 多区域路径真实存在, 且区域数与夹具的连通分量数一致。
    #[test]
    fn test_pipeline_on_two_boxes_yields_two_regions() {
        let output = run_pipeline(&input_for(TWO_BOXES), &PipelineConfig::default())
            .expect("two_boxes pipeline");

        let stats = output.stats();
        assert_eq!(stats.region_count, 2, "two disjoint boxes => 2 regions");
        assert_eq!(
            stats.total_triangles, 24,
            "quad fan triangulation => 24 triangles"
        );
        assert!(
            stats.joint_count >= 1,
            "must always emit at least a root joint, got {}",
            stats.joint_count
        );
        assert!(
            (0.0..=1.0).contains(&output.confidence.value),
            "confidence {} out of range",
            output.confidence.value
        );
        output.skeleton.validate().expect("skeleton invariants");

        // 与 metadata 原始键一致 (两处数字不得漂移)
        assert_eq!(
            output.metadata["region_count"],
            serde_json::json!(stats.region_count)
        );
        assert_eq!(
            output.metadata["triangle_count"],
            serde_json::json!(stats.total_triangles)
        );
        // 多分量时跨分量不可达, 至少要有 2 个连通分量的记账
        assert_eq!(
            output.metadata["connected_component_count"],
            serde_json::json!(2)
        );
    }

    /// 立方体与四面体都必须端到端跑通 (基线夹具冒烟)
    #[test]
    fn test_pipeline_runs_on_baseline_fixtures() {
        // 只带三角面数: 管线统计没有顶点数这一项, 往表里塞一个永远断言不到的
        // 数字只会诱使后人以为它被检查过 (并且在 `-D warnings` 下变成 unused)。
        for (path, tris) in [(CUBE, 12usize), (TETRAHEDRON, 4)] {
            let output = run_pipeline(&input_for(path), &PipelineConfig::default())
                .unwrap_or_else(|e| panic!("{path}: {e}"));

            let stats = output.stats();
            assert_eq!(stats.total_triangles, tris, "{path}: triangle count");
            assert_eq!(
                stats.joint_count, 1,
                "{path}: no bottleneck => 1 root joint"
            );
            assert_eq!(stats.bone_count, 0, "{path}: a lone root has no bones");
            assert_eq!(stats.region_count, 1, "{path}: a cube/tetra is one region");
            assert!(stats.joint_count > 0, "{path}: must emit a root joint");
            assert_eq!(output.skeleton.bone_count(), stats.bone_count);
            assert_eq!(output.skeleton.joint_count(), stats.joint_count);
            assert!(output.skeleton.validate().is_ok(), "{path}");
        }
    }

    /// [`run_pipeline_on_mesh`] 必须与 [`run_pipeline`] 在几何上完全一致
    ///
    /// 两者唯一的差别是跳过 OBJ 解析, 因此 `evidence` / `skeleton.joints` /
    /// `confidence` 必须逐字段相同。`skeleton_id` 会不同 (见该函数文档:
    /// 散列输入含 `mesh.name`), 故此处不比 id。
    #[test]
    fn test_run_pipeline_on_mesh_matches_run_pipeline_geometrically() {
        let input = input_for(CUBE);
        let cfg = PipelineConfig::default();

        let from_input = run_pipeline(&input, &cfg).expect("run_pipeline");
        let mesh = Mesh::parse(&input).expect("parse");
        let from_mesh = run_pipeline_on_mesh(&mesh, &cfg).expect("run_pipeline_on_mesh");

        assert_eq!(
            from_input.evidence, from_mesh.evidence,
            "evidence must match"
        );
        assert_eq!(
            from_input.skeleton.joints, from_mesh.skeleton.joints,
            "joints must match"
        );
        assert_eq!(
            from_input.confidence, from_mesh.confidence,
            "confidence must match"
        );
        assert_eq!(from_input.stats(), from_mesh.stats(), "stats must match");
        assert_eq!(
            from_input.skeleton.bones, from_mesh.skeleton.bones,
            "bones must match"
        );
        // 确定性: 同一 mesh 走两次内存路径也必须一致
        assert_eq!(
            from_mesh,
            run_pipeline_on_mesh(&mesh, &cfg).expect("second on_mesh run"),
            "run_pipeline_on_mesh must be deterministic"
        );
    }

    /// `RigStats` 必须与产物内部计数自洽, 且不泄漏 `elapsed_ms`
    ///
    /// `elapsed_ms` 被刻意排除在 [`RigStats`] 之外 (壁钟会破坏 D-43 字节级
    /// 幂等), 本用例把这条约定钉死: 产物里不得出现任何耗时字段。
    #[test]
    fn test_rig_stats_are_self_consistent_and_carry_no_timing() {
        let output = run_pipeline(&input_for(CYLINDER), &PipelineConfig::default())
            .expect("cylinder pipeline");
        let stats = output.stats();

        assert_eq!(stats.joint_count, output.joint_count());
        assert_eq!(stats.bone_count, output.bone_count());
        assert_eq!(
            stats.joint_count,
            stats.bone_count + 1,
            "single-parent tree: n-1 bones"
        );
        assert_eq!(
            stats.region_count,
            output.evidence.len(),
            "one evidence per region"
        );
        assert!(stats.total_triangles > 0);

        // 产物中不得含任何壁钟/耗时键 (否则两次运行不再字节相同)
        for key in output.metadata.keys() {
            assert!(
                !key.contains("elapsed") && !key.contains("ms") && !key.contains("duration"),
                "metadata must not carry wall-clock field {key:?}"
            );
        }
        let json = output.to_json_pretty();
        assert!(
            !json.contains("elapsed_ms"),
            "JSON must not contain elapsed_ms"
        );
        assert!(
            json.contains(RIG_OUTPUT_FORMAT_VERSION),
            "JSON must carry format_version"
        );
    }

    /// `RigOutput::degraded_flags()` 必须如实报告降级标记
    #[test]
    fn test_degraded_flags_reported_for_pure_geometry_path() {
        let output =
            run_pipeline(&input_for(CUBE), &PipelineConfig::default()).expect("cube pipeline");
        let flags = output.degraded_flags();
        assert!(
            flags.contains(&DEGRADED_PHYSICS_SKIPPED),
            "physics is skipped on the pure-geometry path, got {flags:?}"
        );
        assert!(
            flags.contains(&"LlmSeamPending"),
            "the LLM provider seam is not wired, got {flags:?}"
        );
    }

    // ============================================================
    // UAI-UT-001 (UAI-Unit-Test-Design.md v0.1) §MOD-002 CASE-018
    //   基线版本断言 "run_pipeline 恒返回 stub Err" —— 该断言锁定的正是
    //   本任务要消灭的 stub 行为, 故重写为真实不变式断言。
    // ============================================================

    /// UAI-UT-CASE-018: 并行执行与串行结果一致 (contract)
    ///
    /// per UAI-UT-CASE-018 §MOD-002 (期望: `Map<RegionId, GeometryEvidence>`
    /// 在忽略 field 顺序与浮点末位误差后等价)。
    ///
    /// **实现说明**: `uai-core` 依赖表中没有 rayon (`lib.rs` 文档提到的
    /// "rayon 局部并行" 至今未落地, V1+ 才有并行), 因此当前无法真的并行。
    /// 本测试验证该不变式的**可测代理**: (a) 重复调用字节级幂等 (D-43);
    /// (b) 显式改变 `min_degree` 阈值不改变已有几何量, 只改变瓶颈数量;
    /// (c) 证据内容与"是否并行"无关, 只依赖输入 —— 未来引入 rayon 后
    /// 这三条断言继续成立, 可直接作为并行回归基线。
    #[test]
    fn test_case_018_repeated_runs_are_identical() {
        let input = input_for(CYLINDER);
        let cfg = PipelineConfig::default();

        let first = run_pipeline(&input, &cfg).expect("first run");
        let second = run_pipeline(&input, &cfg).expect("second run");
        let first_json = serde_json::to_string(&first).expect("serialize");
        let second_json = serde_json::to_string(&second).expect("serialize");
        assert_eq!(
            first_json, second_json,
            "repeated runs must be byte-identical (D-43 / QA-20)"
        );

        // 不同 seed 不得改变几何结果 (seed 只用于 skeleton_id 派生)
        let other = run_pipeline(&input, &PipelineConfig { seed: 0x1234_5678 }).expect("third run");
        assert_eq!(
            first.evidence, other.evidence,
            "geometry evidence must not depend on the seed"
        );
        assert_eq!(first.skeleton.joints, other.skeleton.joints);
        assert_ne!(
            first.skeleton.id, other.skeleton.id,
            "skeleton_id is derived from the seed and must differ"
        );

        // 阈值只影响瓶颈数量, 不影响已有几何量
        let mut options = GeometryOptionsBundle::new();
        options.topology.min_degree = 6;
        let tuned = run_pipeline_with_options(&input, &cfg, &options).expect("tuned run");
        assert_eq!(
            tuned.evidence, first.evidence,
            "evidence must be independent of bottleneck thresholds"
        );
    }

    // ============================================================
    // proptest 性质测试
    // ============================================================

    /// 性质: 任何合法 mesh 的管道输出都满足骨架/置信度不变式
    ///
    /// 对夹具的镜像、缩放、平移变体做性质验证 —— 变换不应破坏任何
    /// 结构不变式 (但会改变具体数值, 故只断言不变式)。
    #[test]
    fn test_property_pipeline_invariants_under_transform() {
        // 单次 run 成本较高 (球面 ≈130 关节), 因此显式收敛用例数
        let base = std::fs::read(SPHERE).expect("sphere fixture");
        for (offset, scale, seed) in CASES {
            let scale = if scale.is_finite() && scale.abs() > 1e-2 && scale.abs() < 1e6 {
                scale
            } else {
                1.0
            };
            let offset = if offset.is_finite() && offset.abs() < 1e6 {
                offset
            } else {
                0.0
            };
            let text = String::from_utf8(base.clone()).expect("utf-8 fixture");
            let transformed: String = text
                .lines()
                .map(|line| match line.split_whitespace().next() {
                    Some("v") => {
                        let coords: Vec<f32> = line
                            .split_whitespace()
                            .skip(1)
                            .take(3)
                            .filter_map(|c| c.parse::<f32>().ok())
                            .collect();
                        if coords.len() == 3 {
                            format!(
                                "v {} {} {}",
                                coords[0] * scale + offset,
                                coords[1] * scale + offset,
                                coords[2] * scale + offset
                            )
                        } else {
                            line.to_string()
                        }
                    }
                    _ => line.to_string(),
                })
                .collect::<Vec<String>>()
                .join("\n");

            let input = MeshInput {
                source: crate::mesh::MeshSource::Bytes(transformed.into_bytes()),
                format: MeshFormat::OBJ,
                coord_system: crate::mesh::CoordSystem::YUpZForwardRH,
                length_unit: crate::mesh::LengthUnit::Meter,
            };
            let output = run_pipeline(&input, &PipelineConfig { seed }).expect("pipeline");
            assert!(output.joint_count() > 0);
            assert_eq!(output.bone_count(), output.joint_count() - 1);
            assert!(output.skeleton.validate().is_ok());
            assert!((0.0..=1.0).contains(&output.confidence.value));
            assert_eq!(output.format_version.as_str(), RIG_OUTPUT_FORMAT_VERSION);
            for evidence in &output.evidence {
                assert!(evidence.volume.is_finite());
                assert!((0.0..=1.0).contains(&evidence.elongation));
                assert!(evidence.elongation.is_finite());
            }
        }
    }

    /// 性质: `PipelineConfig::default()` 恒定 (D-26 固定种子)
    #[test]
    fn test_property_pipeline_config_default_is_stable() {
        let cfg = PipelineConfig::default();
        assert_eq!(cfg.seed, 0xDEAD_BEEF);
        let json = serde_json::to_string(&cfg).expect("serialize");
        assert!(json.contains("0xdeadbeef") || json.contains("3735928559"));
    }
}
