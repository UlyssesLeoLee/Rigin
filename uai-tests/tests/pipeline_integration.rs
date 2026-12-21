//! # 跨 crate 集成测试：自动绑定主流程（`UAI-BD-FUNC-001~011`）
//!
//! 用 `uai-core`（域层）+ `uai-mock-providers`（基础设施层）验证
//! **完整自动绑定流水线**的端到端行为：
//!
//! ```text
//! Ingestion → 拓扑 → 证据 → 分区 → 检索 → 假设 → DSL 编译 → 骨架 → 物理 → 置信度
//! ```
//!
//! 关键断言不是"跑通"，而是**行为正确**：
//! - LLM 路径：mock 返回可解析 DSL → 走 LLM 假设路径；
//! - 降级路径：mock 返回不可解析 DSL → 回退规则驱动假设，并打降级标志；
//! - 物理不可用 → 报告表达"**跳过**"而不是"失败"；
//! - 确定性：两次独立运行结果完全一致。

use std::path::{Path, PathBuf};

use uai_core::evidence::SCHEMA_VERSION;
use uai_core::pipeline::{run_pipeline, run_pipeline_with, PipelineConfig, PipelineProviders};
use uai_core::rig_types::DegradedMode;
use uai_core::MeshInput;
use uai_mock_providers::{
    MockGraphStore, MockLlmProvider, MockPhysicsProvider, MockVectorStore, MOCK_SCENARIOS_YAML,
};

/// 测试资产路径（**不依赖当前工作目录**）
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn cube_input() -> MeshInput {
    MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present")
}

/// 全链路（LLM + 物理 + 检索全开）必须产出**真实骨架**。
#[test]
fn test_full_pipeline_with_mock_providers_produces_skeleton() {
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("scenario");
    let physics =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_fail").expect("scenario");
    let vector = MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("scenario");
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("scenario");

    let providers = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        vector: Some(&vector),
        graph: Some(&graph),
    };
    let out = run_pipeline_with(&cube_input(), &PipelineConfig::default(), &providers)
        .expect("pipeline must succeed");

    // 骨架必须有内容
    assert!(out.skeleton.joint_count() > 0, "skeleton must have joints");
    assert!(out.skeleton.total_dof() > 0, "skeleton must carry DOF");
    // 结构分区必须非空
    assert!(!out.part_graph.regions.is_empty());
    // 物理验证报告必须存在
    assert_eq!(out.validations.len(), 1);
    assert!(!out.validations[0].validation_skipped);
    // 置信度必须落在 [0, 1]
    assert!((0.0..=1.0).contains(&out.confidence.confidence));
}

/// LLM 返回**不可解析** DSL 时必须降级为规则驱动假设，并打 `LlmDegraded` 标志。
#[test]
fn test_pipeline_degrades_when_llm_returns_unparsable_dsl() {
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "unparsable").expect("scenario");
    let providers = PipelineProviders {
        llm: Some(&llm),
        ..PipelineProviders::default()
    };
    let out = run_pipeline_with(&cube_input(), &PipelineConfig::default(), &providers)
        .expect("pipeline must not fail");

    assert!(
        out.hypotheses
            .iter()
            .any(|h| h.origin == uai_core::hypothesis::HypothesisOrigin::RuleFallback),
        "must fall back to rule-driven hypothesis"
    );
    assert!(out.degraded_modes.contains(&DegradedMode::LlmDegraded));
}

/// 物理引擎不可用时，报告必须表达"**跳过**"（`overall_pass = None`），而不是"失败"。
#[test]
fn test_pipeline_marks_physics_skipped_when_provider_missing() {
    let providers = PipelineProviders::default();
    let out = run_pipeline_with(&cube_input(), &PipelineConfig::default(), &providers)
        .expect("pipeline must succeed");
    assert!(out.degraded_modes.contains(&DegradedMode::PhysicsSkipped));
    assert!(out.validations[0].validation_skipped);
    assert_eq!(
        out.validations[0].overall_pass, None,
        "skipped validation must not report a pass/fail verdict"
    );
}

/// 确定性：两次独立运行结果**完全一致**。
#[test]
fn test_pipeline_is_deterministic_across_runs() {
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("scenario");
    let providers = PipelineProviders {
        llm: Some(&llm),
        ..PipelineProviders::default()
    };
    let cfg = PipelineConfig::default();
    let a = run_pipeline_with(&cube_input(), &cfg, &providers).expect("first run");
    let b = run_pipeline_with(&cube_input(), &cfg, &providers).expect("second run");
    assert_eq!(a, b, "pipeline must be deterministic");
}

