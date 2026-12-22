//! # EXIT-008 接口测试：Provider 切换（**仅配置切换**）
//!
//! 依据 `UAI-POC-EXIT-008`（「替换为真实 Provider 时核心模块代码不需要修改（仅配置切换）」，
//! 验证方式：**架构评审 + 接口测试**）与 `UAI-IT-CASE-026 / 037 / 050`
//! （`026` = Vector Mock↔Real-Local、`037` = LLM Mock→Local、`050` = Physics Mock↔Local）：
//! 「**同集成点切换 Mock/Real Provider，调用方代码无修改**」。
//!
//! ## 本文件如何把"调用方代码无修改"变成可执行断言
//!
//! 每个用例只有**一个**调用方函数（[`retrieve_via_profile`] / [`invoke_via_profile`] /
//! [`simulate_via_profile`] / [`run_pipeline_via_profile`]），
//! 两轮调用之间**只换 [`ProviderProfile`]**（配置数据），调用方函数**一行不改**。
//! 断言两轮返回的**结构**一致。
//!
//! ## "Real" 一侧的两类来源
//!
//! | 用例 | "Real" 一侧 | 说明 |
//! |---|---|---|
//! | IT-026 / 026b | [`InMemoryVectorProvider`] / [`PetgraphGraphProvider`] | 仓内**已存在**的真实本地参考实现（`uai-mock-providers`）⇒ IT-026 **完整**执行 |
//! | IT-037 / IT-050 / 核心不变性 | 本文件内自建的**独立实现** | 真实实现（`Local-GPT4All` / `Local-Rapier`）属 **V1+**：`GPT4All` / `Rapier` 均不在依赖树内，引入即**新增外部依赖**（须 Ulysses 显式授权）。独立实现承担的是"核心链路只依赖端口 trait、不依赖任何具体类型"这一**可执行部分** |
//!
//! 独立实现与 mock **无继承关系**，且返回**相同数据** —— 因此核心链路的产物可以
//! **逐字段相等**，这正是"换实现不改核心"的直接证据。
//!
//! [`InMemoryVectorProvider`]: uai_mock_providers::InMemoryVectorProvider
//! [`PetgraphGraphProvider`]: uai_mock_providers::PetgraphGraphProvider

use std::path::{Path, PathBuf};

use uai_core::evidence::{GeometryEvidence, GeometryEvidenceAggregator};
use uai_core::mesh::{Mesh, MeshInput, Triangle, Vec3};
use uai_core::partition::{partition_graph, PartitionConfig, StructuralPartGraph};
use uai_core::pipeline::{run_pipeline_with, PipelineConfig, PipelineOutput, PipelineProviders};
use uai_core::providers::{
    DslCandidate, GraphProvider, LlmError, LlmProvider, MotionProbe, PhysicsError, PhysicsProvider,
    ProviderProfile, RigHypothesis, ScoredRef, SubgraphQuery, ValidationMetrics, VectorProvider,
};
use uai_core::retrieval::{PatternRetriever, SimilarPattern};
use uai_mock_providers::{BackendRegistry, MOCK_SCENARIOS_YAML};

/// 独立 LLM 实现的后端标识
const FOREIGN_LLM: &str = "foreign:llm/normal";
/// 独立物理实现的后端标识
const FOREIGN_PHYSICS: &str = "foreign:physics/physics_fail";
/// 独立向量实现的后端标识
const FOREIGN_VECTOR: &str = "foreign:vector/vector";
/// 独立图实现的后端标识
const FOREIGN_GRAPH: &str = "foreign:graph/graph";

// ---------------------------------------------------------------------------
// 独立实现（与 mock 无继承关系；返回与 mock 场景**相同的数据**）
// ---------------------------------------------------------------------------

/// 独立 LLM 实现
struct ForeignLlm;

