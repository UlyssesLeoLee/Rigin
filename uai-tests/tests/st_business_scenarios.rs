//! # ST 业务场景执行器（`UAI-ST-001` §6 `UC-01~09`）
//!
//! ## 与 `st_acceptance.rs` 的分工
//!
//! | 文件 | 覆盖集合 | 报告目录 | 聚合脚本 |
//! |---|---|---|---|
//! | `st_acceptance.rs` | **验收标准** `AC-01~08`（`UAI-REQ-§37`） | `reports/st/` | `scripts/run_st_acceptance.ps1` |
//! | **本文件** | **业务场景** `UC-01~09`（`UAI-ST-001` §6） | `reports/st-uc/` | `scripts/run_st_uc_scenarios.ps1` |
//!
//! 两者是 `UAI-ST-001` §5.4 `scenario_coverage` 里的**两个不同集合** ⇒ 本文件
//! **独立成文件**（而非并入 `st_acceptance.rs`）：`reports/st/` 的
//! `acceptance_pass_rate`（§12.7.5 的度量采集口径）只统计 `AC-01~08` 八个场景
//! ⇒ 并入会**污染**该 KPI。本文件的分片落在**另一个目录**，两份报告互不干扰。
//!
//! ## 覆盖矩阵（**不硬造通过**：可判定的写断言，不可判定的逐条登记**）
//!
//! | UC | 规格类别 | 本轮 | 可执行断言（已落地） | 不可判定部分（登记于 BACKLOG） |
//! |---|---|---|---|---|
//! | UC-01 | `scenario` | ✅ | 非空 Part Graph ＋ 层级一致 ＋ 逐节点 `triggering_rules` ＋ 阶段 1..=10（**进程内 ＋ 产品 CLI** 两条路径） | 前置资产 FIX-001 / FIX-002 **不在仓内** |
//! | UC-02 | `scenario` | ✅ | 假设 ≥ 2（恰 1 主 ＋ ≥1 备选）＋ 置信度归一 ＋ 备选摘要可回指真实假设 | **逐假设**的 evidence / alternative 字段**不在输出面** |
//! | UC-03 | `scenario` | ✅ | 逐候选 `ValidationReport` ＋ MVP 三项 ＋ 否决候选置信度折扣 ＋ **rank 靠后** | 「每个假设都有报告」只在**全部候选被验证**时成立（候选循环采用即停） |
//! | UC-04 | `scenario` | ✅ | Top-K 候选 ＋ 三项字段齐全 ＋ **Vector 先于 Graph**（端口级间谍观测） | **逐 Part 节点**的 `similar_patterns` **不在数据模型内** |
//! | UC-05 | `scenario` | ✅ | `CorrectionRecord` 写入 Experience Graph ＋ `reason_tags` ＋ `physics_score`（**产品 CLI** `correct` ＋ `corrections` 两条命令） | —— |
//! | UC-06 | `scenario` | ❌ | —— | `PatternGraph::mine*` **无生产调用者**（B-51 ④）⇒ 不可执行 |
//! | UC-07 | `scenario-v1+` | ❌ | —— | 规格自身标 `scenario-v1+`（V1+ 不在 `PoC` 范围，B-55 ① 口径冲突） |
//! | UC-08 | `scenario` | ✅ | 逐关节候选 confidence ＋ 结构化证据 ＋ 正负证据**分别列出**（互斥）＋ 备选 ＋ 理由 ＋ 验证结果 | **逐 `joint_candidate`** 的 `alternative` / `reason` / `validation_result` **不在输出面** |
//! | UC-09 | `scenario` | ✅ | ≥10 资产 ⇒ 10 个互异 `run_id`（**进程内 ＋ 产品 CLI** `batch-submit`）＋ 耗时 < 30 min ＋ 无资产丢失 | —— |
//!
//! ## 断言纪律（**不硬造通过**）
//!
//! 每条 UC 的**可判定部分**写成本文件中的断言；**不可判定部分**
//! （受当前实现或规格缺口限制）**逐条登记为 BACKLOG 条目**，
//! 并在本文件的用例文档注释中写明「本用例**不**覆盖什么」。
//! **不得**用「弱化断言」冒充通过，也**不得**把不可判定的期望写成恒真断言。
//!
//! ## 执行前提
//!
//! - `cargo test -p uai-tests --test st_business_scenarios` **不会**构建
//!   `uai-cli` 的二进制 ⇒ UC-01 / UC-05 / UC-09 走**产品 CLI** 路径前须先
//!   `cargo build -p uai-cli`（`scripts/run_st_uc_scenarios.ps1` 已内置该步骤；
//!   CI 的 `system-test` job 同）。
//! - 报告目录由环境变量 `UAI_ST_UC_REPORT_DIR` 覆盖（默认：仓库根 `reports/st-uc/`）。
//! - 报告分片的 `scenario_id` 采用规格 §14.1 的 **`ST-UC-01~09`** 约定
//!   （与 `AC` 侧的 `ST-AC-01~08` 同形）⇒ 报告可直接与 §14.1 / §14.2 的
//!   需求追踪表对接。

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use uai_core::api::{AssetType, RunState, RunStore, StatusRequest, SubmitRequest};
use uai_core::pipeline::{run_pipeline_with, PipelineConfig, PipelineProviders};
use uai_core::providers::{
    GraphProvider, MotionProbe, PhysicsError, PhysicsProvider, RigHypothesis, ScoredRef,
    SubgraphQuery, ValidationMetrics, VectorProvider,
};
use uai_core::MeshInput;
use uai_mock_providers::{
    MockGraphStore, MockLlmProvider, MockPhysicsProvider, MockVectorStore, ScenarioConfig,
    MOCK_SCENARIOS_YAML,
};

// ============================================================
// 公共设施
// ============================================================

/// 仓库根目录（**不依赖当前工作目录**）
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// 夹具根目录（**不依赖当前工作目录**）
fn fixture_root() -> PathBuf {
    repo_root().join("tests").join("fixtures")
}

/// 测试资产路径
fn fixture(rel: &str) -> PathBuf {
    fixture_root().join(rel)
}

