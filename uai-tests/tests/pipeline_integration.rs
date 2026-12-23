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
use std::time::Instant;

use uai_core::api::{AssetType, RunState, RunStore, StatusRequest, SubmitRequest};
use uai_core::evidence::SCHEMA_VERSION;
use uai_core::pipeline::{run_pipeline, run_pipeline_with, PipelineConfig, PipelineProviders};
use uai_core::rig_types::DegradedMode;
use uai_core::MeshInput;
use uai_core::PipelineOutput;
use uai_core::UaiError;
use uai_mock_providers::{
    MockGraphStore, MockLlmProvider, MockPhysicsProvider, MockVectorStore, MOCK_SCENARIOS_YAML,
};

/// 夹具根目录（**不依赖当前工作目录**）
fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("fixtures")
}

/// 测试资产路径（**不依赖当前工作目录**）
fn fixture(name: &str) -> PathBuf {
    fixture_root().join(name)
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
    //
    // 候选循环（EXIT-004）后，验证报告是**逐候选**的（不是只有主假设那一条）——
    // 物理否决必须逐条留痕，才谈得上「该候选被降级」。
    assert_eq!(
        out.validations.len(),
        out.hypotheses.len(),
        "every candidate must carry its own validation report"
    );
    assert!(
        out.validations.iter().all(|r| !r.validation_skipped),
        "physics must have run for every candidate"
    );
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

// ============================================================
// EXIT-001 / EXIT-003：全夹具扫描 ＋ LLM 超时降级
// ============================================================

/// 递归收集夹具目录下**全部** `.obj`（**排序 ⇒ 遍历顺序确定**）
fn collect_obj_fixtures() -> Vec<PathBuf> {
    let mut out = Vec::new();
    collect_obj_fixtures_under(&fixture_root(), &mut out);
    out.sort();
    out
}

/// 递归收集单个目录下的 `.obj`
fn collect_obj_fixtures_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir).expect("fixture dir must be readable");
    for entry in entries {
        let path = entry.expect("fixture entry must be readable").path();
        if path.is_dir() {
            collect_obj_fixtures_under(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("obj") {
            out.push(path);
        }
    }
}

/// 刻意构造的**退化夹具**（EXIT-001 的退化子集）
///
/// 依据（各自头部注释 ＋ 规格用例登记）：
/// - `degenerate.obj`：零面积三角形 ＋ 重合顶点（头部注明 exercises `Mesh::validate()` warning paths）
/// - `edge_cases/open_mesh.obj`：开放网格、存在边界（UAI-UT-CASE-028）
/// - `edge_cases/two_disconnected_components.obj`：两个互不连通组件（UAI-UT-CASE-024）
const DEGENERATE_FIXTURES: [&str; 3] = [
    "degenerate.obj",
    "edge_cases/open_mesh.obj",
    "edge_cases/two_disconnected_components.obj",
];

/// 退化夹具的**结构化结局**断言：`Ok` ⇒ 阶段轨迹完整；`Err` ⇒ 带错误码
///
/// 刻意**不**断言"产出非空"：退化夹具若被实现合理地拒绝（结构化错误），
/// 本用例仍必须绿；而"绝不 panic、绝不挂起"是它任何时候都必须满足的。
fn assert_structured_outcome(name: &str, outcome: Result<PipelineOutput, UaiError>) {
    match outcome {
        Ok(out) => assert_eq!(out.stage_timeline.len(), 10, "{name}: stage count"),
        Err(err) => assert!(!err.code().is_empty(), "{name}: error must carry a code"),
    }
}

/// EXIT-001：端到端链路对**全部内置测试资产**产出非空结果，不崩溃、不挂起
///
/// **表驱动**：递归收集 `tests/fixtures/` 下的每一个 `.obj`，逐个跑**完整 mock 链路**
/// （LLM ＋ 物理 ＋ 向量 ＋ 图四端口全开），断言产出非空。
///
/// **口径复用**：本文件既有用例对"产出非空"的口径是
/// 「骨架有关节且带 DOF ＋ 结构分区非空」（见本文件
/// `test_full_pipeline_with_mock_providers_produces_skeleton`），
/// 这里**原样复用**，不为通过而放宽。
///
/// **不挂起**：本用例只用 `normal` 场景 —— mock 侧唯一的阻塞点是 `mode: timeout`
/// （`uai-mock-providers/src/llm.rs:54-58`），本用例不触发它；
/// 核心链路自身无无界循环（分区队列 FIFO ＋ 深度上限、关节父链步数上限），
/// 因此链路必然终止。
#[test]
fn test_pipeline_succeeds_on_every_builtin_fixture() {
    let fixtures = collect_obj_fixtures();
    let found = fixtures.len();
    assert!(found >= 18, "must find every builtin .obj, found {found}");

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
    let cfg = PipelineConfig::default();

    for path in &fixtures {
        let label = path.display().to_string();
        let input = MeshInput::from_file(path).unwrap_or_else(|e| panic!("{label}: {e}"));
        let result = run_pipeline_with(&input, &cfg, &providers);
        let out = result.unwrap_or_else(|e| panic!("{label}: {e}"));

        // 产出非空（口径与本文件既有用例一致）
        assert!(out.skeleton.joint_count() > 0, "{label}: no joints");
        assert!(out.skeleton.total_dof() > 0, "{label}: no DOF");
        assert!(!out.part_graph.regions.is_empty(), "{label}: no regions");
        assert!(!out.hypotheses.is_empty(), "{label}: no hypotheses");
        assert!(out.compiled.is_some(), "{label}: not compiled");
        assert_eq!(
            out.validations.len(),
            out.hypotheses.len(),
            "{label}: every candidate must carry its own validation report"
        );
        assert!(
            out.validations.iter().all(|r| !r.validation_skipped),
            "{label}: physics skipped"
        );
        assert_eq!(out.stage_timeline.len(), 10, "{label}: stage count");
        let confidence = out.confidence.confidence;
        assert!((0.0..=1.0).contains(&confidence), "{label}: confidence");
    }
}

/// EXIT-001（退化子集）：刻意构造的退化夹具必须**不崩**，
/// 并返回**结构化结果或结构化错误**
///
/// **断言口径刻意弱于** `test_pipeline_succeeds_on_every_builtin_fixture`：
/// 这里只钉「不 panic ＋ 结果可追溯」，**不钉「产出非空」**——
/// 退化夹具若被实现合理地拒绝（返回结构化错误），本用例仍必须绿；
/// 而"绝不 panic、绝不挂起"是它任何时候都必须满足的。
///
/// 覆盖**两条路径**：① 全开（LLM ＋ 物理 ＋ 检索）；② 全关（无 Provider ⇒ 规则兜底）。
#[test]
fn test_pipeline_reports_degenerate_fixtures_without_panicking() {
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("scenario");
    let physics =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_fail").expect("scenario");
    let vector = MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("scenario");
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("scenario");
    let full = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        vector: Some(&vector),
        graph: Some(&graph),
    };
    let degraded = PipelineProviders::default();
    let cfg = PipelineConfig::default();

    for name in DEGENERATE_FIXTURES {
        let path = fixture(name);
        let input = MeshInput::from_file(path).unwrap_or_else(|e| panic!("{name}: {e}"));
        // 全开链路
        assert_structured_outcome(name, run_pipeline_with(&input, &cfg, &full));
        // 全关链路（规则兜底降级路径）
        assert_structured_outcome(name, run_pipeline_with(&input, &cfg, &degraded));
    }
}