impl LlmProvider for ForeignLlm {
    fn invoke(
        &self,
        _evidence_summary: &str,
        _timeout_ms: u64,
    ) -> Result<Vec<DslCandidate>, LlmError> {
        // 与 mock `normal` 场景的 `preset_hypotheses` **逐字段相同**
        Ok(vec![
            DslCandidate {
                id: "h1".to_string(),
                dsl: "STRUCTURE main { PART part_0 { role: trunk SEGMENT seg_0 JOINT hinge } }"
                    .to_string(),
                self_confidence: 0.9,
                is_primary: true,
            },
            DslCandidate {
                id: "h2".to_string(),
                dsl: "STRUCTURE alt { PART part_1 { role: appendage SEGMENT seg_1 JOINT ball } }"
                    .to_string(),
                self_confidence: 0.4,
                is_primary: false,
            },
        ])
    }

    fn name(&self) -> &'static str {
        "ForeignLlm"
    }
}

/// 独立物理实现
struct ForeignPhysics;

impl PhysicsProvider for ForeignPhysics {
    fn simulate(
        &self,
        _rig_hypothesis: &RigHypothesis,
        _motion_probes: &[MotionProbe],
        _timeout_ms: u64,
    ) -> Result<ValidationMetrics, PhysicsError> {
        // 与 mock `physics_fail` 场景的预置**逐字段相同**
        Ok(ValidationMetrics {
            penetration: true,
            stretching_score: 0.9,
            joint_instability_score: 0.1,
            overall_pass: false,
        })
    }

    fn name(&self) -> &'static str {
        "ForeignPhysics"
    }
}

/// 独立向量实现
struct ForeignVector;

impl VectorProvider for ForeignVector {
    fn query(&self, _vector: &[f32], top_k: usize) -> Vec<ScoredRef> {
        // 与 mock `vector` 场景的 `preset_candidates` **逐字段相同**
        vec![
            ScoredRef {
                reference: "ref-a".to_string(),
                score: 0.9,
            },
            ScoredRef {
                reference: "ref-b".to_string(),
                score: 0.3,
            },
        ]
        .into_iter()
        .take(top_k)
        .collect()
    }

    fn name(&self) -> &'static str {
        "ForeignVector"
    }
}

/// 独立图实现
struct ForeignGraph;

impl GraphProvider for ForeignGraph {
    fn match_pattern(&self, _query_subgraph: &SubgraphQuery) -> Vec<ScoredRef> {
        // 与 mock `graph` 场景的 `preset_matches` **逐字段相同**
        vec![ScoredRef {
            reference: "sub-1".to_string(),
            score: 0.8,
        }]
    }

    fn name(&self) -> &'static str {
        "ForeignGraph"
    }
}

// ---------------------------------------------------------------------------
// 夹具与装配
// ---------------------------------------------------------------------------

/// 测试资产路径（**不依赖当前工作目录**）
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// 注册表：mock 场景 ＋ 真实本地参考实现 ＋ 独立实现
fn registry() -> BackendRegistry {
    let mut registry = BackendRegistry::with_mock_scenarios(MOCK_SCENARIOS_YAML)
        .expect("mock scenarios must load");
    registry.register_local_reference_impls();
    registry.register_llm(FOREIGN_LLM, Box::new(ForeignLlm));
    registry.register_physics(FOREIGN_PHYSICS, Box::new(ForeignPhysics));
    registry.register_vector(FOREIGN_VECTOR, Box::new(ForeignVector));
    registry.register_graph(FOREIGN_GRAPH, Box::new(ForeignGraph));
    registry
}