/// 检索阶段接上 mock 后必须产出候选（向量 + 图两阶段）。
#[test]
fn test_pipeline_retrieval_produces_candidates() {
    let vector = MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("scenario");
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("scenario");
    let providers = PipelineProviders {
        vector: Some(&vector),
        graph: Some(&graph),
        ..PipelineProviders::default()
    };
    let out = run_pipeline_with(&cube_input(), &PipelineConfig::default(), &providers)
        .expect("pipeline must succeed");
    assert!(
        !out.similar_patterns.is_empty(),
        "retrieval must produce candidates when providers are configured"
    );
}

/// UAI-UT-CASE-214: `run_pipeline` 端到端产出合法骨架 (happy-path)
///
/// **本用例原为"断言 stub 返回 `UAI-E-1002`"** —— 那时 `run_pipeline` 还是
/// 未实现的桩函数。断言固化的是一个**已消失**的实现, 于是被翻转而不是删除:
/// 让测试替"未实现"背书, 等于把"没做出来"读成"做出来了"。
///
/// 断言分三层, 由弱到强:
/// 1. `run_pipeline` 返回 `Ok(RigOutput)`, 且摘要自洽 (关节数 > 0、置信度落在
///    `[0, 1]`、`skeleton_id` 是内容寻址的非零值);
/// 2. `run_pipeline_with` 的**完整产物**内部不变式 (DSL 编译成功、假设非空、
///    结构分区非空、摘要与完整产物的关节数一致、证据 schema 版本与库常量一致、
///    阶段轨迹覆盖模块 1-10);
/// 3. **D-43 确定性**: 同输入两次运行必须**逐字节相同**。这是比任何单字段
///    数值断言都强的性质 —— 只要管线里混进 wall-clock、无种子 RNG 或
///    `HashMap` 迭代顺序, 立刻失败。
#[test]
fn case_214_run_pipeline_produces_valid_rig_output() {
    let input = cube_input();
    let config = PipelineConfig::default();
    assert_eq!(
        config.seed, 0xDEAD_BEEF,
        "PipelineConfig::default() seed is a documented contract (D-26)"
    );

    // (1) 摘要入口: `run_pipeline` 必须成功, 且统计量与产物事实一致
    let summary = run_pipeline(&input, &config).expect("run_pipeline must succeed on cube.obj");
    assert_ne!(
        summary.skeleton_id, 0,
        "skeleton_id must be a real content hash, not a placeholder"
    );
    assert!(
        summary.joint_count > 0,
        "a real rig must carry joints, got {}",
        summary.joint_count
    );
    assert!(
        (0.0..=1.0).contains(&summary.confidence),
        "confidence must land in [0, 1], got {}",
        summary.confidence
    );

    // (2) 完整产物: 内部不变式 + 版本号契约
    let output = run_pipeline_with(&input, &config, &PipelineProviders::default())
        .expect("run_pipeline_with must succeed on cube.obj");
    assert!(output.compiled.is_some(), "DSL must compile");
    assert!(
        !output.hypotheses.is_empty(),
        "the pipeline must emit at least one hypothesis"
    );
    assert!(
        !output.part_graph.regions.is_empty(),
        "the pipeline must emit at least one structural region"
    );
    assert_eq!(
        output.skeleton.joint_count(),
        usize::try_from(summary.joint_count).expect("joint count fits in usize"),
        "skeleton and summary must agree on the joint count"
    );
    assert_eq!(
        output.evidence.schema_version(),
        SCHEMA_VERSION,
        "evidence schema_version must match the lib constant"
    );
    let stage_ids: Vec<u32> = output.stage_timeline.iter().map(|s| s.stage_id).collect();
    assert_eq!(
        stage_ids,
        (1..=10).collect::<Vec<u32>>(),
        "stage timeline must cover modules 1-10 in order, got {stage_ids:?}"
    );

    // (3) D-43: 同输入必须逐字节可复现。
    // `PipelineOutput` derive 了 `PartialEq`, 故整份产物直接比较 —— 这比逐字段
    // 断言都强: 只要管线里混进壁钟时间、无种子 RNG、或 BTreeMap 以外的
    // 迭代顺序, 整个比较立刻失败, 不需要为每种新污染单独补断言。
    let again = run_pipeline_with(&input, &config, &PipelineProviders::default())
        .expect("second run must also succeed");
    assert_eq!(
        output, again,
        "D-43: two runs on identical input must produce an identical pipeline output"
    );
    assert_eq!(
        serde_json::to_string(&output).expect("serialize"),
        serde_json::to_string(&again).expect("serialize"),
        "D-43: serialised output must be byte-identical across runs"
    );
}