/// EXIT-003：Mock LLM **超时**（**不是** DSL 解析失败）时，链路进入**降级路径**而非崩溃，
/// `degraded_mode_flags` 如实记录 `LlmDegraded`
///
/// **失败注入方式**：mock 的 `timeout` 场景（`mock_scenarios.yaml` 的
/// `scenarios.timeout.mode = timeout`）。该场景在 `uai-mock-providers/src/llm.rs:54-58`
/// **真实阻塞 `timeout_ms` 之后**返回 `LlmError::Timeout` —— 不是测试里 `sleep` 造出来的假超时。
/// 本用例用「实测耗时 ≥ 配置超时」把"确实走了超时分支"钉死。
#[test]
fn test_pipeline_degrades_when_llm_times_out() {
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "timeout").expect("scenario");
    let providers = PipelineProviders {
        llm: Some(&llm),
        ..PipelineProviders::default()
    };
    // 缩短超时（缺省 1000ms，见 `uai-core/src/pipeline.rs`），避免整条 CI 链多等 1 秒
    let cfg = PipelineConfig {
        llm_timeout_ms: 60,
        ..PipelineConfig::default()
    };

    let started = Instant::now();
    let result = run_pipeline_with(&cube_input(), &cfg, &providers);
    let out = result.expect("a timed-out LLM must degrade, not fail the pipeline");
    let elapsed = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);

    // ① 确实走了超时分支：mock 阻塞满 `llm_timeout_ms` 才返回 Timeout
    assert!(elapsed >= cfg.llm_timeout_ms, "mock blocked {elapsed}ms");
    // ② 走的是**规则兜底**假设，而不是 LLM 假设
    assert!(
        out.hypotheses
            .iter()
            .any(|h| h.origin == uai_core::hypothesis::HypothesisOrigin::RuleFallback),
        "a timed-out LLM must fall back to a rule-driven hypothesis"
    );
    // ③ 降级标志必须被记录
    let modes = &out.degraded_modes;
    assert!(modes.contains(&DegradedMode::LlmDegraded), "{modes:?}");
    // ④ 降级 ≠ 失败，但也不等于"没做出来"：产出仍非空
    //
    // **注意（`UAI-Logic-Design` §4.5 的度数下限）**：立方体的角点价数为 3，
    // 而 §4.5 的 `min_degree = 4` 预设的是**骨架图**（degree = 分支数）。
    // 本实现按图自适应（`uai_core::joint::min_joint_degree`）：立方体的中位
    // 价数为 3 ⇒ 下限取 3 ⇒ 8 个角点（折角 90°）**仍**是关节候选，
    // 规则兜底路径照常产出带关节的骨架。
    assert!(!out.part_graph.regions.is_empty(), "degraded: no regions");
    assert!(out.compiled.is_some(), "degraded: not compiled");

    // ⑤ API 契约层（EXIT-003 点名的 `degraded_mode_flags`）：整链路
    //    `submit → status` 必须把降级标志以**字符串形态**如实返回，
    //    且 run 状态必须是 `Completed`（**不是** `Failed`）。
    let base = std::env::temp_dir().join("uai-tests-pipeline");
    let root = base.join("llm-timeout");
    let _ = std::fs::remove_dir_all(&root);
    let mut store = RunStore::open(&root).expect("store must open");
    let request = SubmitRequest {
        asset_content_ref: fixture("cube.obj").display().to_string(),
        asset_type: Some(AssetType::StaticMesh),
        processing_options: None,
    };
    let submitted = store
        .submit(&request, &providers)
        .expect("submit must work");
    let query = StatusRequest {
        run_id: submitted.run_id,
    };
    let response = store.status(&query).expect("status must resolve the run");
    let run_state = response.status;
    assert_eq!(run_state, RunState::Completed, "run must be Completed");
    let llm_flag = DegradedMode::LlmDegraded.as_str();
    let api_modes = &response.degraded_mode_flags;
    assert!(api_modes.iter().any(|f| f.as_str() == llm_flag));
    let run_modes = &response.processing_run.degraded_mode_flags;
    assert!(run_modes.iter().any(|f| f.as_str() == llm_flag));
}