/// 每个用例的**独立**存储目录（用例名进路径 ⇒ 可复现、互不干扰）
fn store_for(scenario: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("uai-st-uc").join(scenario);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// 报告目录（`UAI_ST_UC_REPORT_DIR` 可覆盖；默认仓库根 `reports/st-uc/`）
///
/// ⚠️ **相对路径按「仓库根」解释**（不是按进程 CWD）——`cargo test` 把测试进程的
/// CWD 设为**包根**（`uai-tests/`），而聚合脚本的 CWD 是**仓库根** ⇒ 两侧必须用
/// 同一个基准，否则分片落进 `uai-tests/reports/...`、聚合在仓库根**找不到**
/// ⇒ 7 条业务场景全被判 fail（2026-12-25 第 36 轮 CI 红灯的根因，见审计 §7.37.16）。
fn report_dir() -> PathBuf {
    match std::env::var("UAI_ST_UC_REPORT_DIR") {
        Ok(dir) if !dir.trim().is_empty() => {
            let p = PathBuf::from(dir);
            if p.is_absolute() {
                p
            } else {
                let rel = p.strip_prefix(".").unwrap_or(p.as_path());
                repo_root().join(rel)
            }
        }
        _ => repo_root().join("reports").join("st-uc"),
    }
}

/// 写一个业务场景报告分片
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

/// 定位同 target 目录下的 `uai-cli` 可执行文件
///
/// **不依赖 CWD、不依赖 PATH**（从 `current_exe()` 上溯两级）。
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

/// 调用产品 CLI 并解析其 JSON stdout
///
/// **stdout 必须是纯 JSON**：CLI 的日志走 `stderr`（`uai-core/src/observability.rs`
/// 的 `with_writer(std::io::stderr)`）⇒ 数据通道不被日志污染。
/// 若 stdout 混入日志行，本 helper **直接失败** ⇒ 它同时是那条修正的**回归护栏**。
fn cli_json(args: &[&str]) -> serde_json::Value {
    let cli = uai_cli_binary().unwrap_or_else(|| {
        panic!(
            "uai-cli binary must be built next to the test executable; \
             run `cargo build -p uai-cli` first (scripts/run_st_uc_scenarios.ps1 does it)"
        )
    });
    let out = std::process::Command::new(&cli)
        .args(args)
        .output()
        .expect("uai-cli must be executable");
    assert!(
        out.status.success(),
        "uai-cli {args:?} must exit 0: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    serde_json::from_str(&stdout).unwrap_or_else(|e| {
        panic!(
            "uai-cli {args:?} stdout must be pure JSON ({e}); head: {}",
            stdout.chars().take(200).collect::<String>()
        )
    })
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

/// 端口调用顺序的**间谍**记录（`Arc<Mutex<..>>` ⇒ 满足 `Send + Sync`）
type CallLog = Arc<Mutex<Vec<&'static str>>>;

/// 记录调用顺序的向量端口（包住 `MockVectorStore`）
struct SpyVectorStore {
    /// 真实实现（预置候选）
    inner: MockVectorStore,
    /// 共享调用日志
    log: CallLog,
}

impl VectorProvider for SpyVectorStore {
    fn query(&self, vector: &[f32], top_k: usize) -> Vec<ScoredRef> {
        self.log.lock().expect("log lock").push("vector");
        self.inner.query(vector, top_k)
    }

    fn name(&self) -> &'static str {
        "SpyVectorStore"
    }
}

/// 记录调用顺序的图端口（包住 `MockGraphStore`）
struct SpyGraphStore {
    /// 真实实现（预置匹配）
    inner: MockGraphStore,
    /// 共享调用日志
    log: CallLog,
}

impl GraphProvider for SpyGraphStore {
    fn match_pattern(&self, query_subgraph: &SubgraphQuery) -> Vec<ScoredRef> {
        self.log.lock().expect("log lock").push("graph");
        self.inner.match_pattern(query_subgraph)
    }

    fn name(&self) -> &'static str {
        "SpyGraphStore"
    }
}

/// **按候选区分**的物理端口替身（Mock 的物理预置是**场景级**的，
/// 无法区分候选 ⇒ 「否决某一条 ⇒ 其 rank 靠后」在场景级预置下**不可判定**）
struct SelectivePhysics {
    /// 被物理否决的假设 ID
    vetoed_id: String,
}

impl PhysicsProvider for SelectivePhysics {
    fn simulate(
        &self,
        rig_hypothesis: &RigHypothesis,
        _motion_probes: &[MotionProbe],
        _timeout_ms: u64,
    ) -> Result<ValidationMetrics, PhysicsError> {
        if rig_hypothesis.id == self.vetoed_id {
            // 完全否决：穿透 ＋ 高拉伸 ＋ 高不稳定 ⇒ `physics_score` = 0.0
            Ok(ValidationMetrics {
                penetration: true,
                stretching_score: 0.9,
                joint_instability_score: 0.9,
                overall_pass: false,
            })
        } else {
            Ok(ValidationMetrics {
                penetration: false,
                stretching_score: 0.1,
                joint_instability_score: 0.1,
                overall_pass: true,
            })
        }
    }

    fn name(&self) -> &'static str {
        "SelectivePhysics"
    }
}

