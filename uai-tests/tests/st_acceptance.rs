//! # ST 验收执行器（`UAI-ST-001` §7 `AC-01~08`）
//!
//! 系统测试（ST）与单元 / 集成测试的分工（`UAI-ST-001` §10.1）：
//!
//! | 维度 | UT / IT | ST（本文件） |
//! |---|---|---|
//! | 测试对象 | 模块内部函数 / 模块间接口 | **端到端业务场景 + 验收标准** |
//! | 覆盖对象 | `CASE-xxx` | **`AC-01~08`（`UAI-REQ-§37`）** |
//! | 命名约定 | `test_*` | **`st_<scenario>_<variant>_<expected>`**（§5.5） |
//! | 场景编号 | — | **`ST-AC-01~08`**（§14.1 追踪表） |
//!
//! ## 执行入口
//!
//! `UAI-ST-001` §10.2 允许「`cargo test --test system` 或独立二进制」两种入口。
//! 本文件取前者（`uai-tests` crate 内的集成测试 ⇒ CI 的 `test` job 自动覆盖，
//! 无需新增 job）。**为什么不用 CLI 子进程**（§10.1 的「CLI 子进程」口径）：
//!
//! - `uai-cli` **只依赖 `uai-core`**（`uai-cli/Cargo.toml:19`，
//!   规格依据 `UAI-API-Reference:67`）⇒ CLI 路径**不装配任何 Provider**
//!   （`uai-cli/src/main.rs:303` / `:529` / `:696` 全部传
//!   `PipelineProviders::default()`）⇒ 物理端口缺失、`overall_pass = None`，
//!   `AC-04` 的「通过率」在 CLI 路径上**不可度量**；
//! - `uai-cli` 的 `batch-submit` 用 `std::fs::read_dir`（**不递归**，
//!   `uai-cli/src/main.rs:676`）⇒ 扫不到 `edge_cases/` 与 `counterexamples/`。
//!
//! ⇒ 本执行器在 **Rust 层**直接注入 `uai-mock-providers` 的四端口 Mock，
//! 复用 `pipeline_integration.rs` 的既有范式。**该偏离已如实登记**
//! （见 `docs/14-gemarc-5d-atlas-v10.0/ADVERSARIAL_AUDIT.md` 第 28 轮章节）。
//!
//! **唯一的例外 —— CLI 子进程（`ST-AC-05`）**：上述「不装 Provider」的理由只对
//! **跑流水线**的路径成立；而「查询修正记录」**不需要任何 Provider** ⇒
//! `ST-AC-05` 会**真的调用** `uai-cli corrections` 子命令，断言 `AC-05` 的
//! 「可查询」在**产品 CLI** 上成立（此前只在进程内 API 上成立 ⇒ 已登记为 **B-54**）。
//! 二进制定位见 [`uai_cli_binary`]（不依赖 CWD / PATH）。
//! ⚠️ `cargo test -p uai-tests --test st_acceptance` **不会**构建 `uai-cli` 的
//! 二进制 ⇒ 须先 `cargo build -p uai-cli`
//! （`scripts/run_st_acceptance.ps1` 已内置该步骤；CI 的 `system-test` job 同）。
//!
//! ## 断言纪律（**不硬造通过**）
//!
//! 每条 AC 的**可判定部分**写成本文件中的断言；**不可判定部分**
//! （受当前实现或规格缺口限制）**逐条登记为 BACKLOG 条目**，
//! 并在本文件的用例文档注释中写明「本用例**不**覆盖什么」。
//! 典型例子：`AC-04` 的「≥ 60% 通过率」在 Mock 的**场景级**预置下
//! 与资产无关 ⇒ 本文件只断言「场景预置 ⇒ 结论」这一**函数化**事实，
//! **不**宣称 `AC-04` 的主判据已闭合。
//!
//! ## 报告产出（`UAI-ST-001` §13）
//!
//! 每个用例把自己的判定、耗时与度量写成一个 JSON 分片
//! `reports/st/<场景编号>.json`；聚合由 `scripts/run_st_acceptance.ps1`
//! 完成（§13 的 `st_runner.py --report` 在本机**不可复跑** —— 本机无 Python）。
//! 报告目录由环境变量 `UAI_ST_REPORT_DIR` 覆盖（默认：仓库根 `reports/st`）。

use std::path::{Path, PathBuf};
use std::time::Instant;

use uai_core::api::{AssetType, CorrectRequest, RunState, RunStore, StatusRequest, SubmitRequest};
use uai_core::hypothesis::HypothesisOrigin;
use uai_core::pipeline::{run_pipeline_with, PipelineConfig, PipelineProviders};
use uai_core::MeshInput;
use uai_mock_providers::{
    MockGraphStore, MockLlmProvider, MockPhysicsProvider, MockVectorStore, MOCK_SCENARIOS_YAML,
};

// ============================================================
// 公共设施
// ============================================================

/// 定位同 target 目录下的 `uai-cli` 可执行文件
///
/// `cargo test` 把测试可执行文件放在 `<target>/<profile>/deps/`，而 `uai-cli`
/// 的二进制在 `<target>/<profile>/` ⇒ 从 `current_exe()` 上溯两级即可定位 ——
/// **不依赖 CWD、不依赖 PATH、不依赖环境变量**（§5.6 的隔离要求）。
///
/// ⚠️ `cargo test -p uai-tests --test st_acceptance` **不会**构建另一个包的
/// 二进制 ⇒ 调用方须先 `cargo build -p uai-cli`
/// （`scripts/run_st_acceptance.ps1` 已内置该步骤；CI 的 `system-test` job 同）。
fn uai_cli_binary() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let profile_dir = exe.parent()?.parent()?;
    let name = if cfg!(windows) {
        "uai-cli.exe"
    } else {
        "uai-cli"
    };
    let candidate = profile_dir.join(name);
    candidate.is_file().then_some(candidate)
}

/// 夹具根目录（**不依赖当前工作目录**）
fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("fixtures")
}