/// 构造几何证据与结构分区图（检索集成点的输入）
fn sample_inputs() -> (GeometryEvidence, StructuralPartGraph) {
    let verts = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 1.0),
        Vec3::new(1.0, 1.0, 1.0),
        Vec3::new(0.0, 1.0, 1.0),
    ];
    let idx = [
        (0usize, 1usize, 2usize),
        (0, 2, 3),
        (4, 6, 5),
        (4, 7, 6),
        (0, 4, 5),
        (0, 5, 1),
        (1, 5, 6),
        (1, 6, 2),
        (2, 6, 7),
        (2, 7, 3),
        (3, 7, 4),
        (3, 4, 0),
    ];
    let triangles = idx
        .iter()
        .map(|(a, b, c)| Triangle::new(verts[*a], verts[*b], verts[*c]))
        .collect();
    let mesh = Mesh::new(verts.to_vec(), triangles).expect("cube mesh");
    let graph = uai_core::topology::build_topology_graph(&mesh, 1e-6).expect("topology graph");
    let parts = partition_graph(&graph, &PartitionConfig::default()).expect("partition");
    let mut agg = GeometryEvidenceAggregator::new();
    let evidence = agg.aggregate_overall(&mesh, &graph).expect("evidence");
    (evidence, parts)
}

// ---------------------------------------------------------------------------
// 调用方（**两轮之间只有配置不同，这些函数一行不改**）
// ---------------------------------------------------------------------------

/// **调用方：检索集成点**（`PatternRetriever::retrieve`）
fn retrieve_via_profile(
    profile: &ProviderProfile,
    registry: &BackendRegistry,
    evidence: &GeometryEvidence,
    parts: &StructuralPartGraph,
) -> Vec<SimilarPattern> {
    let providers =
        PipelineProviders::from_profile(profile, registry).expect("profile must resolve");
    let retriever = PatternRetriever::new(providers.vector, providers.graph, 10);
    retriever.retrieve(evidence, parts)
}

/// **调用方：LLM 集成点**
fn invoke_via_profile(
    profile: &ProviderProfile,
    registry: &BackendRegistry,
    summary: &str,
) -> Result<Vec<DslCandidate>, LlmError> {
    let providers =
        PipelineProviders::from_profile(profile, registry).expect("profile must resolve");
    let llm = providers.llm.expect("profile must bind the llm port");
    llm.invoke(summary, 1000)
}

/// **调用方：物理集成点**
fn simulate_via_profile(
    profile: &ProviderProfile,
    registry: &BackendRegistry,
    hypothesis: &RigHypothesis,
    probes: &[MotionProbe],
) -> Result<ValidationMetrics, PhysicsError> {
    let providers =
        PipelineProviders::from_profile(profile, registry).expect("profile must resolve");
    let physics = providers
        .physics
        .expect("profile must bind the physics port");
    physics.simulate(hypothesis, probes, 1000)
}

/// **调用方：整条流水线**
fn run_pipeline_via_profile(
    profile: &ProviderProfile,
    registry: &BackendRegistry,
    input: &MeshInput,
) -> uai_core::error::Result<PipelineOutput> {
    let providers =
        PipelineProviders::from_profile(profile, registry).expect("profile must resolve");
    run_pipeline_with(input, &PipelineConfig::default(), &providers)
}

// ---------------------------------------------------------------------------
// IT-026：Vector 端口 Mock ↔ Real-Local
// ---------------------------------------------------------------------------