/// 校验 Part Graph 的**层级一致性**（父子双向一致 ＋ 深度 = 父深度 + 1）
fn assert_part_graph_hierarchy(graph_json: &serde_json::Value, label: &str) {
    let regions = graph_json["regions"]
        .as_object()
        .unwrap_or_else(|| panic!("{label}: part_graph.regions must be an object"));
    assert!(!regions.is_empty(), "{label}: part graph must be non-empty");
    let roots = graph_json["roots"]
        .as_array()
        .unwrap_or_else(|| panic!("{label}: part_graph.roots must be an array"));
    assert!(!roots.is_empty(), "{label}: part graph must have roots");

    for (key, region) in regions {
        let id: u64 = key.parse().expect("region key must be a number");
        let parent = region["parent"].as_u64();
        let children = region["children"]
            .as_array()
            .unwrap_or_else(|| panic!("{label}: region {id} must have a children array"));
        let depth = region["depth"]
            .as_u64()
            .unwrap_or_else(|| panic!("{label}: region {id} must have a depth"));
        let rules = region["triggering_rules"]
            .as_array()
            .unwrap_or_else(|| panic!("{label}: region {id} must have a triggering_rules array"));
        assert!(
            !rules.is_empty(),
            "{label}: region {id} must carry triggering_rules references"
        );

        match parent {
            None => {
                assert!(
                    roots.contains(&serde_json::json!(id)),
                    "{label}: root region {id} must be listed in roots"
                );
                assert_eq!(depth, 0, "{label}: root region {id} must have depth 0");
            }
            Some(p) => {
                let parent_region = regions
                    .get(&p.to_string())
                    .unwrap_or_else(|| panic!("{label}: region {id} has a dangling parent {p}"));
                let parent_children = parent_region["children"]
                    .as_array()
                    .unwrap_or_else(|| panic!("{label}: parent {p} must have a children array"));
                assert!(
                    parent_children.contains(&serde_json::json!(id)),
                    "{label}: parent {p} must list child {id}"
                );
                let parent_depth = parent_region["depth"]
                    .as_u64()
                    .unwrap_or_else(|| panic!("{label}: parent {p} must have a depth"));
                assert_eq!(
                    depth,
                    parent_depth + 1,
                    "{label}: region {id} depth must be parent depth + 1"
                );
            }
        }

        for child in children {
            let child_id = child
                .as_u64()
                .unwrap_or_else(|| panic!("{label}: child id must be a number"));
            let child_region = regions.get(&child_id.to_string()).unwrap_or_else(|| {
                panic!("{label}: region {id} lists a dangling child {child_id}")
            });
            assert_eq!(
                child_region["parent"].as_u64(),
                Some(id),
                "{label}: child {child_id} must point back to parent {id}"
            );
        }
    }
}

// ============================================================
// UC-01：静态网格结构分解
// ============================================================

/// **UC-01-E2E**：Artist 提交静态网格 ⇒ 系统端到端产出 Structural Part Graph。
///
/// **本用例断言**（`docs/09-st-test-design/06-business-scenarios.md` §6 的三条期望）：
/// ① Structural Part Graph **非空**且**含层级**（父子双向一致、深度 = 父深度 + 1）；
/// ② 每个 Part 节点（`Region`）带**非空** `triggering_rules` 引用；
/// ③ `ProcessingRun.stage_timeline` 记录完整（阶段 **1..=10** 全部记录）。
///
/// **两条路径都断言**：进程内管线（注入四端口 Mock ＋ API 面）与
/// **产品 CLI**（`uai-cli rig <mesh> --json` ⇒ `data.part_graph`）——
/// 后者证明「Artist 提交静态网格」在**产品入口**上同样成立。
///
/// **本用例不覆盖**：规格前置条件 **FIX-001（人形）/ FIX-002（四足）两个资产
/// 在仓内不存在**（既无 `.obj` 也无 `fixtures.toml` 条目）⇒ 本用例改用仓内
/// **非模板资产**代表（`edge_cases/y_branch.obj` 分叉、`edge_cases/symmetric_arms.obj`
/// 对称臂、`counterexamples/FIX-005_hinged_two_segment.obj` 铰接双段），
/// 并把「FIX-001 / FIX-002 资产缺失」登记为**未闭合缺口**（BACKLOG）。
#[test]
fn st_uc01_static_mesh_decomposition_produces_part_graph() {
    let started = Instant::now();
    let assets = [
        "edge_cases/y_branch.obj",
        "edge_cases/symmetric_arms.obj",
        "counterexamples/FIX-005_hinged_two_segment.obj",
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

    let root = store_for("uc-01");
    let mut store = RunStore::open(root.as_path()).expect("store must open");
    let mut max_depth = 0usize;

    for rel in assets {
        let path = fixture(rel);
        assert!(path.exists(), "{rel}: fixture must exist");
        let label = path.display().to_string();

        // ---- 进程内：API 面（`submit` → `status`） ----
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
        assert_eq!(status.status, RunState::Completed, "{rel}: run state");
        let part_graph = status
            .structural_part_graph
            .as_ref()
            .unwrap_or_else(|| panic!("{rel}: structural part graph must exist"));
        assert!(
            !part_graph.regions.is_empty(),
            "{rel}: part graph must be non-empty"
        );
        assert!(
            !part_graph.roots.is_empty(),
            "{rel}: part graph must have roots"
        );
        for (id, region) in &part_graph.regions {
            assert_eq!(region.id, *id, "{rel}: region key must match region id");
            assert!(
                !region.triggering_rules.is_empty(),
                "{rel}: region {id} must carry triggering_rules references"
            );
            max_depth = max_depth.max(region.depth);
        }
        let stage_ids: Vec<u32> = status
            .processing_run
            .stage_timeline
            .iter()
            .map(|s| s.stage_id)
            .collect();
        assert_eq!(
            stage_ids,
            (1..=10).collect::<Vec<u32>>(),
            "{rel}: stages 1..=10 must be recorded"
        );

        // ---- 产品 CLI：`uai-cli rig <mesh> --json` ----
        let cli = cli_json(&["rig", &label, "--json"]);
        let cli_graph = &cli["data"]["part_graph"];
        assert_part_graph_hierarchy(cli_graph, rel);
    }

    assert!(
        max_depth >= 1,
        "the structural part graph must materialize a hierarchy (depth >= 1)"
    );

    write_report(
        "ST-UC-01",
        "pass",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: non-empty part graph + consistent hierarchy (parent/children/depth) + non-empty triggering_rules per region + stages 1..=10, on BOTH the in-process API path and the product CLI ('uai-cli rig --json')",
            "NOT covered: the precondition assets FIX-001 (humanoid) / FIX-002 (quadruped) do not exist in the repo; in-repo non-template assets are used as representatives",
        ],
    );
}

// ============================================================
// UC-02：关节假设生成（主 + 备选）
// ============================================================