/// 仓库根目录（**不依赖当前工作目录**）
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// 测试资产路径
fn fixture(name: &str) -> PathBuf {
    fixture_root().join(name)
}

/// 每个用例的**独立**存储目录（§5.6 测试隔离：in-memory store / fresh fixture）
///
/// 用例名进路径 ⇒ 并行执行互不干扰，且**不依赖随机数** ⇒ 可复现。
fn store_for(scenario: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("uai-st").join(scenario);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// 报告目录（`UAI_ST_REPORT_DIR` 可覆盖；默认仓库根 `reports/st`）
///
/// ⚠️ **相对路径按「仓库根」解释**（不是按进程 CWD）——`cargo test` 把测试进程的
/// CWD 设为**包根**（`uai-tests/`），而聚合脚本的 CWD 是**仓库根** ⇒ 两侧必须用
/// 同一个基准，否则分片落进 `uai-tests/reports/...`、聚合在仓库根**找不到**
/// ⇒ 8 条验收场景全被判 fail（2026-12-25 第 36 轮 CI 红灯的根因，见审计 §7.37.16）。
fn report_dir() -> PathBuf {
    match std::env::var("UAI_ST_REPORT_DIR") {
        Ok(dir) if !dir.trim().is_empty() => {
            let p = PathBuf::from(dir);
            if p.is_absolute() {
                p
            } else {
                let rel = p.strip_prefix(".").unwrap_or(p.as_path());
                repo_root().join(rel)
            }
        }
        _ => repo_root().join("reports").join("st"),
    }
}

/// 写一个 ST 场景报告分片（§13 的 `reports/st/`）
fn write_report(scenario_id: &str, verdict: &str, elapsed_ms: f64, notes: &[&str]) {
    let dir = report_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        // 报告是**副产物**：写不出来不应让验收断言本身变红。
        return;
    }
    let payload = serde_json::json!({
        "scenario_id": scenario_id,
        "verdict": verdict,
        "elapsed_ms": elapsed_ms,
        "notes": notes,
    });
    let path = dir.join(format!("{scenario_id}.json"));
    let _ = std::fs::write(
        path,
        serde_json::to_string_pretty(&payload).unwrap_or_default(),
    );
}

/// 递归收集夹具目录下**全部** `.obj`（**排序 ⇒ 顺序确定**）
fn collect_obj_fixtures() -> Vec<PathBuf> {
    let mut out = Vec::new();
    collect_obj_fixtures_under(&fixture_root(), &mut out);
    out.sort();
    out
}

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

// ============================================================
// ST-AC-01：未知类别资产产出非空结果
// ============================================================

/// **ST-AC-01**：对**训练库外**资产，系统产出非空 Structural Part Graph
/// ＋ 至少 1 个 Articulation Hypothesis（`UAI-REQ-§37 AC-01`）。
///
/// **资产选择**：`AC-01` 原文的前置条件是「至少 1 个未知/虚构类别测试资产（FIX-003）」。
/// 仓库内**没有** `FIX-003`（既无 `.obj` 也无 `fixtures.toml` 条目）⇒ 本用例改用
/// **非模板资产**（`edge_cases/y_branch.obj` 分叉结构、`edge_cases/dumbbell.obj`
/// 哑铃、`edge_cases/wedge.obj` 楔形）代表「训练库外类别」，
/// 并把「FIX-003 资产缺失」登记为**未闭合缺口**（BACKLOG）。
///
/// **本用例断言**：AC-01 的**可判定部分** —— 非空产出 + 不因「类别」而失败。
/// **本用例不覆盖**：① `FIX-003` 这一具体资产（缺失）；
/// ② `RunState::PartiallyCompleted`（`RunState` 只有
/// `Accepted` / `Completed` / `Failed` / `Rejected`，`uai-core/src/api.rs:182`）
/// ⇒ AC-01 的「Completed 或 PartiallyCompleted」在本实现下**只能取 Completed**；
/// ③ 「不抛 unknown category 错误」—— 代码里**没有**类别概念
/// （全仓 grep `unknown category` 在 `uai-core` / `uai-cli` **零命中**）
/// ⇒ 该期望**恒真、无判别力**，本用例只断言「不出现该错误文本」作为**回归护栏**。
#[test]
fn st_ac01_unknown_category_asset_outputs_non_empty_result() {
    let started = Instant::now();
    let assets = [
        "edge_cases/y_branch.obj",
        "edge_cases/dumbbell.obj",
        "edge_cases/wedge.obj",
    ];

    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("llm scenario");
    let physics =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_pass").expect("physics scene");
    let vector = MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("vector scene");
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("graph scene");
    let providers = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        vector: Some(&vector),
        graph: Some(&graph),
    };

    let root = store_for("st-ac-01");
    let mut store = RunStore::open(root.as_path()).expect("store must open");

    for rel in assets {
        let path = fixture(rel);
        assert!(path.exists(), "{rel}: fixture must exist");
        let label = path.display().to_string();

        let submit = store
            .submit(
                &SubmitRequest {
                    asset_content_ref: label.clone(),
                    asset_type: Some(AssetType::StaticMesh),
                    processing_options: None,
                },
                &providers,
            )
            .expect("submit must be accepted");
        assert_eq!(
            submit.status,
            uai_core::api::SubmitStatus::Accepted,
            "{label}: must be accepted"
        );
        assert!(submit.reject_reason.is_none(), "{label}: reject_reason");

        let status = store
            .status(&StatusRequest {
                run_id: submit.run_id.clone(),
            })
            .expect("status must resolve");
        assert_eq!(status.status, RunState::Completed, "{label}: run state");
        assert!(
            status
                .structural_part_graph
                .as_ref()
                .is_some_and(|g| !g.regions.is_empty()),
            "{label}: structural part graph must be non-empty"
        );
        assert!(
            !status.hypotheses.is_empty(),
            "{label}: at least one hypothesis"
        );
        assert_eq!(
            status.hypotheses.iter().filter(|h| h.is_primary).count(),
            1,
            "{label}: exactly one primary hypothesis"
        );
        assert!(
            status.confidence_data.is_some(),
            "{label}: confidence data must exist"
        );
        // 回归护栏：不得出现「未知类别」类错误（当前实现无此概念 ⇒ 恒真）
        let blob = format!("{:?}", status.reject_reason);
        assert!(
            !blob.to_lowercase().contains("unknown category"),
            "{label}: must not report an unknown-category rejection"
        );
    }

    write_report(
        "ST-AC-01",
        "partial",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: non-empty part graph + >=1 hypothesis (exactly 1 primary) for 3 non-template assets",
            "not covered: FIX-003 asset missing; RunState has no PartiallyCompleted; 'unknown category' has no counterpart in code (恒真)",
        ],
    );
}