/// IT-026：同一集成点、同一调用方，两轮只换配置 ⇒ 返回**结构一致**。
#[test]
fn it_026_vector_provider_swap_keeps_caller_unchanged() {
    let registry = registry();
    let (evidence, parts) = sample_inputs();

    let mock_profile = ProviderProfile {
        vector: Some("mock:vector/vector".to_string()),
        ..ProviderProfile::empty()
    };
    let local_profile = ProviderProfile {
        vector: Some("local:vector".to_string()),
        ..ProviderProfile::empty()
    };

    let mock_out = retrieve_via_profile(&mock_profile, &registry, &evidence, &parts);
    let local_out = retrieve_via_profile(&local_profile, &registry, &evidence, &parts);

    // 结构一致：**引用集合**相同（排序由各自实现决定，属 IT 规格允许的差异）
    assert_eq!(
        mock_out.len(),
        local_out.len(),
        "both backends must yield the same number of patterns"
    );
    let mut mock_refs: Vec<&str> = mock_out.iter().map(|p| p.pattern_ref.as_str()).collect();
    let mut local_refs: Vec<&str> = local_out.iter().map(|p| p.pattern_ref.as_str()).collect();
    mock_refs.sort_unstable();
    local_refs.sort_unstable();
    assert_eq!(
        mock_refs, local_refs,
        "pattern_ref sets must match across backends (structure, not values)"
    );
    for p in mock_out.iter().chain(local_out.iter()) {
        assert!(!p.pattern_ref.is_empty());
        assert!((0.0..=1.0).contains(&p.vector_similarity));
        assert!(p.graph_match_score.is_none());
        assert!(!p.source_instance_id.is_empty());
    }
    // 排序不变量在两侧各自成立
    for out in [&mock_out, &local_out] {
        for w in out.windows(2) {
            assert!(
                w[0].combined_score() >= w[1].combined_score(),
                "patterns must stay sorted by combined score"
            );
        }
    }

    // IT 规格允许的差异：**分数来源不同**（mock 预置 vs 真实 L2 计算）
    let mock_scores: Vec<f32> = mock_out.iter().map(|p| p.vector_similarity).collect();
    let local_scores: Vec<f32> = local_out.iter().map(|p| p.vector_similarity).collect();
    assert_ne!(
        mock_scores, local_scores,
        "the two backends must not be the same computation wearing different names"
    );
}