/// **UC-02-E2E**：基于证据生成多假设 Articulation Hypothesis（主 + 至少 1 备选）。
///
/// **本用例断言**：
/// ① `hypotheses` 列表 **≥ 2**（恰 **1** 个主假设 ＋ **≥1** 个备选）；
/// ② 每个假设的 `confidence` 落在 `[0, 1]`；
/// ③ 主假设置信度 **高于** 每个备选；
/// ④ 备选摘要（`alternatives_summary`）非空，且每条摘要的 `id` **回指真实假设**。
///
/// **本用例不覆盖**：「**每个**假设含 evidence / alternative」——输出契约里
/// `HypothesisSummary` 只有 `id` / `origin` / `confidence` / `is_primary` / `rank` /
/// `source_rule_refs`（`uai-core/src/api.rs`），**没有**逐假设的 evidence 与
/// alternative 字段 ⇒ 本用例只能在**运行级**（`Explanation`）断言证据与备选
/// 的存在性，并如实登记该粒度差（BACKLOG）。
///
/// **路径说明**：产品 CLI **不装配任何 Provider**（`uai-cli/src/main.rs` 全程传
/// `PipelineProviders::default()`）⇒ 降级路径只产出 **1** 条规则兜底假设 ⇒
/// 「1 主 + ≥1 备选」在 CLI 路径上**结构上不可达** ⇒ 本用例走**进程内**路径
/// （注入 `normal` 场景的 LLM Mock：h1 主 ＋ h2 备选）。
#[test]
fn st_uc02_hypotheses_include_primary_and_alternative() {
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

    // ① 主 + 备选
    assert!(
        out.hypotheses.len() >= 2,
        "UC-02 requires at least 2 hypotheses, got {}",
        out.hypotheses.len()
    );
    let primary_count = out.hypotheses.iter().filter(|h| h.is_primary).count();
    assert_eq!(
        primary_count, 1,
        "exactly one primary hypothesis must exist"
    );
    let primary = out
        .hypotheses
        .iter()
        .find(|h| h.is_primary)
        .expect("a primary hypothesis must exist");

    // ② 置信度归一
    for h in &out.hypotheses {
        assert!(
            (0.0..=1.0).contains(&h.confidence),
            "hypothesis {} confidence must be normalized: {}",
            h.id,
            h.confidence
        );
    }

    // ③ 主假设优于备选
    for h in &out.hypotheses {
        if !h.is_primary {
            assert!(
                primary.confidence > h.confidence,
                "primary {} ({} ) must outrank alternative {} ({})",
                primary.id,
                primary.confidence,
                h.id,
                h.confidence
            );
        }
    }

    // ④ 备选摘要：非空 ＋ 回指真实假设
    let alternatives = &out.confidence.alternatives_summary;
    assert!(
        !alternatives.is_empty(),
        "the explanation must expose at least one alternative hypothesis"
    );
    let ids: Vec<&str> = out.hypotheses.iter().map(|h| h.id.as_str()).collect();
    for alt in alternatives {
        assert!(!alt.id.is_empty(), "an alternative must carry an id");
        assert!(
            !alt.summary.is_empty(),
            "an alternative must carry a summary"
        );
        assert!(
            (0.0..=1.0).contains(&alt.confidence),
            "an alternative confidence must be normalized: {}",
            alt.confidence
        );
        assert!(
            ids.contains(&alt.id.as_str()),
            "the alternative {} must point back to a real hypothesis",
            alt.id
        );
    }

    // ⑤ API 面同样可见（`status` → `hypotheses`）
    let root = store_for("uc-02");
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
    assert!(
        status.hypotheses.len() >= 2,
        "the API status response must expose primary + alternative hypotheses"
    );
    assert_eq!(
        status.hypotheses.iter().filter(|h| h.is_primary).count(),
        1,
        "the API status response must expose exactly one primary hypothesis"
    );

    write_report(
        "ST-UC-02",
        "partial",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: >=2 hypotheses with exactly one primary; every confidence normalized; primary outranks every alternative; alternatives_summary non-empty and each id points back to a real hypothesis; same on the API status surface",
            "NOT covered: PER-HYPOTHESIS evidence/alternative fields (HypothesisSummary carries no such fields; evidence and alternatives are only exposed at run level via Explanation)",
            "deviation: the product CLI wires no providers => the degraded path yields a single rule-fallback hypothesis, so '1 primary + >=1 alternative' is structurally unreachable on the CLI path",
        ],
    );
}

// ============================================================
// UC-03：物理验证闭环
// ============================================================