// ============================================================
// ST-AC-02：高 Bottleneck 但非关节反例不误判
// ============================================================

/// **ST-AC-02**：`FIX-004 final_confidence` 显著低于 `FIX-005`
/// （建议差值 > 0.3）；`FIX-004` 不被输出为高置信度 Joint Candidate；
/// `FIX-005` 关节候选 confidence > 0.7（`UAI-REQ-§37 AC-02`）。
///
/// **口径**：`AC-02` 的原文期望是**逐条**的三条判定，本用例**逐条**断言。
/// 使用的两个资产：
/// - `FIX-004` = `edge_cases/dumbbell.obj`（哑铃形单一刚体：高瓶颈、非关节）
/// - `FIX-005` = `counterexamples/FIX-005_hinged_two_segment.obj`（铰接双段：真实关节）
///
/// **补充断言**：`FIX-004` 的**关节候选集必须为空** —— 这是
/// `UAI-FR-TOP-006`（禁止把 Bottleneck 直接判定为 Joint）的直接落点；
/// 仅比较 `final_confidence` 无法区分「低置信度的关节」与「没有关节」。
#[test]
fn st_ac02_counterexample_confidence_far_below_real_joint() {
    let started = Instant::now();
    let counterexample = "edge_cases/dumbbell.obj";
    let real_joint = "counterexamples/FIX-005_hinged_two_segment.obj";

    let providers = PipelineProviders::default();
    let cfg = PipelineConfig::default();

    let mut confidences = Vec::new();
    for rel in [counterexample, real_joint] {
        let input = MeshInput::from_file(fixture(rel)).expect("asset must load");
        let out = run_pipeline_with(&input, &cfg, &providers).expect("pipeline must succeed");
        let primary = out
            .hypotheses
            .iter()
            .find(|h| h.is_primary)
            .expect("a primary hypothesis must exist");
        confidences.push((
            rel.to_string(),
            primary.confidence,
            out.joint_candidates.clone(),
        ));
    }

    let ce = &confidences[0];
    let rj = &confidences[1];
    let gap = rj.1 - ce.1;
    assert!(
        gap > 0.3,
        "AC-02 requires a gap > 0.3, got {gap} (counterexample {} vs real joint {})",
        ce.1,
        rj.1
    );

    // AC-02 期望②：FIX-004 不被输出为高置信度 Joint Candidate
    assert!(
        ce.2.iter().all(|c| c.confidence < 0.5),
        "FIX-004 must not carry a high-confidence joint candidate: {:?}",
        ce.2.iter().map(|c| c.confidence).collect::<Vec<_>>()
    );
    // 更强的一条：反例的关节候选集必须**为空**
    assert!(
        ce.2.is_empty(),
        "FIX-004 must yield no joint candidate at all (UAI-FR-TOP-006), got {}",
        ce.2.len()
    );

    // AC-02 期望③：FIX-005 关节候选 confidence > 0.7
    assert!(
        rj.2.iter().any(|c| c.confidence > 0.7),
        "FIX-005 must carry a joint candidate above 0.7, got {:?}",
        rj.2.iter().map(|c| c.confidence).collect::<Vec<_>>()
    );

    write_report(
        "ST-AC-02",
        "pass",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "AC-02 expectation 1 (gap > 0.3): asserted",
            "AC-02 expectation 2 (counterexample not a high-confidence joint): asserted, and its joint candidate set must be empty",
            "AC-02 expectation 3 (real joint candidate confidence > 0.7): asserted",
        ],
    );
}

// ============================================================
// ST-AC-03：Joint Candidate 附 Confidence / Evidence / Alternative
// ============================================================