/// 降级路径在**有关节候选**的资产上仍产出带关节的骨架
///
/// 与 `test_pipeline_degrades_when_llm_times_out` 互补：那条用例断言降级
/// 路径的**标志与产物非空**，本条断言**关节没有随降级一起丢掉**。
///
/// 资产选**立方体**：它的 8 个角点是折角 90° 的锐边 ⇒ 关节候选
/// （`uai_core::joint::CREASE_FLOOR_ANGLE`）。
/// 注意**不能**用哑铃形：`tests/fixtures/edge_cases/dumbbell.obj` 的细颈
/// 是**光滑**的（实测最大折角 49.6° < 60° 门槛）⇒ 它**本就没有**关节候选
/// —— 那正是 `UAI-POC-EXIT-002` 的反例语义（见 `exit_002_counterexample.rs`）。
#[test]
fn test_pipeline_degrades_but_keeps_joints_on_joint_bearing_asset() {
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "timeout").expect("scenario");
    let providers = PipelineProviders {
        llm: Some(&llm),
        ..PipelineProviders::default()
    };
    let cfg = PipelineConfig {
        llm_timeout_ms: 60,
        ..PipelineConfig::default()
    };
    let input = MeshInput::from_file(fixture("cube.obj")).expect("fixture must load");
    let out = run_pipeline_with(&input, &cfg, &providers).expect("pipeline must degrade, not fail");

    assert!(
        out.hypotheses
            .iter()
            .any(|h| h.origin == uai_core::hypothesis::HypothesisOrigin::RuleFallback),
        "a timed-out LLM must fall back to a rule-driven hypothesis"
    );
    assert!(out.skeleton.joint_count() > 0, "degraded: no joints");
    assert!(out.skeleton.total_dof() > 0, "degraded: no DOF");
    assert!(out.compiled.is_some(), "degraded: not compiled");
}