/// **UC-03-E2E**：对 Rig Hypothesis 执行 Motion Probe + 仿真校验，产出
/// `ValidationReport`，**失败驱动重排序**。
///
/// **本用例断言**：
/// ① **逐候选**留痕：每个候选各有一份 `ValidationReport`，且 `hypothesis_id`
///    归属真实候选、未被跳过；
/// ② 报告含 **MVP 三项**（`penetration` / `stretching_score` /
///    `joint_instability_score`）且量纲归一；
/// ③ **fail 假设 `final_confidence` 降权**：被物理否决的候选，其置信度
///    **低于**否决前的自报值；
/// ④ **rank 靠后**：被否决候选的 `rank` **大于**被采用候选的 `rank`。
///
/// **为什么自带物理端口替身**：Mock 的物理预置是**场景级**的
/// （`UAI-MOCK-001` §C.2 无 per-candidate 字段）⇒ 场景级预置下**所有**候选
/// 同生共死 ⇒「否决**某一条** ⇒ 它的 rank 靠后」**不可判定**。
/// 本用例因此用**按候选区分**的端口替身（`SelectivePhysics`）——
/// 这正是 `UAI-POC-EXIT-004`「对应假设 rank 靠后」的可判定形态。
///
/// **本用例不覆盖**：「每个假设都含报告」只在**全部候选都被验证**时成立
/// —— 候选循环在第一个「物理通过 / 未参与」的候选处**即采用并返回**
/// （`uai-core/src/pipeline.rs`）⇒ 被验证的候选数 **≤** 候选总数
/// （该口径已登记于 **B-58**）。
#[test]
fn st_uc03_physics_veto_demotes_hypothesis_and_keeps_reports() {
    let started = Instant::now();
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("llm scenario");
    let vector = MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("vector scene");
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("graph scene");
    // 否决 **主假设** `h1`（Mock 的 `normal` 场景：h1 主 0.9 / h2 备选 0.4）
    let physics = SelectivePhysics {
        vetoed_id: "h1".to_string(),
    };
    let providers = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        vector: Some(&vector),
        graph: Some(&graph),
    };

    let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must load");
    let out = run_pipeline_with(&input, &PipelineConfig::default(), &providers)
        .expect("pipeline must succeed");

    // ① 逐候选留痕
    let ids: Vec<&str> = out.hypotheses.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(
        out.validations.len(),
        out.hypotheses.len(),
        "every candidate must carry its own validation report in this scenario"
    );
    for report in &out.validations {
        assert!(
            ids.contains(&report.hypothesis_id.as_str()),
            "report {} must belong to a real candidate",
            report.hypothesis_id
        );
        assert!(
            !report.validation_skipped,
            "report {} must not be skipped (physics did run)",
            report.hypothesis_id
        );
        // ② MVP 三项
        assert!(
            (0.0..=1.0).contains(&report.metrics.stretching_score),
            "stretching_score must be normalized"
        );
        assert!(
            (0.0..=1.0).contains(&report.metrics.joint_instability_score),
            "joint_instability_score must be normalized"
        );
    }

    // 否决事实与通过事实**分别**可判定
    let vetoed_report = out
        .validations
        .iter()
        .find(|r| r.hypothesis_id == "h1")
        .expect("the vetoed candidate must have a report");
    assert_eq!(
        vetoed_report.overall_pass,
        Some(false),
        "the vetoed candidate must carry a real rejection"
    );
    assert!(
        vetoed_report.metrics.penetration,
        "the vetoed candidate must report penetration"
    );
    assert!(
        !vetoed_report.failure_reasons.is_empty(),
        "a rejected candidate must state why"
    );
    let adopted_report = out
        .validations
        .iter()
        .find(|r| r.hypothesis_id == "h2")
        .expect("the adopted candidate must have a report");
    assert_eq!(
        adopted_report.overall_pass,
        Some(true),
        "the adopted candidate must carry a real pass"
    );

    // ③ ④ 降权 ＋ rank 靠后
    let vetoed = out
        .hypotheses
        .iter()
        .find(|h| h.id == "h1")
        .expect("the vetoed hypothesis must remain in the list");
    let adopted = out
        .hypotheses
        .iter()
        .find(|h| h.id == "h2")
        .expect("the adopted hypothesis must exist");
    assert!(
        vetoed.confidence < 0.9,
        "a physics-vetoed hypothesis must be demoted below its self-reported confidence: {}",
        vetoed.confidence
    );
    assert!(
        adopted.confidence > vetoed.confidence,
        "the adopted hypothesis must outrank the vetoed one: {} vs {}",
        adopted.confidence,
        vetoed.confidence
    );
    let vetoed_rank = vetoed.rank.expect("the vetoed hypothesis must be ranked");
    let adopted_rank = adopted.rank.expect("the adopted hypothesis must be ranked");
    assert!(
        vetoed_rank > adopted_rank,
        "a physics-vetoed hypothesis must rank behind the adopted one: {vetoed_rank} vs {adopted_rank}"
    );
    assert!(
        adopted.is_primary,
        "the adopted hypothesis must be the primary one"
    );

    write_report(
        "ST-UC-03",
        "pass",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: one validation report per candidate (hypothesis_id traced, not skipped); MVP three metrics normalized; the vetoed candidate carries Some(false)+penetration+failure reasons while the adopted one carries Some(true)",
            "asserted: the physics-vetoed hypothesis is demoted below its self-reported confidence and ranks behind the adopted hypothesis (UAI-POC-EXIT-004)",
            "deviation: a per-candidate physics stub is required (the mock preset is scenario-level, so 'veto THIS candidate' is undecidable with it)",
            "NOT covered: 'every hypothesis has a report' holds only when every candidate is validated (the candidate loop adopts-and-returns at the first pass) — see B-58",
        ],
    );
}

// ============================================================
// UC-04：相似结构检索（Vector + Graph）
// ============================================================