/// **ST-AC-03**：每个输出的 Joint Candidate 均附带 Confidence、Evidence、
/// Alternative 三项（`UAI-REQ-§37 AC-03` / `UAI-FR-CONF-001`）。
///
/// **本轮（第 28 轮）之前该 AC 在输出面不可验证**：`PipelineOutput` **没有**
/// `joint_candidates` 字段（`joint_candidates` 只是管线内的局部变量，
/// 只喂给 `HypothesisGenerator::generate`）⇒ 关节候选的置信度与联合证据
/// 在 `submit` / `status` / `result` / `rig --json` **全部看不到**。
/// 本轮已把关节候选接入输出面（`PipelineOutput::joint_candidates` ＋
/// `StatusResponse::joint_candidates`）并补回 `HypothesisSummary::source_rule_refs`
/// ⇒ 本用例是那条缺口的**回归护栏**。
///
/// **断言**：
/// ① 每个关节候选带 `confidence ∈ [0,1]`；
/// ② 每个关节候选带**非零**关节性证据（`UAI-FR-TOP-006`：关节性为 0 ⇒
///    置信度恒 0 且不入候选集）；
/// ③ 每个关节候选带**结构化**联合证据（瓶颈分量 ＋ 关节性分量）；
/// ④ 每个假设带 `source_rule_refs`（`AC-03` 的 `triggering_rules` 引用）；
/// ⑤ 管线级 `alternatives_summary` 至少 1 条备选（主 + 备选）。
#[test]
fn st_ac03_joint_candidates_carry_confidence_and_evidence() {
    let started = Instant::now();
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("llm scenario");
    let physics =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_pass").expect("physics scene");
    let vector = MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("vector scene");
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("graph scene");
    let providers = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        vector: Some(&vector),
        graph: Some(&graph),
    };

    let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must load");
    let out = run_pipeline_with(&input, &PipelineConfig::default(), &providers)
        .expect("pipeline must succeed");

    // ① 关节候选必须出现在输出面
    assert!(
        !out.joint_candidates.is_empty(),
        "joint candidates must be exposed on the output surface"
    );
    for cand in &out.joint_candidates {
        assert!(
            (0.0..=1.0).contains(&cand.confidence),
            "joint candidate confidence must be in [0,1]: {}",
            cand.confidence
        );
        // ② 关节性证据非零（UAI-FR-TOP-006）
        assert!(
            cand.evidence.articulation_score > 0.0,
            "a joint candidate must carry non-zero joint-ness evidence: {}",
            cand.evidence.articulation_score
        );
        // ③ 联合证据的两个分量都在 [0,1]，且联合置信度与假设置信度一致
        assert!((0.0..=1.0).contains(&cand.evidence.bottleneck_score));
        assert!((0.0..=1.0).contains(&cand.evidence.articulation_score));
        assert!((0.0..=1.0).contains(&cand.evidence.confidence));
        assert!(
            (cand.evidence.confidence - cand.confidence).abs() < 1e-6,
            "joint confidence must equal the joint-evidence confidence: {} vs {}",
            cand.evidence.confidence,
            cand.confidence
        );
    }

    // ④ 规则引用（`AC-03` 的 `triggering_rules` 引用）
    //
    // **口径修正（2026-12-23 第 28 轮）**：**不是每个假设都带**规则引用 ——
    // LLM 产生的假设其 DSL 来自 Provider，**没有**规则引用；
    // `source_rule_refs` 只对**规则驱动**（`RuleFallback`）的假设非空。
    // ⇒ 正确的断言对象是**降级路径**（无 Provider ⇒ GrammarRuleEngine 兜底）：
    // 那里的每一条假设都必须携带规则引用。
    let degraded = run_pipeline_with(
        &input,
        &PipelineConfig::default(),
        &PipelineProviders::default(),
    )
    .expect("the degraded path must succeed");
    assert!(
        !degraded.hypotheses.is_empty(),
        "the degraded path must produce hypotheses"
    );
    for h in &degraded.hypotheses {
        assert_eq!(
            h.origin,
            HypothesisOrigin::RuleFallback,
            "the degraded path must fall back to rule-driven hypotheses"
        );
        assert!(
            !h.source_rule_refs.is_empty(),
            "rule-driven hypothesis {} must carry source rule references",
            h.id
        );
    }

    // ⑤ 主 + 备选
    assert!(
        !out.confidence.alternatives_summary.is_empty(),
        "the pipeline must expose at least one alternative hypothesis"
    );

    // ⑥ 输出面（API 层）也必须能看到关节候选与规则引用
    let root = store_for("st-ac-03");
    let mut store = RunStore::open(root.as_path()).expect("store must open");
    let submit = store
        .submit(
            &SubmitRequest {
                asset_content_ref: fixture("cube.obj").display().to_string(),
                asset_type: Some(AssetType::StaticMesh),
                processing_options: None,
            },
            &PipelineProviders::default(),
        )
        .expect("submit must be accepted");
    let status = store
        .status(&StatusRequest {
            run_id: submit.run_id,
        })
        .expect("status must resolve");
    assert!(
        !status.joint_candidates.is_empty(),
        "the API status response must expose joint candidates"
    );
    for h in &status.hypotheses {
        assert!(
            !h.source_rule_refs.is_empty(),
            "hypothesis summary {} must carry source rule references",
            h.id
        );
    }

    write_report(
        "ST-AC-03",
        "pass",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: per-candidate confidence + structured joint evidence + non-zero articulation evidence",
            "asserted: per-hypothesis source_rule_refs (triggering_rules references) on both PipelineOutput and StatusResponse",
            "asserted: >=1 alternative hypothesis at pipeline level",
        ],
    );
}

// ============================================================
// ST-AC-04：Rig Hypothesis 物理验证通过率
// ============================================================