// ============================================================
// EXIT-004：Mock Physics「验证失败」⇒ 假设置信度相应降低
// ============================================================

/// EXIT-004：Mock Physics 返回「验证失败」时，能观察到假设置信度**相应降低**
///
/// 仓库内的操作性口径（`UAI-MOCK-001` §C.4）：
/// 「`preset_overall_pass=false` 场景下**对应假设 rank 靠后**」。
///
/// 本用例走**纯 mock 资产**这条路径：
/// 同一组 LLM 候选（`normal` 场景）＋ 物理「通过」（`physics_pass`）
/// vs 物理「失败」（`physics_fail`）⇒ 只允许物理结果这一个变量不同。
///
/// **有牙齿**：若把「物理否决 ⇒ 置信度折扣」这一环去掉，
/// 两次运行的假设置信度会**完全相等** ⇒ 本断言立刻失败。
#[test]
fn test_exit_004_mock_physics_failure_lowers_hypothesis_confidence() {
    let cfg = PipelineConfig::default();

    // 对照组：物理**通过**
    let llm_pass = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("scenario");
    let physics_pass =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_pass").expect("scenario");
    let passed = run_pipeline_with(
        &cube_input(),
        &cfg,
        &PipelineProviders {
            llm: Some(&llm_pass),
            physics: Some(&physics_pass),
            ..PipelineProviders::default()
        },
    )
    .expect("pipeline must succeed with a passing physics backend");

    // 实验组：物理**失败**
    let llm_fail = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("scenario");
    let physics_fail =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_fail").expect("scenario");
    let rejected = run_pipeline_with(
        &cube_input(),
        &cfg,
        &PipelineProviders {
            llm: Some(&llm_fail),
            physics: Some(&physics_fail),
            ..PipelineProviders::default()
        },
    )
    .expect("a physics rejection must not fail the pipeline");

    // ① 被否决的假设置信度**更低**
    let rejected_h1 = rejected
        .hypotheses
        .iter()
        .find(|h| h.id == "h1")
        .expect("h1 must survive");
    let passed_h1 = passed
        .hypotheses
        .iter()
        .find(|h| h.id == "h1")
        .expect("h1 must survive");
    assert!(
        rejected_h1.confidence < passed_h1.confidence,
        "the rejected hypothesis must lose confidence: rejected={} passed={}",
        rejected_h1.confidence,
        passed_h1.confidence
    );

    // ② 最终置信度**更低**
    assert!(
        rejected.confidence.confidence < passed.confidence.confidence,
        "the final confidence must drop: rejected={} passed={}",
        rejected.confidence.confidence,
        passed.confidence.confidence
    );

    // ③ 否决事实**留痕**：逐候选的验证报告都是「失败」，不是「跳过」
    assert!(
        rejected
            .validations
            .iter()
            .all(|r| r.overall_pass == Some(false)),
        "every validated candidate must be recorded as rejected: {:?}",
        rejected.validations
    );
    assert!(
        rejected
            .warnings
            .iter()
            .any(|w| w.contains("has not passed physical validation")),
        "the rig that failed physics must say so: {:?}",
        rejected.warnings
    );

    // ④ 通过组不得带任何否决痕迹（对照组的自洽）
    assert!(
        passed
            .validations
            .iter()
            .all(|r| r.overall_pass == Some(true)),
        "the passing backend must not be recorded as a rejection: {:?}",
        passed.validations
    );
}