/// **UC-04-E2E**：Vector + Graph 联合检索，找出相似历史结构。
///
/// **本用例断言**：
/// ① 检索产出 **Top-K** 候选（`PipelineConfig::top_k` = 5）；
/// ② 每个候选含 `pattern_ref` / `vector_similarity` / `graph_match_score`
///    三项字段，且分值归一；
/// ③ 图阶段**确有贡献**（至少一个候选带 `graph_match_score`）；
/// ④ **Vector 检索在 Graph 之前调用** —— 由**端口级间谍**
///    （`SpyVectorStore` / `SpyGraphStore`）记录调用顺序断言，
///    这是该期望**唯一可观测**的形态（阶段轨迹里 Vector 与 Graph 同属阶段 5，
///    **不**分先后）。
///
/// **前置条件的落实**：规格要求「Mock Vector Store 预置 ≥ 5 候选、
/// Mock Graph Store 预置 ≥ 3 关系模式」，而仓内 YAML 的 `vector` / `graph`
/// 场景只预置了 **2** / **1** 条 ⇒ 本用例按规格**现场构造**满足前置条件的
/// 场景配置（`ScenarioConfig` ＋ `MockVectorStore::with_config` /
/// `MockGraphStore::with_config`），使前置条件**真实成立**而非降级。
///
/// **本用例不覆盖**：「**每个 Part 节点**的 `similar_patterns` 非空」——
/// `Region`（`uai-core/src/partition.rs`）**没有** `similar_patterns` 字段，
/// 相似候选只在**管线级**（`PipelineOutput.similar_patterns`）可观测 ⇒
/// 已登记为未闭合缺口（BACKLOG）。
#[test]
fn st_uc04_similarity_retrieval_returns_topk_candidates_vector_before_graph() {
    let started = Instant::now();

    // 前置条件：≥5 个向量候选 ＋ ≥3 个图关系模式
    let vector_candidates: Vec<ScoredRef> = (0..5)
        .map(|i| ScoredRef {
            reference: format!("ref-{i}"),
            score: 0.9 - (i as f32) * 0.1,
        })
        .collect();
    let graph_matches: Vec<ScoredRef> = (0..3)
        .map(|i| ScoredRef {
            reference: format!("ref-{i}"),
            score: 0.8 - (i as f32) * 0.1,
        })
        .collect();
    let log: CallLog = Arc::new(Mutex::new(Vec::new()));
    let spy_vector = SpyVectorStore {
        inner: MockVectorStore::with_config(
            "uc-04",
            ScenarioConfig {
                preset_candidates: Some(vector_candidates),
                ..ScenarioConfig::default()
            },
        ),
        log: Arc::clone(&log),
    };
    let spy_graph = SpyGraphStore {
        inner: MockGraphStore::with_config(
            "uc-04",
            ScenarioConfig {
                preset_matches: Some(graph_matches),
                ..ScenarioConfig::default()
            },
        ),
        log: Arc::clone(&log),
    };
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("llm scenario");
    let physics =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_pass").expect("physics scene");
    let providers = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        vector: Some(&spy_vector),
        graph: Some(&spy_graph),
    };

    let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must load");
    let cfg = PipelineConfig::default();
    let out = run_pipeline_with(&input, &cfg, &providers).expect("pipeline must succeed");

    // ① Top-K
    assert!(
        !out.similar_patterns.is_empty(),
        "the retrieval stage must return candidates"
    );
    assert!(
        out.similar_patterns.len() <= cfg.top_k,
        "the candidate count must not exceed top_k: {} > {}",
        out.similar_patterns.len(),
        cfg.top_k
    );
    assert!(
        out.similar_patterns.len() >= 3,
        "the graph preset alone contributes 3 distinct candidates, so at least 3 must survive: {}",
        out.similar_patterns.len()
    );

    // ② 三项字段齐全 ＋ 归一
    for pattern in &out.similar_patterns {
        assert!(
            !pattern.pattern_ref.is_empty(),
            "a candidate must carry a pattern_ref"
        );
        assert!(
            (0.0..=1.0).contains(&pattern.vector_similarity),
            "vector_similarity must be normalized: {}",
            pattern.vector_similarity
        );
        assert!(
            !pattern.source_instance_id.is_empty(),
            "a candidate must carry a source_instance_id"
        );
        if let Some(graph_score) = pattern.graph_match_score {
            assert!(
                (0.0..=1.0).contains(&graph_score),
                "graph_match_score must be normalized: {graph_score}"
            );
        }
    }

    // ③ 图阶段确有贡献
    assert!(
        out.similar_patterns
            .iter()
            .any(|p| p.graph_match_score.is_some()),
        "the graph stage must contribute a graph_match_score to at least one candidate"
    );

    // ④ Vector 先于 Graph（端口级调用顺序）
    let calls = log.lock().expect("log lock").clone();
    let vector_at = calls
        .iter()
        .position(|c| *c == "vector")
        .expect("the vector port must have been called");
    let graph_at = calls
        .iter()
        .position(|c| *c == "graph")
        .expect("the graph port must have been called");
    assert!(
        vector_at < graph_at,
        "vector retrieval must be invoked before graph matching: {calls:?}"
    );

    write_report(
        "ST-UC-04",
        "partial",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: Top-K bounded candidate list; every candidate carries pattern_ref / vector_similarity / source_instance_id and a normalized graph_match_score when present; the graph stage demonstrably contributes",
            "asserted: the vector port is invoked BEFORE the graph port (port-level spy) — the only observable form of that expectation, since both live inside stage 5 of the stage timeline",
            "the spec's preconditions (>=5 vector candidates / >=3 graph patterns) are constructed on the fly: the in-repo YAML presets only hold 2 / 1",
            "NOT covered: 'similar_patterns on EVERY Part node' — Region carries no such field; similar candidates are observable only at pipeline level",
        ],
    );
}

// ============================================================
// UC-05：人工修正录入 + Experience 回写
// ============================================================

/// **UC-05-E2E**：Artist 修正 AI 判断，系统记录修正原因与结果。
///
/// **本用例断言**（三条期望逐条）：
/// ① `CorrectionRecord` 写入 Experience Graph —— 经**产品 CLI** 的
///    `uai correct` 写入、**产品 CLI** 的 `uai corrections` 查回；
/// ② `reason_tags` 记录结构化原因标签（规格示例 `joint_position_off`）；
/// ③ `physics_score_at_correction` 关联 —— 记录的 `physics_score` 落在 `[0,1]`，
///    且当该假设**确有**物理验证报告时，取值即该报告的物理得分
///    （无报告时退化为中性先验 `0.5`，本用例**不**断言其等于某个物理值）。
///
/// **本用例不覆盖**：记录的 `physics_score` 与**管线级**物理报告的**逐字**一致性
/// —— 该场景下主假设 `h2` 已被物理否决（否决 ⇒ `physics_score` = 0.0），
/// 而被记录的是 `h1`（其报告不存在于 `validations` 中，因采用即停）⇒
/// 取中性先验 `0.5`。此为**实现口径**，非缺陷登记项。
#[test]
fn st_uc05_human_correction_is_written_into_experience_graph() {
    let started = Instant::now();
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("llm scenario");
    let physics =
        MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_pass").expect("physics scene");
    let providers = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        ..PipelineProviders::default()
    };

    // 先造一个已完成的 run（`correct` 要求目标假设存在于某个已完成 run 的产物里）
    let root = store_for("uc-05");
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

    // ① 写入：**产品 CLI** `uai correct`
    let root_s = root.display().to_string();
    let corrected = cli_json(&[
        "correct",
        &hypothesis_id,
        "--value",
        "{\"joint_limit\": 0.35}",
        "--reason-tag",
        "joint_position_off",
        "--store",
        &root_s,
        "--json",
    ]);
    let correction_id = corrected["data"]["correction_id"]
        .as_str()
        .expect("the CLI must return a correction_id");
    assert!(
        correction_id.starts_with("cor_"),
        "a correction id must be prefixed with 'cor_': {correction_id}"
    );
    assert_eq!(
        corrected["data"]["accepted"], true,
        "the CLI must echo the acceptance back"
    );

    // ② ③ 查询：**产品 CLI** `uai corrections`
    let listed = cli_json(&["corrections", "--store", &root_s, "--json"]);
    assert_eq!(
        listed["data"]["total"], 1,
        "the Experience Graph must hold exactly one correction"
    );
    let record = &listed["data"]["records"][0];
    assert_eq!(
        record["target_id"],
        hypothesis_id.as_str(),
        "the record must point at the corrected hypothesis"
    );
    let reason_tags = record["reason_tags"]
        .as_array()
        .expect("reason_tags must be an array");
    assert!(
        reason_tags.iter().any(|t| t == "joint_position_off"),
        "the structured reason tag must be recorded: {reason_tags:?}"
    );
    let physics_score = record["physics_score"]
        .as_f64()
        .expect("physics_score must be a number");
    assert!(
        (0.0..=1.0).contains(&physics_score),
        "physics_score must be a normalized score: {physics_score}"
    );

    // 落盘：重开 store 后记录仍在（证明是「存储」而非仅内存）
    let reopened = RunStore::open(root.as_path()).expect("store must reopen");
    let records = reopened.experience().records();
    assert_eq!(records.len(), 1, "the correction must survive a reopen");
    assert_eq!(records[0].target_id, hypothesis_id);
    assert!(
        records[0]
            .reason_tags
            .contains(&"joint_position_off".to_string()),
        "the in-process record must carry the same reason tag"
    );

    write_report(
        "ST-UC-05",
        "pass",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: the product CLI 'uai correct' writes a CorrectionRecord (cor_* id, accepted echoed) and the product CLI 'uai corrections' reads it back",
            "asserted: reason_tags carries the structured tag 'joint_position_off'; physics_score is normalized; the record survives a store reopen",
            "NOT covered: the exact equality between physics_score and the pipeline-level physics report (the corrected hypothesis has no report of its own -> neutral prior 0.5)",
        ],
    );
}