/// **ST-AC-04**：至少 60% 的 Rig Hypothesis 通过基础物理验证；
/// 失败案例不静默丢弃（写入 Experience Graph）。
///
/// **本用例断言的是**「可判定的部分」，**不是** AC-04 的主判据：
/// - ① 资产覆盖 ≥ 10 个（AC-04 前置条件「10+ 个不同测试资产」）；
/// - ② **逐被验证候选**留痕：每份报告的 `hypothesis_id` 对应**真实候选**，
///   且未被跳过；报告数 ≤ 候选数 —— 候选循环在第一个「物理通过 / 未参与」的
///   候选处即采用并返回（`uai-core/src/pipeline.rs:704`），
///   故**并非每个候选都必然有报告**；
/// - ③ **函数化**通过率：`physics_pass` 场景 ⇒ 通过率 1.0；
///   `physics_fail` 场景 ⇒ 通过率 0.0，且**全部**候选都被验证并否决。
///
/// **本用例明确不覆盖**（已登记为未闭合缺口）：
/// - **「≥ 60% 真实通过率」**：Mock Physics 的预置是**场景级**的
///   （`uai-mock-providers/src/physics.rs:44-49` 的 `simulate` **丢弃**全部输入）
///   ⇒ 通过率与资产**无关**；断言 60% 只会得到「恒真 / 恒假」的伪门禁。
///   真实 60% 目标须待真实 Physics Provider（V1+）。
/// - **「失败案例写入 Experience Graph」**：`RunStore::submit` **只**写
///   `state.runs`，`state.experience` 的唯一写入点是**人工** `correct` 路径
///   （`uai-core/src/api.rs:767`）⇒ 无「管线失败自动入图」的写入路径。
/// - **前置条件「Mock Physics 预置正常通过场景 ≥ 70%」**：实测
///   `overall_pass = true` 的场景仅 `physics_pass` 一个（全部 7 个场景中占 1/7）。
#[test]
fn st_ac04_physics_verification_is_traceable_per_candidate() {
    let started = Instant::now();
    let fixtures = collect_obj_fixtures();
    assert!(
        fixtures.len() >= 10,
        "AC-04 requires 10+ assets, found {}",
        fixtures.len()
    );

    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("llm scenario");
    let vector = MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("vector scene");
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("graph scene");
    let cfg = PipelineConfig::default();

    let mut pass_total = 0usize;
    let mut pass_ok = 0usize;
    let mut fail_total = 0usize;
    let mut fail_ok = 0usize;
    let mut pipeline_seconds = 0.0f64;

    for path in &fixtures {
        let label = path.display().to_string();
        let input = MeshInput::from_file(path).unwrap_or_else(|e| panic!("{label}: {e}"));

        for (scenario, total, ok) in [
            ("physics_pass", &mut pass_total, &mut pass_ok),
            ("physics_fail", &mut fail_total, &mut fail_ok),
        ] {
            let physics =
                MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, scenario).expect("scenario");
            let providers = PipelineProviders {
                llm: Some(&llm),
                physics: Some(&physics),
                vector: Some(&vector),
                graph: Some(&graph),
            };
            let t0 = Instant::now();
            let out = run_pipeline_with(&input, &cfg, &providers)
                .unwrap_or_else(|e| panic!("{label}: {e}"));
            pipeline_seconds += t0.elapsed().as_secs_f64();

            // 逐候选留痕的**正确口径**：候选循环在第一个「物理通过 / 未参与」的候选处
            // **即采用并返回**（`uai-core/src/pipeline.rs:704`）⇒
            // **被验证的**候选恰有一条报告 ⇒ `validations.len() <= hypotheses.len()`；
            // 只有「全部候选被否决」时才会验证完全部候选（此时两者相等）。
            assert!(
                out.validations.len() <= out.hypotheses.len(),
                "{label}/{scenario}: validation reports must not exceed candidates"
            );
            let hypothesis_ids: Vec<&str> = out.hypotheses.iter().map(|h| h.id.as_str()).collect();
            for report in &out.validations {
                assert!(
                    hypothesis_ids.contains(&report.hypothesis_id.as_str()),
                    "{label}/{scenario}: report {} must belong to a real candidate",
                    report.hypothesis_id
                );
                assert!(
                    !report.validation_skipped,
                    "{label}/{scenario}: physics must not be skipped"
                );
            }
            *total += out.validations.len();
            *ok += out
                .validations
                .iter()
                .filter(|r| r.overall_pass == Some(true))
                .count();
            // 全否决场景 ⇒ 全部候选都被验证（此时报告数 == 候选数）
            if scenario == "physics_fail" {
                assert_eq!(
                    out.validations.len(),
                    out.hypotheses.len(),
                    "{label}: a fully-vetoed run must have validated every candidate"
                );
            }
        }
    }

    // ③ 函数化通过率：场景预置 ⇒ 结论（**不是**对资产质量的度量）
    assert_eq!(pass_ok, pass_total, "physics_pass must yield 100% passes");
    assert_eq!(fail_ok, 0, "physics_fail must yield 0 passes");
    assert!(pass_total > 0, "the pass scenario must produce candidates");

    let throughput = fixtures.len() as f64 / pipeline_seconds.max(f64::MIN_POSITIVE);

    write_report(
        "ST-AC-04",
        "partial",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: >=10 assets; per-candidate validation report; scenario-level pass rate is 1.0 / 0.0",
            "NOT covered: the '>=60% real pass rate' verdict (mock physics is scenario-level ⇒ asset-independent)",
            "NOT covered: 'failed cases are written into the Experience Graph' (no such write path exists)",
        ],
    );

    // 吞吐度量（§12.7.5 `throughput`）—— 供聚合脚本取用
    let dir = report_dir();
    if std::fs::create_dir_all(&dir).is_ok() {
        let payload = serde_json::json!({
            "assets": fixtures.len(),
            "throughput_assets_per_sec": throughput,
            "pass_candidates": pass_total,
            "fail_candidates": fail_total,
        });
        let _ = std::fs::write(
            dir.join("ST-AC-04-metrics.json"),
            serde_json::to_string_pretty(&payload).unwrap_or_default(),
        );
    }
}

// ============================================================
// ST-AC-05：人工修正可被提交 / 存储 / 查询
// ============================================================

