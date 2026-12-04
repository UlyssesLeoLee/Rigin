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

use uai_core::pipeline::{run_pipeline_with, PipelineConfig, PipelineProviders};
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