// ============================================================
// UC-08：置信度与解释查询
// ============================================================

/// **UC-08-E2E**：Artist 查询某关节判断的证据、置信度、备选假设。
///
/// **本用例断言**：
/// ① 每个 `joint_candidate` 带归一 `confidence` 与**结构化联合证据**
///    （瓶颈分量 ＋ 关节性分量），且联合证据置信度与假设置信度**一致**；
/// ② **正负证据分别列出**（`UAI-FR-CONF-002`）：`positive_evidence` 与
///    `negative_evidence` 是**两个独立列表**且**互斥**（同一句话不会同时
///    出现在正证据与负证据里）；
/// ③ 备选假设摘要非空，且每条摘要可回指真实假设；
/// ④ 结论理由（`reason`）非空；
/// ⑤ 物理验证结果（`validation_result`）存在。
///
/// **本用例不覆盖**：「**每个** `joint_candidate` 含 `alternative` / `reason` /
/// `validation_result`」—— `JointHypothesis` 只有 `id` / `position` / `axis` /
/// `dof` / `confidence` / `evidence`（`uai-core/src/joint.rs`）⇒ 这三项只在
/// **运行级** `Explanation` 里存在（对应主假设）⇒ 该粒度差如实登记（BACKLOG）。
#[test]
fn st_uc08_confidence_explanation_separates_positive_and_negative_evidence() {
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

    // ① 逐关节候选：置信度 ＋ 结构化证据
    assert!(
        !out.joint_candidates.is_empty(),
        "joint candidates must be exposed on the output surface"
    );
    for cand in &out.joint_candidates {
        assert!(
            (0.0..=1.0).contains(&cand.confidence),
            "joint candidate confidence must be normalized: {}",
            cand.confidence
        );
        assert!(
            (0.0..=1.0).contains(&cand.evidence.bottleneck_score),
            "bottleneck_score must be normalized"
        );
        assert!(
            (0.0..=1.0).contains(&cand.evidence.articulation_score),
            "articulation_score must be normalized"
        );
        assert!(
            (cand.evidence.confidence - cand.confidence).abs() < 1e-6,
            "the joint-evidence confidence must equal the hypothesis confidence: {} vs {}",
            cand.evidence.confidence,
            cand.confidence
        );
    }

    let explanation = &out.confidence;

    // ② 正负证据分别列出（且互斥）
    assert!(
        !explanation.positive_evidence.is_empty(),
        "the explanation must list positive evidence"
    );
    for item in &explanation.positive_evidence {
        assert!(
            !explanation.negative_evidence.contains(item),
            "an item must not be listed as both positive and negative evidence: {item}"
        );
    }

    // ③ 备选假设摘要
    assert!(
        !explanation.alternatives_summary.is_empty(),
        "the explanation must list alternative hypotheses"
    );
    let ids: Vec<&str> = out.hypotheses.iter().map(|h| h.id.as_str()).collect();
    for alt in &explanation.alternatives_summary {
        assert!(
            ids.contains(&alt.id.as_str()),
            "the alternative {} must point back to a real hypothesis",
            alt.id
        );
    }

    // ④ 结论理由
    assert!(
        !explanation.reason.is_empty(),
        "the explanation must state a reason"
    );

    // ⑤ 物理验证结果
    assert!(
        explanation.validation_result.is_some(),
        "the explanation must carry the physics validation result"
    );
    let validation = explanation
        .validation_result
        .as_ref()
        .expect("the validation result must exist");
    assert_eq!(
        validation.overall_pass,
        Some(true),
        "the physics_pass scenario must be reflected in the explanation"
    );

    write_report(
        "ST-UC-08",
        "partial",
        started.elapsed().as_secs_f64() * 1000.0,
        &[
            "asserted: every joint candidate carries a normalized confidence and a structured joint evidence whose confidence matches the hypothesis confidence",
            "asserted: positive and negative evidence are listed in two separate, mutually exclusive lists (UAI-FR-CONF-002); alternatives_summary non-empty and traceable to real hypotheses; reason non-empty; validation_result present",
            "NOT covered: PER-JOINT-CANDIDATE alternative / reason / validation_result — JointHypothesis carries only id/position/axis/dof/confidence/evidence, so those three live at run level (Explanation) only",
        ],
    );
}