/// **ST-AC-05**：人工修正可被提交、存储，并可在 Experience Graph 中查询到
/// （`UAI-REQ-§37 AC-05` / `UAI-FR-HIL-001` / `003` / `004`）。
///
/// **断言**：
/// ① 提交返回 `correction_id`（前缀 `cor_`）且 `accepted` 如实回显；
/// ② 记录**落盘**（重开 store 后仍在 ⇒ 证明是「存储」而非仅内存）；
/// ③ 记录字段完整：`corrected_value` / `reason_text` / `physics_score` /
///    `original_snapshot` 齐备（`AC-05` 的期望③）；
/// ④ 可**查询**（`experience().records()` 取回并逐条核对）；
/// ⑤ **CLI 查询入口成立** —— 真实调用 `uai-cli corrections` 子命令，
///    该记录必须在**产品 CLI** 上可见（`AC-05` 的「可查询」不得只在
///    进程内 API 上成立）。
///
/// **本用例不覆盖**：`physics_score` 在无物理报告时退化为中性先验 0.5
/// （`uai-core/src/api.rs:756`）⇒ 只断言其 ∈ [0,1]，**不断言**其等于某具体物理值。
/// `CorrectionTarget::Region` 在**产品路径上不可达**（CLI 的 `correct` 固定写
/// `JointCandidate`）⇒ 本用例不覆盖 region 类别的记录（登记为 **B-60**）。
#[test]
fn st_ac05_human_correction_is_stored_and_queryable() {
    let started = Instant::now();
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("llm scenario");
    let physics =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_pass").expect("physics scene");
    let providers = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        ..PipelineProviders::default()
    };

    let root = store_for("st-ac-05");
    let mut store = RunStore::open(root.as_path()).expect("store must open");
    let submit = store
        .submit(
            &SubmitRequest {
                asset_content_ref: fixture("cube.obj").display().to_string(),
                asset_type: Some(AssetType::StaticMesh),
                processing_options: None,
            },
            &providers,
        )
        .expect("submit must be accepted");
    let status = store
        .status(&StatusRequest {
            run_id: submit.run_id,
        })
        .expect("status must resolve");
    let hypothesis_id = status
        .hypotheses
        .iter()
        .find(|h| h.is_primary)
        .expect("a primary hypothesis must exist")
        .id
        .clone();

    // ① 提交
    let resp = store
        .correct(
            &CorrectRequest {
                hypothesis_id: hypothesis_id.clone(),
                corrected_value: "{\"joint_limit\": 0.35}".to_string(),
                reason_tags: vec!["symmetry".to_string()],
                reason_text: Some("ST-AC-05 验收：人工修正的主假设置信度".to_string()),
                accepted: true,
                final_accepted: true,
                corrected_by: Some("st-acceptance@example.com".to_string()),
            },
            1_700_000_000,
        )
        .expect("correction must be accepted");
    assert!(
        resp.correction_id.starts_with("cor_"),
        "correction id must be prefixed, got {}",
        resp.correction_id
    );
    assert!(resp.accepted, "accepted must be echoed back");

    // ② 落盘：重开 store 后记录仍在
    let reopened = RunStore::open(root.as_path()).expect("store must reopen");
    let records = reopened.experience().records();
    assert_eq!(records.len(), 1, "the correction must survive a reopen");
    let record = &records[0];

    // ③ 字段完整
    assert_eq!(record.target_id, hypothesis_id);
    assert!(!record.corrected_value.is_empty(), "corrected_value");
    assert!(!record.original_snapshot.is_empty(), "original_snapshot");
    assert!(record.reason_text.is_some(), "reason_text");
    assert!(
        (0.0..=1.0).contains(&record.physics_score),
        "physics_score must be a normalized score: {}",
        record.physics_score
    );
    assert!(record.accepted, "the record must be stored as accepted");

    // ④ 查询：逐条核对
    let found = reopened
        .experience()
        .records()
        .iter()
        .find(|r| r.target_id == hypothesis_id)
        .expect("the correction must be queryable by target");
    assert_eq!(found.corrected_value, "{\"joint_limit\": 0.35}");

    // ⑤ CLI 查询入口：**真的调用** `uai-cli corrections` 子命令
    //    （`AC-05` 的「可查询」必须在产品 CLI 上成立，不能只在进程内 API 上）
    let cli = uai_cli_binary().unwrap_or_else(|| {
        panic!(
            "uai-cli binary must be built next to the test executable; \
             run `cargo build -p uai-cli` first (scripts/run_st_acceptance.ps1 does it)"
        )
    });
    let root_s = root.display().to_string();
    let out = std::process::Command::new(&cli)
        .arg("corrections")
        .arg("--store")
        .arg(&root_s)
        .arg("--json")
        .output()
        .expect("uai-cli must be executable");
    assert!(
        out.status.success(),
        "uai-cli corrections must exit 0: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let cli_body: serde_json::Value = serde_json::from_str(&String::from_utf8_lossy(&out.stdout))
        .expect("corrections --json stdout must be valid JSON");
    assert_eq!(cli_body["status"], "success");
    assert_eq!(
        cli_body["data"]["total"], 1,
        "the CLI must list the stored correction"
    );
    assert_eq!(
        cli_body["data"]["records"][0]["target_id"],
        hypothesis_id.as_str(),
        "the CLI-listed record must point at the same target"
    );

    write_report(
        "ST-AC-05",
        "pass",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: submit returns cor_* id and echoes accepted; record survives a reopen; fields complete; queryable in-process",
            "asserted: queryable through the real uai-cli 'corrections' subcommand (CLI entry point exists)",
            "NOT covered: CorrectionTarget::Region is unreachable in the product path (CLI writes JointCandidate) — B-60",
        ],
    );
}

// ============================================================
// ST-AC-06：核心领域逻辑以 Rust 实现
// ============================================================