/// IT-026b：图端口 Mock ↔ Real-Local（向量侧固定，只切图后端）。
#[test]
fn it_026b_graph_provider_swap_keeps_caller_unchanged() {
    let registry = registry();
    let (evidence, parts) = sample_inputs();

    let mock_profile = ProviderProfile {
        vector: Some("mock:vector/vector".to_string()),
        graph: Some("mock:graph/graph".to_string()),
        ..ProviderProfile::empty()
    };
    let local_profile = ProviderProfile {
        vector: Some("mock:vector/vector".to_string()),
        graph: Some("local:graph".to_string()),
        ..ProviderProfile::empty()
    };

    let mock_out = retrieve_via_profile(&mock_profile, &registry, &evidence, &parts);
    let local_out = retrieve_via_profile(&local_profile, &registry, &evidence, &parts);

    // **向量来源**的引用在两侧都在（结构骨架一致）；
    // 图来源的引用**允许不同**（mock 预置 `sub-1`；local 真实遍历 `node:*` / `edge:*`）
    // —— IT-026 明确"仅配置切换"，不要求两侧内容相同。
    for expected in ["ref-a", "ref-b"] {
        assert!(
            mock_out.iter().any(|p| p.pattern_ref == expected),
            "vector-derived pattern {expected} must survive in the mock backend"
        );
        assert!(
            local_out.iter().any(|p| p.pattern_ref == expected),
            "vector-derived pattern {expected} must survive in the local backend"
        );
    }
    assert!(
        mock_out.iter().any(|p| p.pattern_ref == "sub-1"),
        "the mock graph backend must contribute its preset match"
    );
    assert!(
        local_out.iter().any(|p| p.pattern_ref.starts_with("node:")),
        "the local graph backend must contribute its real traversal results"
    );
    // 字段形状与分数区间在两侧一致
    for p in mock_out.iter().chain(local_out.iter()) {
        assert!((0.0..=1.0).contains(&p.vector_similarity));
        if let Some(score) = p.graph_match_score {
            assert!((0.0..=1.0).contains(&score));
        }
        assert!((0.0..=1.0).contains(&p.combined_score()));
    }
    for out in [&mock_out, &local_out] {
        for w in out.windows(2) {
            assert!(
                w[0].combined_score() >= w[1].combined_score(),
                "patterns must stay sorted by combined score"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// IT-037：LLM 端口 Mock ↔ 独立实现
// ---------------------------------------------------------------------------

/// IT-037：同一调用方、两轮后端 ⇒ 候选**结构一致**。
#[test]
fn it_037_llm_provider_swap_keeps_caller_unchanged() {
    let registry = registry();

    let mock_profile = ProviderProfile {
        llm: Some("mock:llm/normal".to_string()),
        ..ProviderProfile::empty()
    };
    let foreign_profile = ProviderProfile {
        llm: Some(FOREIGN_LLM.to_string()),
        ..ProviderProfile::empty()
    };

    let mock_out = invoke_via_profile(&mock_profile, &registry, "evidence").expect("mock llm");
    let foreign_out =
        invoke_via_profile(&foreign_profile, &registry, "evidence").expect("foreign llm");

    assert_eq!(mock_out.len(), foreign_out.len());
    assert!(
        !mock_out.is_empty(),
        "the normal scenario must yield candidates"
    );
    let mut primaries = 0;
    for c in mock_out.iter().chain(foreign_out.iter()) {
        assert!(!c.id.is_empty());
        assert!(!c.dsl.is_empty());
        assert!((0.0..=1.0).contains(&c.self_confidence));
        if c.is_primary {
            primaries += 1;
        }
    }
    assert_eq!(
        primaries, 2,
        "each backend must expose exactly one primary hypothesis (2 backends)"
    );
}

// ---------------------------------------------------------------------------
// IT-050：物理端口 Mock ↔ 独立实现
// ---------------------------------------------------------------------------

/// IT-050：同一调用方、两轮后端 ⇒ `ValidationMetrics` **结构一致**。
#[test]
fn it_050_physics_provider_swap_keeps_caller_unchanged() {
    let registry = registry();
    let hypothesis = RigHypothesis {
        id: "h1".to_string(),
        dsl: "STRUCTURE main { PART part_0 { role: trunk SEGMENT seg_0 JOINT hinge } }".to_string(),
    };
    let probes = [MotionProbe {
        name: "bend".to_string(),
        axis: [1.0, 0.0, 0.0],
        magnitude: 0.5,
    }];

    let mock_profile = ProviderProfile {
        physics: Some("mock:physics/physics_fail".to_string()),
        ..ProviderProfile::empty()
    };
    let foreign_profile = ProviderProfile {
        physics: Some(FOREIGN_PHYSICS.to_string()),
        ..ProviderProfile::empty()
    };

    let mock_metrics =
        simulate_via_profile(&mock_profile, &registry, &hypothesis, &probes).expect("mock physics");
    let foreign_metrics = simulate_via_profile(&foreign_profile, &registry, &hypothesis, &probes)
        .expect("foreign physics");

    assert_eq!(
        mock_metrics, foreign_metrics,
        "the report structure must be identical across backends"
    );
    assert!(!mock_metrics.overall_pass);
    assert!(mock_metrics.penetration);
}

// ---------------------------------------------------------------------------
// 核心不变性：整条流水线换后端 ⇒ 产物**逐字段相等**
// ---------------------------------------------------------------------------

/// EXIT-008 核心断言：四个端口**全部**换成独立实现（数据相同、实现不同）后，
/// 整条流水线的产物与走 mock **逐字段相等**。
///
/// 这直接证明"核心模块代码不依赖任何具体 Provider 实现"——
/// 若核心里写死了 mock 的类型或行为，本断言不可能成立。
///
/// **唯一的例外是溯源字段** `ValidationReport.provider`：它记录的是
/// **执行验证的实现名**（`physics.name()`），换实现必然不同 ——
/// 那正是溯源该有的行为，不是结构差异。故本用例把它**单独断言**
/// （两次的实现名确实不同 ⇒ 切换真的生效了），再把它归一化后比较其余全部字段。
#[test]
fn it_exit_008_pipeline_output_is_identical_under_full_backend_swap() {
    let registry = registry();
    let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");

    let mock_profile = ProviderProfile {
        llm: Some("mock:llm/normal".to_string()),
        physics: Some("mock:physics/physics_fail".to_string()),
        vector: Some("mock:vector/vector".to_string()),
        graph: Some("mock:graph/graph".to_string()),
    };
    let foreign_profile = ProviderProfile {
        llm: Some(FOREIGN_LLM.to_string()),
        physics: Some(FOREIGN_PHYSICS.to_string()),
        vector: Some(FOREIGN_VECTOR.to_string()),
        graph: Some(FOREIGN_GRAPH.to_string()),
    };

    let mut mock_out =
        run_pipeline_via_profile(&mock_profile, &registry, &input).expect("mock pipeline");
    let mut foreign_out =
        run_pipeline_via_profile(&foreign_profile, &registry, &input).expect("foreign pipeline");

    // ① 切换**真的生效了**：溯源字段记录的是两个不同实现的名字
    // 候选循环（EXIT-004）后，验证报告是**逐候选**的：
    // 两侧候选数相同 ⇒ 报告数也必须相同（否则两轮走的是不同的候选路径）
    assert_eq!(mock_out.validations.len(), mock_out.hypotheses.len());
    assert_eq!(foreign_out.validations.len(), foreign_out.hypotheses.len());
    assert_eq!(mock_out.validations[0].provider, "MockPhysicsProvider");
    assert_eq!(foreign_out.validations[0].provider, "ForeignPhysics");

    // ② 归一化溯源字段后，其余**全部**产物逐字段相等
    for report in mock_out
        .validations
        .iter_mut()
        .chain(foreign_out.validations.iter_mut())
    {
        report.provider = "<provider>".to_string();
    }
    assert_eq!(
        mock_out, foreign_out,
        "the whole pipeline output must be identical after swapping every backend"
    );

    // 产物非空（否则"两个都空"会让相等断言变成假绿）
    assert!(mock_out.skeleton.joint_count() > 0);
    assert!(!mock_out.hypotheses.is_empty());
    assert!(mock_out.compiled.is_some());
    assert_eq!(mock_out.stage_timeline.len(), 10);
}

// ---------------------------------------------------------------------------
// 错误路径与装配语义
// ---------------------------------------------------------------------------

/// 未注册的后端标识 ⇒ `UAI-E-3001 ProviderNotFound`，
/// **不得**静默退化成"该端口未配置"（那会让配置错误伪装成降级路径）。
#[test]
fn it_exit_008_unregistered_backend_is_reported_not_silently_skipped() {
    let registry = registry();
    let profile = ProviderProfile {
        vector: Some("mock:vector/does-not-exist".to_string()),
        ..ProviderProfile::empty()
    };
    let err = PipelineProviders::from_profile(&profile, &registry)
        .expect_err("an unregistered backend must not resolve");
    assert_eq!(err.code(), "UAI-E-3001");
    assert_eq!(
        err.category(),
        uai_core::error::ErrorCategory::Provider,
        "a config error must not be filed under the provider category as a runtime failure"
    );
}

/// 空配置档 ⇒ 四端口全不装配，与 [`PipelineProviders::empty`] 等价。
#[test]
fn it_exit_008_empty_profile_equals_no_providers() {
    let registry = registry();
    let profile = ProviderProfile::empty();
    assert!(profile.is_empty());
    let providers = PipelineProviders::from_profile(&profile, &registry).expect("empty resolves");
    assert!(providers.llm.is_none());
    assert!(providers.physics.is_none());
    assert!(providers.vector.is_none());
    assert!(providers.graph.is_none());
}

/// 后端标识注册在**错误端口**下 ⇒ 查不到 ⇒ `UAI-E-3001`（不得悄悄生效）。
#[test]
fn it_exit_008_backend_registered_under_another_port_is_not_reachable() {
    let registry = registry();
    // `mock:vector/vector` 注册在**向量**端口；拿它去问图端口必须失败。
    // 用 `match` 而非 `expect_err`：Ok 侧是 `&dyn GraphProvider`（无 `Debug`）。
    let Err(err) = uai_core::providers::ProviderRegistry::graph(&registry, "mock:vector/vector")
    else {
        panic!("a vector backend must not answer the graph port");
    };
    assert_eq!(err.code(), "UAI-E-3001");
}