// ============================================================
// UC-09：批量资产处理（≥ 10）
// ============================================================

/// **UC-09-E2E**：Pipeline 工程师批量提交资产，异步获取结构与 Rig 结果。
///
/// **本用例断言**：
/// ① **10 个 `run_id` 返回**（进程内 `batch_submit` 与**产品 CLI**
///    `uai batch-submit` 两条路径各自断言），且**互不相同**；
/// ② 每个 run **完成**（`RunState::Completed`）且产出非空结构结果
///    （Part Graph ＋ 假设）；
/// ③ **无资产丢失**：返回的资产集合与提交的资产集合**逐条相等**；
/// ④ **总耗时 < 30 min**（`PoC` ＋ Mock Provider 的规格口径）。
///
/// **关于「无 OOM」**：无法直接断言 ⇒ 以「全部 run 到达终态且无失败」
/// 作为可判定的等价观测（进程崩溃/OOM 会导致用例无法完成）。
///
/// **前置条件的落实**：规格要求「≥ 10 个 `.obj` fixture」⇒ 进程内路径取
/// 仓内**全部** `.obj` 夹具（顶层 5 ＋ `edge_cases/` 13 ＋ `counterexamples/` 1）；
/// 产品 CLI 路径取 `tests/fixtures/edge_cases/`（**13** 份 `.obj`）。
/// **注意**：CLI 的 `batch-submit` 用 `read_dir`（**不递归**）
/// ⇒ 该目录下的 13 份即为它能看到的全部。
#[test]
fn st_uc09_batch_submit_ten_assets_yields_ten_run_ids() {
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

    // ---- ① 进程内：batch_submit ----
    let fixtures = collect_obj_fixtures();
    assert!(
        fixtures.len() >= 10,
        "UC-09 requires 10+ assets, found {}",
        fixtures.len()
    );
    let root = store_for("uc-09");
    let mut store = RunStore::open(root.as_path()).expect("store must open");
    let requests: Vec<SubmitRequest> = fixtures
        .iter()
        .map(|p| SubmitRequest {
            asset_content_ref: p.display().to_string(),
            asset_type: Some(AssetType::StaticMesh),
            processing_options: None,
        })
        .collect();
    let results = store.batch_submit(&requests, &providers);
    let mut run_ids = Vec::new();
    for (path, result) in fixtures.iter().zip(results) {
        let response = result.unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        run_ids.push(response.run_id);
    }
    assert!(
        run_ids.len() >= 10,
        "at least 10 runs must be returned, got {}",
        run_ids.len()
    );
    let mut distinct = run_ids.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(
        distinct.len(),
        run_ids.len(),
        "every run_id must be distinct"
    );

    // ② 每个 run 完成 ＋ 产出非空
    for run_id in &run_ids {
        let status = store
            .status(&StatusRequest {
                run_id: run_id.clone(),
            })
            .expect("status must resolve");
        assert_eq!(
            status.status,
            RunState::Completed,
            "{run_id}: every batched run must complete"
        );
        assert!(
            status
                .structural_part_graph
                .as_ref()
                .is_some_and(|g| !g.regions.is_empty()),
            "{run_id}: every batched run must produce a non-empty part graph"
        );
        assert!(
            !status.hypotheses.is_empty(),
            "{run_id}: every batched run must produce hypotheses"
        );
    }

    // ---- ①③ 产品 CLI：uai batch-submit ----
    let cli_dir = fixture("edge_cases").display().to_string();
    let cli_store = store_for("uc-09-cli");
    let cli_store_s = cli_store.display().to_string();
    let cli = cli_json(&["batch-submit", &cli_dir, "--store", &cli_store_s, "--json"]);
    let items = cli["data"]
        .as_array()
        .expect("the CLI must return an array");
    assert!(
        items.len() >= 10,
        "the CLI must return at least 10 batch items, got {}",
        items.len()
    );
    let mut cli_run_ids: Vec<String> = Vec::new();
    let mut cli_paths: Vec<String> = Vec::new();
    for item in items {
        assert_eq!(
            item["ok"], true,
            "every batched asset must be accepted: {}",
            item["path"]
        );
        let run_id = item["run_id"]
            .as_str()
            .expect("every accepted item must carry a run_id");
        cli_run_ids.push(run_id.to_string());
        cli_paths.push(
            item["path"]
                .as_str()
                .expect("every item must carry its asset path")
                .to_string(),
        );
    }
    let mut cli_distinct = cli_run_ids.clone();
    cli_distinct.sort();
    cli_distinct.dedup();
    assert_eq!(
        cli_distinct.len(),
        cli_run_ids.len(),
        "every CLI run_id must be distinct"
    );

    // ③ 无资产丢失：CLI 返回的资产集合 == 目录内的 .obj 集合
    let mut expected: Vec<String> = std::fs::read_dir(fixture("edge_cases"))
        .expect("the edge_cases dir must be readable")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("obj"))
        .map(|p| p.display().to_string())
        .collect();
    expected.sort();
    let mut reported = cli_paths.clone();
    reported.sort();
    assert_eq!(
        reported, expected,
        "the CLI must report every .obj asset of the directory exactly once"
    );

    // ④ 总耗时 < 30 min
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    assert!(
        elapsed_ms < 30.0 * 60.0 * 1000.0,
        "the whole batch must finish within 30 minutes, took {elapsed_ms} ms"
    );

    write_report(
        "ST-UC-09",
        "pass",
        elapsed_ms,
        &[
            "asserted: >=10 assets batch-submitted in-process yield >=10 distinct run_ids, every run reaches RunState::Completed with a non-empty part graph and hypotheses",
            "asserted: the product CLI 'uai batch-submit' returns >=10 accepted items with distinct run_ids, and the reported asset set equals the directory's .obj set exactly (no asset lost)",
            "asserted: total elapsed time stays under 30 minutes (the PoC + Mock Provider budget)",
            "NOT covered: 'no OOM' cannot be asserted directly; it is observed indirectly (every run reaches a terminal state and the batch process survives)",
        ],
    );
}