/// **ST-AC-06**：核心领域逻辑（几何 / 拓扑 / 图 / DSL / Compiler / 验证协调）
/// 以 Rust 实现；Python 代码仅存在于隔离的 AI Adapter 层
/// （`UAI-REQ-§37 AC-06` / `UAI-NFR-GEN-001~003` / `UAI-NFR-RUST-001~003`）。
///
/// **本用例断言**（用文件系统扫描实现，**不依赖 Python** —— 本机无 Python）：
/// ① 核心域目录（`uai-core/src` / `uai-cli/src` / `uai-mock-providers/src` / `uai-tests/src`）
///    **零** `.py` 文件；
/// ② 全仓 `.py` **只能**落在 `scripts/`；
/// ③ 任何 `Cargo.toml` 都**不得**声明 `python` / `pyo3` / `maturin` 依赖；
/// ④ 核心域模块文件齐备（几何 / 拓扑 / 图 / DSL / Compiler / 验证协调）。
///
/// **本用例不覆盖**：AC-06 期望的「Python 仅存在于 `adapters/llm/`」——
/// 本仓**根本不存在** Python AI Adapter（Mock Provider 也是 Rust）⇒ 该期望
/// **空洞满足**，本用例按「全仓零领域 Python」这一**更强**的判据执行，
/// 并在报告里如实标注。
///
/// **已知例外（显式披露，不隐藏）**：`scripts/fix_mesh_parse.py` 是一个
/// **一次性**的 Rust 源码正则修补器（目标 `uai-core/src/mesh.rs`，已应用）。
/// 它不在 `scripts/` 之外，但**触及过**核心域源码 ⇒ 按 §5 登记为显式例外。
#[test]
fn st_ac06_core_domain_is_pure_rust() {
    let started = Instant::now();
    let root = repo_root();

    // ① 核心域目录零 Python
    let core_dirs = [
        "uai-core/src",
        "uai-cli/src",
        "uai-mock-providers/src",
        "uai-tests/src",
    ];
    for dir in core_dirs {
        let mut found = Vec::new();
        collect_files_by_extension(&root.join(dir), "py", &mut found);
        assert!(
            found.is_empty(),
            "core domain must contain no Python file; {dir} has {found:?}"
        );
    }

    // ② 全仓 .py 只能落在 scripts/
    let mut all_py = Vec::new();
    collect_files_by_extension(&root, "py", &mut all_py);
    for path in &all_py {
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(path.as_path())
            .to_string_lossy()
            .replace('\\', "/");
        assert!(
            rel.starts_with("scripts/"),
            "Python outside scripts/ is not allowed: {rel}"
        );
    }
    assert!(
        !all_py.is_empty(),
        "the repository is expected to keep its tool scripts under scripts/"
    );

    // ③ Cargo.toml 不得声明 Python 绑定
    let mut manifests = Vec::new();
    collect_files_by_extension(&root, "toml", &mut manifests);
    for manifest in &manifests {
        let text = std::fs::read_to_string(manifest).unwrap_or_default();
        for forbidden in ["pyo3", "maturin", "python"] {
            assert!(
                !text.contains(forbidden),
                "{} must not declare a `{forbidden}` dependency",
                manifest.display()
            );
        }
    }

    // ④ 核心域模块齐备
    for module in [
        "mesh.rs",
        "evidence.rs",
        "topology.rs",
        "topology_features.rs",
        "partition.rs",
        "retrieval.rs",
        "dsl.rs",
        "rig_compiler.rs",
        "validation.rs",
        "joint.rs",
        "hypothesis.rs",
        "confidence.rs",
        "pipeline.rs",
    ] {
        assert!(
            root.join("uai-core/src").join(module).exists(),
            "core module {module} must exist"
        );
    }

    write_report(
        "ST-AC-06",
        "pass",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: zero .py in core domain; all .py confined to scripts/; no python/pyo3/maturin in any Cargo.toml; 13 core modules present",
            "disclosed exception: scripts/fix_mesh_parse.py is a one-shot Rust source patcher (already applied)",
            "NOT covered: the 'Python only under adapters/llm/' expectation is vacuously satisfied (no Python adapter exists at all)",
        ],
    );
}

// ============================================================
// ST-AC-07：失败案例可被查询，不被丢弃
// ============================================================

/// **ST-AC-07**：失败案例在系统中可查询，不因处理失败而被丢弃
/// （`UAI-REQ-§37 AC-07` / `UAI-FR-LEARN-002` / `UAI-FR-GRAPH-005`）。
///
/// **本用例断言**（可判定部分）：
/// ① 批量跑出的失败案例 **≥ 5**（AC-07 前置条件「至少 5 个失败案例」）；
/// ② 每个失败案例 `overall_pass == Some(false)`（**不是** `None` —— `None` 表示
///    「物理被跳过」，二者语义不同）；
/// ③ 失败案例**逐候选留痕**（数量与候选数相等）；
/// ④ 失败案例可从**落盘**的 run 产物中取回（⇒ 不被静默丢弃）。
///
/// **本用例明确不覆盖**（已登记为未闭合缺口）：
/// - **「Experience Graph 包含失败案例（含 `ValidationReport`）」**：
///   `CorrectionRecord` **没有**任何结构化报告字段（只有标量 `physics_score`），
///   `CorrectionTarget` 只有 `JointCandidate` / `Region` 两个变体，
///   且 `state.experience` 的唯一写入点是**人工** `correct` 路径
///   ⇒ **无**「管线失败自动入图」的写入路径。**不得**用人工
///   `--rejected` 修正来冒充「管线失败自动入图」—— 语义完全不同。
/// - **「失败案例数 == `ProcessingRun.status=Failed` 或 `PartiallyCompleted` 数」**：
///   全候选被物理否决时 run **仍是 `Completed`**（`UAI-E-3020` 口径：仍产出 rig），
///   且 `RunState` 没有 `PartiallyCompleted` ⇒ 该等式在现实现下**恒为 0 ≠ N**，
///   判据本身与实现语义**冲突** ⇒ 须由规格侧裁定。
/// - **「Pattern Mining Worker 扫描：失败案例被纳入聚类」**：
///   `PatternGraph::mine*` 的生产调用者为 **0**（只有 `experience.rs` 内的测试调用）。
#[test]
fn st_ac07_failed_cases_remain_queryable_in_run_artifacts() {
    let started = Instant::now();
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("llm scenario");
    let physics =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_fail").expect("physics scene");
    let vector = MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("vector scene");
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("graph scene");
    let providers = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        vector: Some(&vector),
        graph: Some(&graph),
    };

    let fixtures = collect_obj_fixtures();
    let root = store_for("st-ac-07");
    let mut store = RunStore::open(root.as_path()).expect("store must open");

    let mut failed = 0usize;
    for path in &fixtures {
        let label = path.display().to_string();
        let submit = store
            .submit(
                &SubmitRequest {
                    asset_content_ref: label.clone(),
                    asset_type: Some(AssetType::StaticMesh),
                    processing_options: None,
                },
                &providers,
            )
            .expect("submit must be accepted");
        let status = store
            .status(&StatusRequest {
                run_id: submit.run_id,
            })
            .expect("status must resolve");

        // ④ 失败事实能从落盘产物取回
        //
        // 口径：候选循环在「物理通过 / 未参与」处即采用并返回 ⇒
        // 被验证的候选数 ≤ 候选总数；在 `physics_fail` 场景下**全部**候选
        // 都会被否决 ⇒ 全部被验证（两者相等）。
        assert!(
            status.validation_reports.len() <= status.hypotheses.len(),
            "{label}: validation reports must not exceed candidates"
        );
        let hypothesis_ids: Vec<&str> = status.hypotheses.iter().map(|h| h.id.as_str()).collect();
        for report in &status.validation_reports {
            assert!(
                hypothesis_ids.contains(&report.hypothesis_id.as_str()),
                "{label}: report {} must belong to a real candidate",
                report.hypothesis_id
            );
            assert!(
                !report.validation_skipped,
                "{label}: physics must have run (skipped != failed)"
            );
            assert_eq!(
                report.overall_pass,
                Some(false),
                "{label}: the physics_fail scenario must yield a real rejection"
            );
            failed += 1;
        }
    }

    // ① 前置条件：至少 5 个失败案例
    assert!(
        failed >= 5,
        "AC-07 requires at least 5 failed cases, got {failed}"
    );

    write_report(
        "ST-AC-07",
        "partial",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: >=5 failed cases; each is Some(false) (not skipped); per-candidate traceability; recoverable from the persisted run artifact",
            "NOT covered: 'failed cases are written into the Experience Graph' (no such write path exists)",
            "NOT covered: 'failed case count == RunState::Failed/PartiallyCompleted count' (that equality is vacuously 0 in the current implementation)",
            "NOT covered: 'Pattern Mining Worker scans failed cases' (PatternGraph::mine* has no production caller)",
        ],
    );
}

// ============================================================
// ST-AC-08：MVP 全链路端到端可跑通
// ============================================================

/// **ST-AC-08**：MVP 全链路（Static Mesh → 几何/拓扑特征 → Region Graph →
/// 层级拆分 → 检索 → LLM 假设 → Joint Candidate → 简化物理验证）端到端跑通
/// 并产出结果（`UAI-REQ-§37 AC-08` / `UAI-REQ-§39 MVP Scope` / `UAI-POC-EXIT-001`）。
///
/// **断言**：
/// ① 链路不崩溃 / 不挂起（`submit` 受理 ＋ `status` 解析成功）；
/// ② 阶段轨迹 **1~10 全部记录**（`UAI-POC-EXIT-006` 的口径）；
/// ③ 结构分区图非空、假设非空（且恰 1 主假设）、验证报告非空；
/// ④ 验证报告含 **MVP 三项**（`penetration` / `stretching_score` /
///    `joint_instability_score`，`UAI-REQ-§39` 的简化项）；
/// ⑤ 关节候选出现在输出面（与 ST-AC-03 呼应）。
///
/// **本用例不覆盖**：「每阶段产出符合 §39 MVP 范围」——
/// `StageRecord` 只有 `stage_id` / `status` / `warnings`，**没有** per-stage 产出字段
/// ⇒ 只能断言「阶段存在与状态」，不能断言「阶段产出内容」。
#[test]
fn st_ac08_mvp_pipeline_runs_end_to_end_with_all_stages() {
    let started = Instant::now();
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("llm scenario");
    let physics =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_pass").expect("physics scene");
    let vector = MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("vector scene");
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("graph scene");
    let providers = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        vector: Some(&vector),
        graph: Some(&graph),
    };

    let root = store_for("st-ac-08");
    let mut store = RunStore::open(root.as_path()).expect("store must open");
    let submit = store
        .submit(
            &SubmitRequest {
                asset_content_ref: fixture("cube.obj").display().to_string(),
                asset_type: Some(AssetType::StaticMesh),
                processing_options: None,
            },
            &providers,
        )
        .expect("submit must be accepted");
    let status = store
        .status(&StatusRequest {
            run_id: submit.run_id,
        })
        .expect("status must resolve");

    // ① ②
    assert_eq!(status.status, RunState::Completed, "run must complete");
    let stage_ids: Vec<u32> = status
        .processing_run
        .stage_timeline
        .iter()
        .map(|s| s.stage_id)
        .collect();
    assert_eq!(
        stage_ids,
        (1..=10).collect::<Vec<u32>>(),
        "every stage 1..=10 must be recorded"
    );

    // ③
    assert!(
        status
            .structural_part_graph
            .as_ref()
            .is_some_and(|g| !g.regions.is_empty()),
        "the structural part graph must be non-empty"
    );
    assert!(!status.hypotheses.is_empty(), "hypotheses must exist");
    assert_eq!(
        status.hypotheses.iter().filter(|h| h.is_primary).count(),
        1,
        "exactly one primary hypothesis"
    );
    assert!(
        !status.validation_reports.is_empty(),
        "validation reports must exist"
    );

    // ④ MVP 三项简化验证指标（`physics_pass` 场景 ⇒ 整体通过）
    for report in &status.validation_reports {
        assert!(
            report.metrics.overall_pass,
            "the physics_pass scenario must report a pass"
        );
        assert_eq!(
            report.overall_pass,
            Some(true),
            "the report verdict must match the scenario preset"
        );
        assert!(
            (0.0..=1.0).contains(&report.metrics.stretching_score),
            "stretching_score must be normalized"
        );
        assert!(
            (0.0..=1.0).contains(&report.metrics.joint_instability_score),
            "joint_instability_score must be normalized"
        );
    }

    // ⑤
    assert!(
        !status.joint_candidates.is_empty(),
        "joint candidates must be visible on the output surface"
    );

    write_report(
        "ST-AC-08",
        "pass",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: run completes; stages 1..=10 recorded; non-empty part graph / hypotheses / validation reports; MVP metrics normalized; joint candidates visible",
            "NOT covered: 'per-stage outputs conform to the MVP scope' (StageRecord carries no per-stage output field)",
        ],
    );
}

// ============================================================
// 工具
// ============================================================

/// 递归收集指定扩展名的文件（**排序 ⇒ 顺序确定**）
fn collect_files_by_extension(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            // 不进入构建产物与版本库目录
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if matches!(name, "target" | ".git" | "node_modules" | "reports") {
                continue;
            }
            collect_files_by_extension(&path, ext, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some(ext) {
            out.push(path);
        }
    }
}
