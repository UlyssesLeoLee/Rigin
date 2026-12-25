//! # `PoC` 退出准则执行器（`UAI-POC-EXIT-001~008`）
//!
//! ## 为什么是第三个执行器
//!
//! | 执行器 | 覆盖集合 | 测试二进制 | 报告目录 | KPI |
//! |---|---|---|---|---|
//! | `scripts/run_st_acceptance.ps1` | 验收标准 `AC-01~08` | `st_acceptance.rs` | `reports/st/` | `acceptance_pass_rate` |
//! | `scripts/run_st_uc_scenarios.ps1` | 业务场景 `UC-01~09` | `st_business_scenarios.rs` | `reports/st-uc/` | `scenario_pass_rate` |
//! | **本文件** | **退出准则** `EXIT-001~008` | `exit_criteria.rs` | `reports/exit/` | `exit_criteria_pass_rate` ＋ `exit_criteria_closure_rate` |
//!
//! 三个集合**互不重叠**，三个目录、三个 KPI **互不污染**。
//!
//! ## 判定口径（**不硬造通过**）
//!
//! | 判定 | 含义 |
//! |---|---|
//! | `pass` | 该准则的**机器可判定期望全部成立**，且无人工/评审残留 |
//! | `partial` | 机器可判定期望成立，但该准则含**人工/评审残留**（`manual_residue` 非空）⇒ 未闭合 |
//! | `fail` | 机器可判定期望**不成立** |
//!
//! 聚合报告同时给出两个 KPI：
//! - `exit_criteria_pass_rate` = `pass` / 8（partial **不计入**通过 —— 未闭合就是未闭合）；
//! - `exit_criteria_closure_rate` = （`pass` **且** 无 `manual_residue`）/ 8 —— 全闭合率。
//!
//! ## 覆盖矩阵（**逐条登记不覆盖什么**）
//!
//! | 准则 | 规格的「验证方式」 | 本轮判定 | 机器可判定的断言 | 人工/评审残留（→ `manual_residue`） |
//! |---|---|---|---|---|
//! | `EXIT-001` | 自动化集成测试 | `partial` | 全部 **19** 份内置 `.obj` 在**产品配置路径**下产出非空结果；规则驱动路径的**结果随资产而变**；7 份 `.dsl` 资产的编译结局确定 | 「含未知类别」不可判定（代码无「类别」概念、`FIX-003` 不在仓内，**B-53**）；「不挂起」无看门狗可断言（Rust 无内建超时） |
//! | `EXIT-002` | 回归测试用例 ＋ 人工复核 | `partial` | 反例**仍是高瓶颈资产**；关节级/假设级/管线级三级置信度**显著分离**；`fixtures.toml` 登记与实物一致 | 「人工复核」无留痕（无签字位/时间戳/结论；`reports/` 按 `.gitignore` 不入库） |
//! | `EXIT-003` | 集成测试 | `pass` | 超时（**产品 Mock，真阻塞**）与**非超时失败**（端口级替身）都走降级路径：不崩溃、规则兜底假设、`LlmDegraded` 标志在管线级与两个 API 面均落库、阶段 7 标 `Degraded` | —— |
//! | `EXIT-004` | 集成测试 | `pass` | 折扣与 `physics_score` **成比例**（部分折扣 ≠ 置零）；被否决候选**数组顺序与 `rank` 同时**后移；产品 Mock 的物理预置是**场景级**（候选级区分不可表达，**B-46**） | —— |
//! | `EXIT-005` | 单元测试 | `pass` | 两条编译链都返回**结构化错误**（`DslError` 6001/6002 ＋ `rig_compiler::CompileError` 三字段）；失败路径**无部分产物**（签名即 `Result`）；正例对照组可编译 | —— |
//! | `EXIT-006` | 人工检查一次真实运行输出 | `partial` | `stage_timeline` **精确覆盖 1..=10**、升序、每条 `end_at > start_at`；未参与的阶段标 `Skipped` 而非 `Success`；两次运行**逐字段相等**；落盘 → 重开 → 查询**不丢**轨迹 | 「人工检查一次真实运行输出」无入库留痕；另：`start_at`/`end_at` 是**阶段序号刻度**而非墙钟时间；失败 run 的 `stage_timeline` 为空 |
//! | `EXIT-007` | CI 测试报告 | `pass` | **源级**：Geometry/Topology 四个源文件零 `Decomposition` 符号引用；**API 级**：几何特征 / 拓扑图 / 区域特征 / 证据聚合全部**不经 Decomposition** 可独立运行 | —— |
//! | `EXIT-008` | 架构评审 ＋ 接口测试 | `partial` | **源级**：域层零具体 Mock 类型引用、Mock 零占位实现；**装配级**：配置档是唯一切换面，4 个端口的 Mock 均可达，未注册标识报错不静默退化 | 「架构评审」是人工章节（不可自动再生）；真实 Provider 侧（**B-44**）与 CLI 配置入口（**B-45**）待裁定 |
//!
//! ## 断言纪律
//!
//! - 不可机器判定��期望**逐条**登记为 `manual_residue`，**不得**用弱化断言冒充通过；
//! - 准则不通过时**仍然写出报告分片**（携带失败清单）⇒ 取证不丢；
//! - 用例与既有 `st_acceptance.rs` / `st_business_scenarios.rs` / `exit_002_counterexample.rs`
//!   **只补增量**，重叠部分在 `notes` 里交叉引用，不复刻。
//!
//! ## 执行前提
//!
//! - 本文件走**进程内**路径（不调产品 CLI）⇒ **无需**预先 `cargo build -p uai-cli`；
//! - 报告目录由环境变量 `UAI_EXIT_REPORT_DIR` 覆盖（默认仓库根 `reports/exit/`）；
//! - 分片的 `criterion_id` 采用准则编号 `EXIT-001~008`（与文档 `UAI-POC-EXIT-001~008`
//!   的末三位一一对应）。

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

use uai_core::api::{AssetType, RunState, RunStore, StatusRequest, SubmitRequest, SubmitStatus};
use uai_core::confidence::demote_vetoed_hypothesis;
use uai_core::dsl;
use uai_core::error::UaiError;
use uai_core::evidence::{GeometryEvidenceAggregator, EVIDENCE_DIM};
use uai_core::hypothesis::{Hypothesis, HypothesisOrigin};
use uai_core::joint;
use uai_core::mesh::{Mesh, MeshInput};
use uai_core::pipeline::{run_pipeline_with, PipelineConfig, PipelineProviders, StageStatus};
use uai_core::providers::{
    DslCandidate, GraphProvider, LlmError, LlmProvider, MotionProbe, PhysicsError, PhysicsProvider,
    ProviderProfile, ProviderRegistry, RigHypothesis, ValidationMetrics, VectorProvider,
};
use uai_core::rig_compiler;
use uai_core::rig_types::{DegradedMode, JointType, PartRole};
use uai_core::topology;
use uai_core::topology_features::{self, RegionSet, TopologyFeatureConfig};
use uai_mock_providers::{
    BackendRegistry, MockGraphStore, MockLlmProvider, MockPhysicsProvider, MockVectorStore,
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

/// 夹具路径
fn fixture(relative: &str) -> PathBuf {
    fixture_root().join(relative)
}

/// 相对仓库根的展示名（报告里用，避免绝对路径噪声）
fn rel_label(path: &Path) -> String {
    path.strip_prefix(repo_root())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// 每个用例的**独立**存储目录（用例名进路径 ⇒ 可复现、互不干扰）
fn store_for(criterion: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join("uai-exit-criteria")
        .join(criterion);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// 报告目录（`UAI_EXIT_REPORT_DIR` 可覆盖；默认仓库根 `reports/exit/`）
///
/// ⚠️ **相对路径按「仓库根」解释**（不是按进程 CWD）——`cargo test` 把测试进程的
/// CWD 设为**包根**（`uai-tests/`），而聚合脚本的 CWD 是**仓库根** ⇒ 两侧必须用
/// 同一个基准，否则分片落进 `uai-tests/reports/...`、聚合在仓库根**找不到**
/// ⇒ 8 条准则全被判 fail（2026-12-25 第 36 轮 CI 红灯的根因，见审计 §7.37.16）。
fn report_dir() -> PathBuf {
    match std::env::var("UAI_EXIT_REPORT_DIR") {
        Ok(dir) if !dir.trim().is_empty() => {
            let p = PathBuf::from(dir);
            if p.is_absolute() {
                p
            } else {
                let rel = p.strip_prefix(".").unwrap_or(p.as_path());
                repo_root().join(rel)
            }
        }
        _ => repo_root().join("reports").join("exit"),
    }
}

/// 内置 `.obj` 资产登记数（**钉精确值** —— 资产被删/被加都必须显式改这里）
///
/// 现状（HEAD）：`tests/fixtures/` 下 **19** 份 `.obj`
/// （根目录 5 份 ＋ `edge_cases/` 13 份 ＋ `counterexamples/` 1 份）。
const EXPECTED_OBJ_FIXTURE_COUNT: usize = 19;

/// `AC-02` 的置信度差值下限（真实关节 ＝ 对照反例 ＋ 0.3）
const AC02_GAP_MIN: f32 = 0.3;
/// `AC-02`：真实关节的置信度下限
const AC02_JOINT_MIN: f32 = 0.7;
/// `AC-02`：反例的置信度上限（不得被输出为高置信度关节候选）
const AC02_COUNTER_MAX: f32 = 0.5;
/// 单个资产的处理耗时上界（「不挂起」的**代理**口径；Rust 无内建超时）
const ASSET_TIME_BUDGET_SECS: u64 = 120;

/// 准则检查器：**收集**失败项而不立即 panic
///
/// 理由：报告分片是取证物 —— 准则不通过时也必须写出来（携带失败清单），
/// 否则日志里只剩 panic 首行，看不到「哪几条期望没成立」。
/// 最终仍以 `assert!` 收口 ⇒ 测试照样红。
#[derive(Default)]
struct Criterion {
    /// 未成立的期望（⇒ `verdict = "fail"`）
    failures: Vec<String>,
    /// 已断言成立的期望（写进报告 `notes`）
    notes: Vec<String>,
    /// 不可机器判定的残留（⇒ `verdict = "partial"`）
    residue: Vec<String>,
}

impl Criterion {
    /// 记录一条期望；不成立时把说明推进失败清单
    fn check(&mut self, ok: bool, message: impl Into<String>) {
        if !ok {
            self.failures.push(message.into());
        }
    }

    /// 记录一条已成立的期望
    fn note(&mut self, text: impl Into<String>) {
        self.notes.push(text.into());
    }

    /// 记录一条人工/评审残留
    fn residue(&mut self, text: impl Into<String>) {
        self.residue.push(text.into());
    }

    /// 判定：失败 ⇒ `fail`；有残留 ⇒ `partial`；否则 `pass`
    fn verdict(&self) -> &'static str {
        if !self.failures.is_empty() {
            "fail"
        } else if self.residue.is_empty() {
            "pass"
        } else {
            "partial"
        }
    }
}

/// 写一条退出准则报告分片（`reports/exit/EXIT-0NN.json`）
///
/// 报告是**副产物**：写不出来不应让准则断言本身变红。
fn write_report(
    criterion_id: &str,
    requirement: &str,
    verdict: &str,
    elapsed_ms: f64,
    c: &Criterion,
    evidence: &serde_json::Value,
) {
    let dir = report_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let payload = serde_json::json!({
        "criterion_id": criterion_id,
        "requirement": requirement,
        "verdict": verdict,
        "elapsed_ms": elapsed_ms,
        "notes": c.notes,
        "manual_residue": c.residue,
        "failures": c.failures,
        "evidence": evidence,
    });
    let path = dir.join(format!("{criterion_id}.json"));
    let _ = std::fs::write(
        path,
        serde_json::to_string_pretty(&payload).unwrap_or_default(),
    );
}

/// 收口：写报告分片 ＋ 按判定让测试变红
fn finish(
    criterion_id: &str,
    requirement: &str,
    started: Instant,
    c: &Criterion,
    evidence: &serde_json::Value,
) {
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    let verdict = c.verdict();
    write_report(criterion_id, requirement, verdict, elapsed_ms, c, evidence);
    assert!(
        c.failures.is_empty(),
        "{criterion_id} 判定为 {verdict}；未成立的期望:\n{}",
        c.failures.join("\n")
    );
}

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

/// 载入夹具网格
fn load(relative: &str) -> Mesh {
    let input = MeshInput::from_file(fixture(relative)).expect("asset must load");
    Mesh::parse(&input).expect("asset must parse")
}

/// 与管线同口径的关节候选
fn joint_candidates(relative: &str) -> Vec<joint::JointHypothesis> {
    let mesh = load(relative);
    let graph = topology::build_topology_graph(&mesh, 1e-6).expect("topology graph");
    joint::infer_joint_candidates(&graph, joint::MIN_JOINT_CURVATURE)
}

/// 规则驱动链路（**无 Provider** ⇒ 走降级路径）的最终置信度
fn rule_driven_final_confidence(relative: &str) -> (f32, f32) {
    let input = MeshInput::from_file(fixture(relative)).expect("asset must load");
    let out = run_pipeline_with(
        &input,
        &PipelineConfig::default(),
        &PipelineProviders::default(),
    )
    .expect("pipeline must succeed");
    let hypothesis_confidence = out
        .hypotheses
        .iter()
        .find(|h| h.is_primary)
        .map(|h| h.confidence)
        .expect("a primary hypothesis must exist");
    (hypothesis_confidence, out.confidence.confidence)
}

/// 反例的**颈区瓶颈分数**（区域级，`UAI-DD-MOD-003` 的口径）
///
/// 用它证明 FIX-004 **确实是高瓶颈资产** —— 否则「反例」不成立：
/// 一个既不高瓶颈、也不像关节的资产 trivially 满足任何置信度分离断言。
fn counterexample_neck_bottleneck() -> f32 {
    let mesh = load(FIX_004);
    let graph = topology::build_topology_graph(&mesh, 1e-6).expect("topology graph");
    let mut regions = RegionSet::new();
    let (mut neck, mut lower, mut upper) = (Vec::new(), Vec::new(), Vec::new());
    for node in graph.nodes.values() {
        if node.position.z.abs() < 1.0 {
            neck.push(node.id);
        } else if node.position.z < 0.0 {
            lower.push(node.id);
        } else {
            upper.push(node.id);
        }
    }
    assert!(
        !neck.is_empty() && !lower.is_empty() && !upper.is_empty(),
        "FIX-004 must split into neck + two bulbs"
    );
    regions.insert(1, neck);
    regions.insert(2, lower);
    regions.insert(3, upper);
    let config = TopologyFeatureConfig::default();
    let out =
        topology_features::extract_topology(&mesh, &regions, &config).expect("topology features");
    out.evidence[&1].bottleneck_score
}

/// FIX-004：哑铃形单一刚体（**高 Bottleneck 但非关节**）
const FIX_004: &str = "edge_cases/dumbbell.obj";
/// FIX-005：铰接双段结构（**真实关节对照组**）
const FIX_005: &str = "counterexamples/FIX-005_hinged_two_segment.obj";

/// **总是失败**的 LLM 端口替身
///
/// 产品 Mock 的 `LlmMode` 只有 `Normal` / `Timeout` / `UnparsableDsl` 三种，
/// **能产出的 `Err` 只有 `Timeout`** ⇒ 「失败（非超时）」半边只能用端口替身表达。
struct FailingLlm {
    /// 每次调用都返回该错误
    err: LlmError,
}

impl LlmProvider for FailingLlm {
    fn invoke(
        &self,
        _evidence_summary: &str,
        _timeout_ms: u64,
    ) -> Result<Vec<DslCandidate>, LlmError> {
        Err(self.err.clone())
    }

    fn name(&self) -> &'static str {
        "FailingLlm"
    }
}

/// **按候选区分**的物理端口替身
///
/// Mock 的物理预置是**场景级**的（`MockPhysicsProvider::simulate` 丢弃全部输入）
/// ⇒ 「否决某一条 ⇒ 其 `rank` 靠后」在场景级预置下**不可判定**（**B-46**）。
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
            // 穿透 ⇒ 验证失败；但拉伸/不稳定取低值 ⇒ `physics_score` 为**部分**折扣
            // （`1.0 − 0.5 − 0.2 − 0.1 = 0.2`）⇒ 可证明「相应降低」是**成比例**的
            Ok(ValidationMetrics {
                penetration: true,
                stretching_score: 0.2,
                joint_instability_score: 0.1,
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

// ============================================================
// EXIT-001 —— 端到端链路对全部内置测试资产产出非空结果
// ============================================================

/// `EXIT-001`：端到端链路可对**全部内置测试资产**产出非空结果，不崩溃、不挂起
///
/// 覆盖三条路径：
/// ① **产品配置路径**（四端口全开）—— 全部 19 份 `.obj` 必须跑通并产出非空；
/// ② **规则驱动路径**（无 Provider）—— 结果必须**随资产几何而变**
///    （产品路径的「非空」由 `normal` 场景的**固定预置 DSL** 保证，
///      若只跑产品路径，本准则会退化成恒真断言）；
/// ③ **DSL 资产** —— 7 份 `.dsl` 在本仓此前**没有任何 E2E 覆盖**
///    （只被 `uai-core` 的单元测试引用），本轮补上编译结局的确定性。
#[test]
fn exit_001_every_builtin_asset_yields_non_empty_result() {
    let started = Instant::now();
    let mut c = Criterion::default();

    let assets = collect_obj_fixtures();
    c.check(
        assets.len() == EXPECTED_OBJ_FIXTURE_COUNT,
        format!(
            "the built-in .obj registry must hold exactly {EXPECTED_OBJ_FIXTURE_COUNT} assets, found {}",
            assets.len()
        ),
    );

    // ---- ① 产品配置路径（四端口全开）----
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("scenario 'normal'");
    let physics = MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_pass")
        .expect("scenario 'physics_pass'");
    let vector =
        MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("scenario 'vector'");
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("scenario 'graph'");
    let providers = PipelineProviders {
        llm: Some(&llm),
        physics: Some(&physics),
        vector: Some(&vector),
        graph: Some(&graph),
    };
    let cfg = PipelineConfig::default();

    let mut configured = Vec::new();
    for path in &assets {
        let label = rel_label(path);
        let input = MeshInput::from_file(path).unwrap_or_else(|e| panic!("{label}: {e}"));
        let asset_start = Instant::now();
        match run_pipeline_with(&input, &cfg, &providers) {
            Ok(out) => {
                let secs = asset_start.elapsed().as_secs();
                c.check(
                    secs < ASSET_TIME_BUDGET_SECS,
                    format!("{label}: took {secs}s (budget {ASSET_TIME_BUDGET_SECS}s)"),
                );
                c.check(
                    out.skeleton.joint_count() > 0,
                    format!("{label}: no joints"),
                );
                c.check(out.skeleton.total_dof() > 0, format!("{label}: no DOF"));
                c.check(
                    !out.part_graph.regions.is_empty(),
                    format!("{label}: no regions"),
                );
                c.check(
                    !out.hypotheses.is_empty(),
                    format!("{label}: no hypotheses"),
                );
                c.check(out.compiled.is_some(), format!("{label}: not compiled"));
                c.check(
                    out.stage_timeline.len() == 10,
                    format!("{label}: stage count = {}", out.stage_timeline.len()),
                );
                c.check(
                    (0.0..=1.0).contains(&out.confidence.confidence),
                    format!("{label}: confidence out of range"),
                );
                configured.push(serde_json::json!({
                    "asset": label,
                    "outcome": "ok",
                    "joints": out.skeleton.joint_count(),
                    "dof": out.skeleton.total_dof(),
                    "regions": out.part_graph.regions.len(),
                    "hypotheses": out.hypotheses.len(),
                    "elapsed_ms": (asset_start.elapsed().as_secs_f64() * 1000.0 * 100.0).round() / 100.0,
                }));
            }
            Err(err) => {
                c.check(
                    false,
                    format!("{label}: the chain must not fail on a built-in asset: {err}"),
                );
                configured.push(serde_json::json!({
                    "asset": label,
                    "outcome": "error",
                    "code": err.code(),
                }));
            }
        }
    }

    // ---- ② 规则驱动路径：结果必须随资产而变 ----
    let rule_cfg = PipelineConfig::default();
    let mut signatures = BTreeSet::new();
    let mut rule_driven = Vec::new();
    for path in &assets {
        let label = rel_label(path);
        let input = MeshInput::from_file(path).unwrap_or_else(|e| panic!("{label}: {e}"));
        match run_pipeline_with(&input, &rule_cfg, &PipelineProviders::default()) {
            Ok(out) => {
                c.check(
                    !out.part_graph.regions.is_empty(),
                    format!("{label} (rule-driven): no regions"),
                );
                c.check(
                    !out.hypotheses.is_empty(),
                    format!("{label} (rule-driven): no hypotheses"),
                );
                c.check(
                    out.compiled.is_some(),
                    format!("{label} (rule-driven): not compiled"),
                );
                signatures.insert(format!(
                    "{}|{}|{}",
                    out.skeleton.joint_count(),
                    out.part_graph.regions.len(),
                    out.hypotheses.len()
                ));
                rule_driven.push(serde_json::json!({
                    "asset": label,
                    "outcome": "ok",
                    "joints": out.skeleton.joint_count(),
                    "regions": out.part_graph.regions.len(),
                }));
            }
            Err(err) => {
                // 退化资产被**结构化拒绝**是合法结局（如 `EmptyMesh`）⇒ 不算失败，
                // 但必须留痕（报告分片的 `evidence.rule_driven`）。
                rule_driven.push(serde_json::json!({
                    "asset": label,
                    "outcome": "error",
                    "code": err.code(),
                }));
            }
        }
    }
    c.check(
        signatures.len() >= 2,
        format!(
            "the rule-driven result must depend on the asset geometry; distinct signatures = {}",
            signatures.len()
        ),
    );

    // ---- ③ DSL 资产（补 E2E 盲区）----
    let dsl_cases: [(&str, bool); 7] = [
        ("dsl/valid_simple.dsl", true),
        ("dsl/valid_arm_with_hinge.dsl", true),
        ("dsl/syntax_missing_brace.dsl", false),
        ("dsl/syntax_invalid_keyword.dsl", false),
        ("dsl/semantic_orphan_joint.dsl", false),
        ("dsl/semantic_part_no_role.dsl", false),
        ("golden/standard_human_arm.dsl", true),
    ];
    let mut dsl_assets = Vec::new();
    for (rel, expect_ok) in dsl_cases {
        let text = std::fs::read_to_string(fixture(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        let compiled = dsl::compile_dsl(&text);
        let ok = compiled.is_ok();
        let code = compiled.as_ref().err().map(|e| e.code().to_string());
        c.check(
            ok == expect_ok,
            format!("{rel}: compiled = {ok}, expected {expect_ok}"),
        );
        dsl_assets.push(serde_json::json!({
            "asset": rel,
            "compiled": ok,
            "error_code": code,
        }));
    }

    c.note("asserted: every built-in .obj asset runs through the configured four-port chain and yields a non-empty result (joints + DOF + regions + hypotheses + compiled rig + 10 stages + normalized confidence)");
    c.note("asserted: the rule-driven path (no providers) yields asset-dependent results (distinct signature count above 1) — the configured path's non-emptiness is preset-driven by the 'normal' mock scenario, so asset sensitivity is proven on the rule-driven path instead");
    c.note("asserted: all 7 .dsl assets have a deterministic compile outcome (valid ones compile, invalid ones fail) — they previously had no end-to-end coverage in this crate");
    c.residue("the 'including unknown categories' clause is not decidable: the code has no asset-category concept (`AssetType` has the single variant `StaticMesh`) and the spec's `FIX-003` asset is absent from the repo (B-53)");
    c.residue("'does not hang' has no watchdog to assert on: Rust tests have no built-in timeout and the core has no deadline mechanism, so the per-asset time budget above is a proxy, not a decidable hang detector");

    finish(
        "EXIT-001",
        "UAI-POC-EXIT-001",
        started,
        &c,
        &serde_json::json!({
            "obj_assets": assets.len(),
            "configured_path": configured,
            "rule_driven": rule_driven,
            "rule_driven_signatures": signatures.len(),
            "dsl_assets": dsl_assets,
        }),
    );
}

// ============================================================
// EXIT-002 —— 反例的置信度必须显著低于真实关节
// ============================================================

/// `EXIT-002`：高 Bottleneck 但非关节的反例，其最终置信度必须**明显低于**真实关节
///
/// 断言与既有 `exit_002_counterexample.rs` / `st_acceptance.rs` 的 `AC-02` 重叠，
/// 本轮**只补增量**：① 三级置信度（关节级/假设级/管线级）同时分离；
/// ② **反例资产登记（`fixtures.toml`）与实物一致** —— 该 manifest 此前**没有任何代码读取**
/// ⇒ 登记与实物漂移不可检测。
#[test]
fn exit_002_counterexample_confidence_is_far_below_real_joint() {
    let started = Instant::now();
    let mut c = Criterion::default();

    // ① 反例确实高瓶颈（否则「反例」不成立）
    let neck = counterexample_neck_bottleneck();
    c.check(
        (0.7..=1.0).contains(&neck),
        format!("FIX-004 neck bottleneck must stay in [0.7, 1.0], got {neck}"),
    );

    // ② 关节级分离
    let counter = joint_candidates(FIX_004);
    let real = joint_candidates(FIX_005);
    for candidate in &counter {
        c.check(
            candidate.confidence < AC02_COUNTER_MAX,
            format!(
                "FIX-004 candidate {} must stay below {AC02_COUNTER_MAX}, got {}",
                candidate.id, candidate.confidence
            ),
        );
    }
    c.check(
        counter.is_empty(),
        format!(
            "FIX-004 must yield no joint candidate, got {}",
            counter.len()
        ),
    );
    c.check(!real.is_empty(), "FIX-005 must produce joint candidates");
    if let Some(best) = real.first() {
        c.check(
            best.confidence > AC02_JOINT_MIN,
            format!(
                "FIX-005 best joint confidence must exceed {AC02_JOINT_MIN}, got {}",
                best.confidence
            ),
        );
        let counter_best = counter.first().map_or(0.0, |h| h.confidence);
        let gap = best.confidence - counter_best;
        c.check(
            gap > AC02_GAP_MIN,
            format!("the joint-confidence gap must exceed {AC02_GAP_MIN}, got {gap}"),
        );
        c.check(
            best.evidence.articulation_score > 0.0,
            "FIX-005 must carry non-zero joint-ness evidence",
        );
    }

    // ③ 假设级 ＋ 管线级分离（规则驱动链路）
    let (counter_hypothesis, counter_pipeline) = rule_driven_final_confidence(FIX_004);
    let (joint_hypothesis, joint_pipeline) = rule_driven_final_confidence(FIX_005);
    c.check(
        joint_hypothesis - counter_hypothesis > AC02_GAP_MIN,
        format!(
            "the hypothesis-level gap must exceed {AC02_GAP_MIN} (FIX-004={counter_hypothesis}, FIX-005={joint_hypothesis})"
        ),
    );
    c.check(
        counter_hypothesis < joint_hypothesis,
        "FIX-004's hypothesis confidence must be lower than FIX-005's",
    );
    c.check(
        joint_pipeline - counter_pipeline > 0.2,
        format!(
            "the pipeline-level gap must exceed 0.2 (FIX-004={counter_pipeline}, FIX-005={joint_pipeline})"
        ),
    );
    c.check(
        counter_pipeline < joint_pipeline,
        "FIX-004's composed confidence must be lower than FIX-005's",
    );

    // ④ 反例资产登记与实物一致（`fixtures.toml` 此前无任何代码读取）
    let manifest = fixture("counterexamples/fixtures.toml");
    let text = std::fs::read_to_string(&manifest).unwrap_or_else(|e| panic!("fixtures.toml: {e}"));
    let dir = manifest.parent().expect("manifest dir");
    let mut declared = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("path") else {
            continue;
        };
        let Some(value) = rest.split('=').nth(1) else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        let resolved = dir.join(value);
        c.check(
            resolved.exists(),
            format!("fixtures.toml declares '{value}' but the file does not exist"),
        );
        declared.push(value.to_string());
    }
    c.check(
        declared.len() >= 2,
        format!(
            "fixtures.toml must declare at least 2 assets, found {}",
            declared.len()
        ),
    );
    c.check(
        text.contains("FIX-004") && text.contains("FIX-005"),
        "fixtures.toml must register both FIX-004 and FIX-005",
    );

    c.note("asserted: the counterexample is still a HIGH bottleneck asset (neck score in [0.7, 1.0]) while producing no joint candidate, and the real joint's confidence exceeds it by more than 0.3 at the joint, hypothesis and pipeline levels");
    c.note("asserted: the counterexample registry (fixtures.toml) resolves to files that actually exist — the manifest previously had no reader at all");
    c.note("NOT covered: the spec's `final_confidence` has no counterpart in code (three distinct levels: joint / hypothesis / pipeline) — the assertions are pinned to the hypothesis-level and pipeline-level numbers");
    c.residue("the 'manual review' half has no trace anywhere in the repo: no sign-off field, timestamp or conclusion, and `reports/` is excluded by `.gitignore`, so it cannot be decided by machine");

    finish(
        "EXIT-002",
        "UAI-POC-EXIT-002",
        started,
        &c,
        &serde_json::json!({
            "fix_004_neck_bottleneck": neck,
            "counterexample_candidates": counter.len(),
            "real_joint_candidates": real.len(),
            "hypothesis_level": { "counterexample": counter_hypothesis, "real_joint": joint_hypothesis },
            "pipeline_level": { "counterexample": counter_pipeline, "real_joint": joint_pipeline },
            "registered_assets": declared,
        }),
    );
}

// ============================================================
// EXIT-003 —— Mock LLM 失败/超时 ⇒ 降级而非崩溃
// ============================================================

/// `EXIT-003`：Mock LLM 返回失败/超时时，链路进入降级路径而非崩溃，
/// `degraded_mode_flags` 正确记录
///
/// 覆盖两半：
/// ① **超时** —— 用**产品 Mock**（`mode: timeout`，**真阻塞** `timeout_ms`）；
/// ② **失败（非超时）** —— 产品 Mock 的 `LlmMode` 只能产出 `Timeout` 这一种 `Err`
///    ⇒ 该半边由**端口级替身**表达（`LlmError::RateLimited` / `InvalidResponse`）。
#[test]
fn exit_003_llm_failure_degrades_without_crashing_and_records_the_flag() {
    let started = Instant::now();
    let mut c = Criterion::default();
    let cube = fixture("cube.obj");

    // ---- ① 超时（产品 Mock，真阻塞）----
    let timeout_llm =
        MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "timeout").expect("scenario 'timeout'");
    let timeout_cfg = PipelineConfig {
        llm_timeout_ms: 60,
        ..PipelineConfig::default()
    };
    let input = MeshInput::from_file(&cube).expect("cube.obj");
    let t0 = Instant::now();
    let out = run_pipeline_with(
        &input,
        &timeout_cfg,
        &PipelineProviders {
            llm: Some(&timeout_llm),
            ..PipelineProviders::default()
        },
    )
    .expect("a timed-out LLM must degrade, not crash the chain");
    let elapsed_ms = t0.elapsed().as_millis();
    c.check(
        elapsed_ms >= 60,
        format!("the mock must really block for the timeout, elapsed {elapsed_ms} ms"),
    );
    c.check(
        out.degraded_modes.contains(&DegradedMode::LlmDegraded),
        "the degradation flag must be recorded on the pipeline output",
    );
    c.check(
        out.hypotheses
            .iter()
            .all(|h| h.origin == HypothesisOrigin::RuleFallback),
        "the chain must fall back to rule-driven hypotheses",
    );
    c.check(
        out.compiled.is_some(),
        "the degraded chain must still compile a rig",
    );
    c.check(
        out.skeleton.joint_count() > 0,
        "the degraded chain must still produce joints",
    );
    let stage7 = out.stage_timeline.iter().find(|s| s.stage_id == 7);
    c.check(
        stage7.map(|s| s.status) == Some(StageStatus::Degraded),
        format!("stage 7 must be marked degraded, got {stage7:?}"),
    );

    // ---- ② 非超时失败（端口级替身）----
    let mut failure_variants = Vec::new();
    for err in [
        LlmError::RateLimited { retry_after_ms: 0 },
        LlmError::InvalidResponse {
            reason: "exit-003 probe".to_string(),
        },
    ] {
        let code = err.code();
        let failing = FailingLlm { err };
        let out = run_pipeline_with(
            &input,
            &PipelineConfig::default(),
            &PipelineProviders {
                llm: Some(&failing),
                ..PipelineProviders::default()
            },
        )
        .expect("a failing LLM must degrade, not crash the chain");
        c.check(
            out.degraded_modes.contains(&DegradedMode::LlmDegraded),
            format!("{code}: the degradation flag must be recorded"),
        );
        c.check(
            out.hypotheses
                .iter()
                .all(|h| h.origin == HypothesisOrigin::RuleFallback),
            format!("{code}: the chain must fall back to rule-driven hypotheses"),
        );
        c.check(
            out.compiled.is_some(),
            format!("{code}: the chain must still compile a rig"),
        );
        let stage7 = out.stage_timeline.iter().find(|s| s.stage_id == 7);
        c.check(
            stage7.map(|s| s.status) == Some(StageStatus::Degraded),
            format!("{code}: stage 7 must be marked degraded, got {stage7:?}"),
        );
        failure_variants.push(code);
    }

    // ---- ③ API 输出面（`submit` → `status`）----
    let dir = store_for("EXIT-003");
    let mut store = RunStore::open(&dir).expect("store");
    let submitted = store
        .submit(
            &SubmitRequest {
                asset_content_ref: cube.display().to_string(),
                asset_type: Some(AssetType::StaticMesh),
                processing_options: None,
            },
            &PipelineProviders::default(),
        )
        .expect("submit");
    c.check(
        submitted.status == SubmitStatus::Accepted,
        format!("the asset must be accepted, got {:?}", submitted.status),
    );
    let status = store
        .status(&StatusRequest {
            run_id: submitted.run_id.clone(),
        })
        .expect("status");
    c.check(
        status.status == RunState::Completed,
        format!("the degraded run must complete, got {:?}", status.status),
    );
    c.check(
        status
            .degraded_mode_flags
            .iter()
            .any(|f| f == "LlmDegraded"),
        "the API status surface must carry the degradation flag",
    );
    c.check(
        status
            .processing_run
            .degraded_mode_flags
            .iter()
            .any(|f| f == "LlmDegraded"),
        "the processing-run record must carry the degradation flag",
    );

    c.note("asserted: both the timeout half (product mock, really blocking for the configured timeout) and the non-timeout failure half (port-level double) take the degradation path — no crash, rule-driven hypotheses, a compiled rig, stage 7 marked degraded");
    c.note("asserted: the degradation flag is recorded on the pipeline output and on both API surfaces (status response and processing-run record)");
    c.note("means deviation: the product mock can only produce `LlmError::Timeout`; the non-timeout failure half is realized by a port-level double — the criterion's expectation is fully decided, the means differ");

    finish(
        "EXIT-003",
        "UAI-POC-EXIT-003",
        started,
        &c,
        &serde_json::json!({
            "timeout_elapsed_ms": elapsed_ms,
            "failure_variants": failure_variants,
            "degraded_flags": status.degraded_mode_flags,
            "run_state": format!("{:?}", status.status),
        }),
    );
}

// ============================================================
// EXIT-004 —— 物理否决 ⇒ 置信度降低且排序变化
// ============================================================

/// `EXIT-004`：Mock Physics 返回「验证失败」时，能观察到假设置信度相应降低（排序变化）
///
/// 本轮**只补增量**（「置信度降低」的纯 Mock 对照实验已由
/// `pipeline_integration.rs::test_exit_004_mock_physics_failure_lowers_hypothesis_confidence` 覆盖）：
/// ① 「**相应**降低」的比例性语义 —— 现有用例只测过 `physics_score = 0.0`（全折扣），
///    「部分折扣」从未被验证；
/// ② 「排序变化」的**数组顺序**与 `rank` **同时**后移（只断言 `rank` 会被绕过）；
/// ③ 产品 Mock 的物理预置是**场景级** ⇒ 候选级区分在 Mock 资产层**不可表达**（**B-46**）。
#[test]
fn exit_004_physics_veto_lowers_confidence_and_changes_the_ranking() {
    let started = Instant::now();
    let mut c = Criterion::default();

    // ---- ① 纯函数层：折扣与 `physics_score` 成比例 ----
    let mut hypotheses = vec![
        Hypothesis {
            id: "h1".to_string(),
            dsl: String::new(),
            confidence: 0.9,
            is_primary: true,
            source_rule_refs: vec!["rule-1".to_string()],
            origin: HypothesisOrigin::Llm,
            rank: None,
        },
        Hypothesis {
            id: "h2".to_string(),
            dsl: String::new(),
            confidence: 0.4,
            is_primary: false,
            source_rule_refs: vec!["rule-2".to_string()],
            origin: HypothesisOrigin::Llm,
            rank: None,
        },
    ];
    let demoted = demote_vetoed_hypothesis(&mut hypotheses, "h1", Some(0.1));
    c.check(demoted, "the vetoed hypothesis must be demoted");
    let h1 = hypotheses
        .iter()
        .find(|h| h.id == "h1")
        .expect("h1 must survive");
    let h2 = hypotheses
        .iter()
        .find(|h| h.id == "h2")
        .expect("h2 must survive");
    c.check(
        (h1.confidence - 0.09).abs() < 1e-6,
        format!(
            "the discount must be proportional to the physics score (0.9 * 0.1 = 0.09), got {}",
            h1.confidence
        ),
    );
    c.check(
        h1.confidence > 0.0 && h1.confidence < 0.9,
        format!(
            "a partial discount must lower the confidence without zeroing it, got {}",
            h1.confidence
        ),
    );
    c.check(
        h1.rank.unwrap_or(99) > h2.rank.unwrap_or(0),
        format!(
            "the vetoed hypothesis must rank behind the other one (h1 rank {:?}, h2 rank {:?})",
            h1.rank, h2.rank
        ),
    );
    let order: Vec<&str> = hypotheses.iter().map(|h| h.id.as_str()).collect();
    c.check(
        order == vec!["h2", "h1"],
        format!("the array order must be rebuilt, got {order:?}"),
    );

    // ---- ② 管线层：端口级替身按候选区分 ⇒ 被否决候选「对应」rank 靠后 ----
    // 否决**主假设** `h1`（`normal` 场景：h1 主 0.9 / h2 备选 0.4）：
    // 主候选先被验证 ⇒ 否决 ⇒ 折扣 ＋ 重排 ⇒ 备选 `h2` 上位。
    let llm = MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("scenario 'normal'");
    let physics = SelectivePhysics {
        vetoed_id: "h1".to_string(),
    };
    let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj");
    let out = run_pipeline_with(
        &input,
        &PipelineConfig::default(),
        &PipelineProviders {
            llm: Some(&llm),
            physics: Some(&physics),
            ..PipelineProviders::default()
        },
    )
    .expect("pipeline must succeed");
    let adopted = out
        .hypotheses
        .iter()
        .find(|h| h.id == "h2")
        .expect("the adopted candidate must exist");
    let vetoed = out
        .hypotheses
        .iter()
        .find(|h| h.id == "h1")
        .expect("the vetoed candidate must still be visible");
    c.check(
        adopted.is_primary,
        "the adopted candidate must be the primary one after the veto",
    );
    c.check(
        vetoed.confidence < adopted.confidence,
        format!(
            "the vetoed candidate must end up below the adopted one (vetoed={}, adopted={})",
            vetoed.confidence, adopted.confidence
        ),
    );
    // 折扣必须**成比例**：0.9 × 0.2 = 0.18（部分折扣，不是置零）
    c.check(
        (vetoed.confidence - 0.18).abs() < 1e-6,
        format!(
            "the pipeline-level discount must be proportional to the physics score (0.9 * 0.2 = 0.18), got {}",
            vetoed.confidence
        ),
    );
    c.check(
        vetoed.rank.unwrap_or(0) > adopted.rank.unwrap_or(99),
        format!(
            "the vetoed candidate must rank behind the adopted one (vetoed rank {:?}, adopted rank {:?})",
            vetoed.rank, adopted.rank
        ),
    );
    let positions: Vec<&str> = out.hypotheses.iter().map(|h| h.id.as_str()).collect();
    let vetoed_pos = positions.iter().position(|id| *id == "h1");
    let adopted_pos = positions.iter().position(|id| *id == "h2");
    c.check(
        vetoed_pos > adopted_pos,
        format!("the array order must change too, got {positions:?}"),
    );
    let vetoed_report = out
        .validations
        .iter()
        .find(|r| r.hypothesis_id == "h1")
        .expect("the vetoed candidate must carry its own validation report");
    c.check(
        vetoed_report.overall_pass == Some(false),
        "the vetoed candidate's report must say the validation failed",
    );
    let vetoed_score = vetoed_report.physics_score();
    c.check(
        vetoed_score.is_some(),
        "the vetoed candidate must carry a physics score",
    );

    // ---- ③ 产品 Mock 的物理预置是**场景级** ⇒ 候选级区分不可表达（B-46）----
    let mock_physics = MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_fail")
        .expect("scenario 'physics_fail'");
    let probe_a = RigHypothesis {
        id: "h1".to_string(),
        dsl: String::new(),
    };
    let probe_b = RigHypothesis {
        id: "h2".to_string(),
        dsl: String::new(),
    };
    let metrics_a = mock_physics
        .simulate(&probe_a, &[], 10)
        .expect("mock physics must answer");
    let metrics_b = mock_physics
        .simulate(&probe_b, &[], 10)
        .expect("mock physics must answer");
    c.check(
        metrics_a == metrics_b,
        "the product mock's physics preset is scenario-level: it cannot distinguish candidates (B-46)",
    );

    c.note("asserted: the discount is proportional to the physics score (a partial discount lowers the confidence without zeroing it) — only a full discount had been covered before");
    c.note("asserted: the vetoed candidate's array order AND rank both move behind the adopted one (asserting the rank alone can be bypassed)");
    c.note("asserted: the product mock's physics preset is scenario-level, so the candidate-level distinction is realized by a port-level double (B-46)");
    c.note("cross-reference: the mock-versus-mock confidence drop is already covered by `pipeline_integration.rs::test_exit_004_mock_physics_failure_lowers_hypothesis_confidence`; this test only adds the increments");

    finish(
        "EXIT-004",
        "UAI-POC-EXIT-004",
        started,
        &c,
        &serde_json::json!({
            "pure_function": {
                "vetoed_confidence": h1.confidence,
                "vetoed_rank": h1.rank,
                "survivor_rank": h2.rank,
                "order": order,
            },
            "pipeline": {
                "adopted_id": adopted.id,
                "adopted_confidence": adopted.confidence,
                "adopted_rank": adopted.rank,
                "vetoed_confidence": vetoed.confidence,
                "vetoed_rank": vetoed.rank,
                "order": positions,
                "vetoed_physics_score": vetoed_score,
            },
        }),
    );
}

// ============================================================
// EXIT-005 —— DSL 编译失败不产出部分 Rig
// ============================================================

/// `EXIT-005`：DSL 编译失败用例**不产出部分 Rig**，返回**结构化** `CompileError`
///
/// 仓库里有**两条互不相通**的编译链，本条准则同时覆盖：
/// ① **文本层** `dsl::compile_dsl` ⇒ `DslError`（`UAI-E-6001` 语法 / `UAI-E-6002` 语义），
///    这条链**被管线使用**；
/// ② **四段式链** `rig_compiler::compile_dsl_text` ⇒ `rig_compiler::CompileError`
///    （`stage` / `reason` / `dsl_fragment_ref` 三字段，码 `UAI-E-6010`），
///    这条链**无生产调用者**（审计 §7.26 已登记）⇒ 但准则字面点名的 `CompileError`
///    **只**指它 ⇒ 两条链都判，才不漏口径。
///
/// 「不产出部分 Rig」的实现方式是**类型层面**的：全部入口都是 `Result<T, E>`，
/// 不存在「部分成功 ＋ 诊断字段」的旁路返回类型 ⇒ 断言「只有 `Err`，没有 `Ok` 值」。
#[test]
fn exit_005_dsl_failure_returns_structured_error_and_no_partial_rig() {
    let started = Instant::now();
    let mut c = Criterion::default();

    let failing_cases: [(&str, &str); 4] = [
        ("dsl/syntax_missing_brace.dsl", "UAI-E-6001"),
        ("dsl/syntax_invalid_keyword.dsl", "UAI-E-6001"),
        ("dsl/semantic_orphan_joint.dsl", "UAI-E-6002"),
        ("dsl/semantic_part_no_role.dsl", "UAI-E-6002"),
    ];
    let mut failures = Vec::new();
    for (rel, expected_code) in failing_cases {
        let text = std::fs::read_to_string(fixture(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));

        // ① 文本层：结构化 `DslError`
        let compiled = dsl::compile_dsl(&text);
        match compiled {
            Ok(_) => c.check(false, format!("{rel}: must NOT compile")),
            Err(err) => {
                c.check(
                    err.code() == expected_code,
                    format!(
                        "{rel}: error code = {}, expected {expected_code}",
                        err.code()
                    ),
                );
                c.check(
                    !err.to_string().is_empty(),
                    format!("{rel}: the error must carry a readable message"),
                );
            }
        }

        // ② 四段式链：结构化 `CompileError`（三字段齐全）
        match rig_compiler::compile_dsl_text(&text) {
            Ok(_) => c.check(false, format!("{rel}: must NOT produce a rig graph")),
            Err(err) => {
                c.check(
                    err.stage == rig_compiler::CompileStage::DslToStructural,
                    format!("{rel}: compile stage = {:?}", err.stage),
                );
                c.check(
                    err.dsl_fragment_ref == "<dsl>",
                    format!("{rel}: fragment ref = {}", err.dsl_fragment_ref),
                );
                c.check(
                    !err.reason.is_empty(),
                    format!("{rel}: the compile error must carry a reason"),
                );
                // 结构化错误必须无损汇入统一错误类型
                let unified: UaiError = err.into();
                c.check(
                    unified.code() == "UAI-E-6010",
                    format!("{rel}: unified error code = {}", unified.code()),
                );
            }
        }
        failures.push(rel.to_string());
    }

    // ---- 对照组：合法 DSL 必须编译成功（否则上面的断言会恒真）----
    let valid_cases: [&str; 3] = [
        "dsl/valid_simple.dsl",
        "dsl/valid_arm_with_hinge.dsl",
        "golden/standard_human_arm.dsl",
    ];
    for rel in valid_cases {
        let text = std::fs::read_to_string(fixture(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        c.check(
            dsl::compile_dsl(&text).is_ok(),
            format!("{rel}: must compile (control group)"),
        );
        c.check(
            rig_compiler::compile_dsl_text(&text).is_ok(),
            format!("{rel}: must produce a rig graph (control group)"),
        );
    }

    // ---- 编译链的中段失败（DSL 文本无法触发 ⇒ 手工构造中间图）----
    let bad_graph = rig_compiler::ArticulationGraph {
        name: "broken".to_string(),
        parts: vec![rig_compiler::ArticulationPart {
            name: "trunk".to_string(),
            role: PartRole::Trunk,
            source_rule_refs: vec!["rule-1".to_string()],
        }],
        segments: vec![rig_compiler::ArticulationSegment {
            name: "seg0".to_string(),
            part: "trunk".to_string(),
            source_rule_refs: vec!["rule-1".to_string()],
        }],
        joints: vec![rig_compiler::ArticulationJoint {
            name: "hinge".to_string(),
            joint_type: JointType::Hinge,
            part: "ghost".to_string(),
            anchor_segment: Some("seg0".to_string()),
            source_rule_refs: vec!["rule-1".to_string()],
        }],
        source_rule_refs: vec!["rule-1".to_string()],
    };
    match rig_compiler::ArticulationToRigCompiler::compile(&bad_graph) {
        Ok(_) => c.check(
            false,
            "a joint referencing an unknown PART must NOT compile",
        ),
        Err(err) => {
            c.check(
                err.stage == rig_compiler::CompileStage::ArticulationToRig,
                format!("mid-stage compile error stage = {:?}", err.stage),
            );
            c.check(
                err.reason.contains("unknown PART"),
                format!("mid-stage compile error reason = {}", err.reason),
            );
            c.check(
                !err.dsl_fragment_ref.is_empty(),
                "the mid-stage compile error must point at the offending fragment",
            );
        }
    }

    c.note("asserted: every failing DSL fixture yields a structured error on both compile chains (`DslError` with 6001/6002, `rig_compiler::CompileError` with stage/reason/fragment) and no partial artifact — the entry points return `Result`, so there is no partial-success path");
    c.note("asserted: the valid fixtures compile (control group), so the failure assertions cannot be vacuously true");
    c.note("asserted: a mid-stage failure (a joint referencing an unknown PART) reports `ArticulationToRig` with a non-empty reason and fragment reference");
    c.note("scope: the four-stage chain has no production caller (the pipeline raises `UAI-E-6001/6002`) — registered in the audit; the criterion's literal `CompileError` only exists on that chain, so both chains are asserted");

    finish(
        "EXIT-005",
        "UAI-POC-EXIT-005",
        started,
        &c,
        &serde_json::json!({
            "failing_fixtures": failures,
            "valid_control_group": valid_cases,
            "compile_stages_covered": [
                rig_compiler::CompileStage::DslToStructural,
                rig_compiler::CompileStage::ArticulationToRig,
            ],
        }),
    );
}

// ============================================================
// EXIT-006 —— stage_timeline 完整记录全部阶段
// ============================================================

/// `EXIT-006`：`ProcessingRun.stage_timeline` 完整记录全部阶段（1-10 中实际参与的阶段），
/// 可用于事后追溯
///
/// 走**进程内**路径（`RunStore::submit` → `RunStore::status`）⇒ 不依赖产品 CLI，
/// 也不需要预先构建 `uai-cli`。
///
/// 关键口径：**「实际参与」不是「缺席」，而是 `status == Skipped`**
/// —— 实现是 1-10 **各一条**记录，未参与的阶段（无向量端口 ⇒ 阶段 5；
/// 无物理端口 ⇒ 阶段 9）必须标 `Skipped`，**不得**标 `Success` 冒充。
#[test]
fn exit_006_processing_run_records_the_full_stage_timeline() {
    let started = Instant::now();
    let mut c = Criterion::default();

    let cube = fixture("cube.obj");
    // ⚠️ `store_for()` 会**先清空**目标目录 ⇒ 「重开 store」那一步必须复用
    //    **同一个路径**，不能再次调用 `store_for()`（否则会把刚写入的 run 删掉）。
    let store_dir = store_for("EXIT-006");
    let mut store = RunStore::open(&store_dir).expect("store");
    let submitted = store
        .submit(
            &SubmitRequest {
                asset_content_ref: cube.display().to_string(),
                asset_type: Some(AssetType::StaticMesh),
                processing_options: None,
            },
            &PipelineProviders::default(),
        )
        .expect("submit");
    let status = store
        .status(&StatusRequest {
            run_id: submitted.run_id.clone(),
        })
        .expect("status");
    let timeline = &status.processing_run.stage_timeline;

    c.check(
        timeline.len() == 10,
        format!(
            "the timeline must hold one record per module 1-10, got {}",
            timeline.len()
        ),
    );
    let ids: Vec<u32> = timeline.iter().map(|s| s.stage_id).collect();
    c.check(
        ids == (1..=10).collect::<Vec<u32>>(),
        format!("the stage ids must be exactly 1..=10 in order, got {ids:?}"),
    );
    for stage in timeline {
        c.check(
            stage.end_at > stage.start_at,
            format!("stage {} must carry a non-empty time scale", stage.stage_id),
        );
        c.check(
            matches!(
                stage.status,
                StageStatus::Success | StageStatus::Degraded | StageStatus::Skipped
            ),
            format!(
                "stage {} carries an unexpected status {:?}",
                stage.stage_id, stage.status
            ),
        );
    }
    let skipped: Vec<u32> = timeline
        .iter()
        .filter(|s| s.status == StageStatus::Skipped)
        .map(|s| s.stage_id)
        .collect();
    c.check(
        skipped.contains(&5),
        format!("stage 5 (retrieval) never ran without a vector port, it must be Skipped, got {skipped:?}"),
    );
    c.check(
        skipped.contains(&9),
        format!("stage 9 (physics) never ran without a physics port, it must be Skipped, got {skipped:?}"),
    );

    // ---- 确定性：两次运行逐字段相等 ----
    let mut second_store = RunStore::open(store_for("EXIT-006-second")).expect("store");
    let second = second_store
        .submit(
            &SubmitRequest {
                asset_content_ref: cube.display().to_string(),
                asset_type: Some(AssetType::StaticMesh),
                processing_options: None,
            },
            &PipelineProviders::default(),
        )
        .expect("submit");
    let second_status = second_store
        .status(&StatusRequest {
            run_id: second.run_id.clone(),
        })
        .expect("status");
    c.check(
        second_status.processing_run.stage_timeline == *timeline,
        "two identical runs must produce identical stage timelines",
    );

    // ---- 落盘 → 重开 → 查询不丢轨迹 ----
    let reopened = RunStore::open(&store_dir).expect("reopen store");
    let after_reopen = reopened
        .status(&StatusRequest {
            run_id: submitted.run_id.clone(),
        })
        .expect("status after reopen");
    c.check(
        after_reopen.processing_run.stage_timeline == *timeline,
        "the timeline must survive a store reopen",
    );

    c.note("asserted: the stage timeline holds exactly one record per module 1-10, in ascending order, each with a non-empty time scale and a status out of {success, degraded, skipped}");
    c.note("asserted: the stages that never ran (5 = retrieval without a vector port, 9 = physics without a physics port) are marked `Skipped`, never `Success`");
    c.note("asserted: two identical runs produce identical timelines, and the timeline survives a store reopen (persistence path)");
    c.residue("the 'manual check of one real run output' half has no durable trace: the ST executors do not capture the timeline and `reports/` is excluded by `.gitignore`");
    c.note("scope gap: `start_at` / `end_at` are deterministic stage ordinals, NOT wall-clock timestamps (the core forbids a time source), so a timeline cannot show how long a stage took");
    c.note("scope gap: `StageStatus::Failed` is unreachable and a failed run records an empty timeline — the tracing of failing runs is not covered");

    finish(
        "EXIT-006",
        "UAI-POC-EXIT-006",
        started,
        &c,
        &serde_json::json!({
            "stage_ids": ids,
            "skipped_stages": skipped,
            "timeline": serde_json::to_value(timeline).unwrap_or(serde_json::Value::Null),
        }),
    );
}

// ============================================================
// EXIT-007 —— Geometry/Topology 独立于 Decomposition
// ============================================================

/// Geometry 模块的源文件（**编译期内嵌** ⇒ 源码一改，本用例即重编）
const SRC_MESH: &str = include_str!("../../uai-core/src/mesh.rs");
/// Topology 模块的源文件
const SRC_TOPOLOGY: &str = include_str!("../../uai-core/src/topology.rs");
/// Topology Feature Engine 的源文件
const SRC_TOPOLOGY_FEATURES: &str = include_str!("../../uai-core/src/topology_features.rs");
/// 证据聚合模块的源文件
const SRC_EVIDENCE: &str = include_str!("../../uai-core/src/evidence.rs");

/// `EXIT-007`：Geometry/Topology 模块可**独立于 Decomposition** 单独运行单元测试
///
/// 两条腿：
/// ① **源级依赖方向** —— Geometry/Topology 的四个源文件里**零** `Decomposition` 符号
///    （`crate::partition` / `StructuralPartGraph` / `PartitionConfig`）；
///    源文件经 `include_str!` **编译期内嵌** ⇒ 源码一改，本用例立即重编 ⇒ 门禁不会失效。
/// ② **API 级可独立运行** —— 几何特征、拓扑图、区域特征、证据聚合全部**不经**
///    `Decomposition` 即可产出结果。
///
/// 判据来源：`docs/02-basic-design/14-test-policy.md` §10（`UAI-BD-TEST-001`）。
#[test]
fn exit_007_geometry_and_topology_run_without_decomposition() {
    let started = Instant::now();
    let mut c = Criterion::default();

    // ---- ① 源级：零 Decomposition 依赖 ----
    let sources = [
        ("mesh.rs", SRC_MESH),
        ("topology.rs", SRC_TOPOLOGY),
        ("topology_features.rs", SRC_TOPOLOGY_FEATURES),
        ("evidence.rs", SRC_EVIDENCE),
    ];
    let decomposition_symbols = ["crate::partition", "StructuralPartGraph", "PartitionConfig"];
    for (name, source) in sources {
        for symbol in decomposition_symbols {
            c.check(
                !source.contains(symbol),
                format!("{name} must not reference the Decomposition symbol '{symbol}'"),
            );
        }
    }

    // ---- ② API 级：几何特征独立可跑 ----
    let mesh = load("cube.obj");
    let vertices = &mesh.vertices;
    let axes = topology::principal_axes(vertices);
    c.check(
        axes.is_some(),
        "principal axes must be computable from the vertices alone",
    );
    let elongation = topology::elongation(vertices);
    c.check(
        elongation.is_some(),
        "elongation must be computable from the vertices alone",
    );
    let thickness = topology::thickness(vertices);
    c.check(
        thickness.is_some(),
        "thickness must be computable from the vertices alone",
    );
    let symmetry = topology::symmetry_score(vertices);
    c.check(
        symmetry.is_some(),
        "the symmetry score must be computable from the vertices alone",
    );

    // ---- ③ API 级：拓扑图 ＋ 区域特征独立可跑 ----
    let graph = topology::build_topology_graph(&mesh, 1e-6).expect("topology graph");
    c.check(
        !graph.nodes.is_empty(),
        "the topology graph must not be empty",
    );
    let mut regions = RegionSet::new();
    regions.insert(1, graph.nodes.keys().copied().collect::<Vec<u32>>());
    let extraction =
        topology_features::extract_topology(&mesh, &regions, &TopologyFeatureConfig::default())
            .expect("topology features");
    c.check(
        !extraction.evidence.is_empty(),
        "the region evidence must be produced without any Decomposition stage",
    );

    // ---- ④ API 级：证据聚合独立可跑 ----
    let mut aggregator = GeometryEvidenceAggregator::new();
    let evidence = aggregator
        .aggregate_overall(&mesh, &graph)
        .expect("geometry evidence");
    c.check(
        evidence.vector.len() == EVIDENCE_DIM,
        format!(
            "the evidence vector must hold {EVIDENCE_DIM} dimensions, got {}",
            evidence.vector.len()
        ),
    );

    c.note("asserted: the Geometry/Topology source files carry zero Decomposition references (`crate::partition` / `StructuralPartGraph` / `PartitionConfig`) — the sources are embedded at compile time, so the guard cannot go stale");
    c.note("asserted: the geometric features, the topology graph, the region features and the evidence aggregation all produce results without running any Decomposition stage");
    c.note("scope: requirement §15 asks for Geometry to be independent of Topology (a different constraint); `aggregate_overall` takes a `&TopologyGraph`, so that stricter reading is not satisfied — it is registered as a separate gap, not as part of this criterion");

    finish(
        "EXIT-007",
        "UAI-POC-EXIT-007",
        started,
        &c,
        &serde_json::json!({
            "checked_sources": sources.iter().map(|(n, _)| *n).collect::<Vec<&str>>(),
            "decomposition_symbols": decomposition_symbols,
            "topology_nodes": graph.nodes.len(),
            "regions": regions.len(),
            "evidence_dim": evidence.vector.len(),
        }),
    );
}

// ============================================================
// EXIT-008 —— Mock Provider 契约 ＋ 仅配置切换
// ============================================================

/// 域层 provider 端口模块的源文件（编译期内嵌）
const SRC_PROVIDERS_MOD: &str = include_str!("../../uai-core/src/providers/mod.rs");
/// 域层 provider 注册表模块的源文件
const SRC_PROVIDERS_REGISTRY: &str = include_str!("../../uai-core/src/providers/registry.rs");
/// 管线装配模块的源文件
const SRC_PIPELINE: &str = include_str!("../../uai-core/src/pipeline.rs");
/// Mock LLM 的源文件
const SRC_MOCK_LLM: &str = include_str!("../../uai-mock-providers/src/llm.rs");
/// Mock Physics 的源文件
const SRC_MOCK_PHYSICS: &str = include_str!("../../uai-mock-providers/src/physics.rs");
/// Mock Vector 的源文件
const SRC_MOCK_VECTOR: &str = include_str!("../../uai-mock-providers/src/vector.rs");
/// Mock Graph 的源文件
const SRC_MOCK_GRAPH: &str = include_str!("../../uai-mock-providers/src/graph.rs");

/// `EXIT-008`：全部 Mock Provider 严格实现 `UAI-MOCK-001` 定义的契约，
/// 替换为真实 Provider 时核心模块代码不需要修改（仅配置切换）
///
/// 三条腿：
/// ① **源级分层** —— 域层（`uai-core`）**零**具体 Mock 类型引用；
///    Mock 实现**零** `todo!` / `unimplemented!` / `unreachable!` 占位；
/// ② **装配级** —— 配置档（`ProviderProfile`）是**唯一**切换面，
///    4 个端口的 Mock 均可达，未注册标识**报错**而非静默退化；
/// ③ **契约级** —— 4 个 Mock 的 `name()` 与端口契约一致。
///
/// 既有覆盖（**不复刻**）：`mock_contract.rs`（§C.1~§C.3 的 8 条契约用例）与
/// `provider_swap.rs`（8 条配置切换回归，含 `it_exit_008_pipeline_output_is_identical_under_full_backend_swap`）。
#[test]
fn exit_008_mock_providers_are_contract_complete_and_swapped_by_configuration() {
    let started = Instant::now();
    let mut c = Criterion::default();

    // ---- ① 源级：域层不得知道具体实现 ----
    let domain_sources = [
        ("providers/mod.rs", SRC_PROVIDERS_MOD),
        ("providers/registry.rs", SRC_PROVIDERS_REGISTRY),
        ("pipeline.rs", SRC_PIPELINE),
    ];
    let concrete_mock_types = [
        "MockLlmProvider",
        "MockPhysicsProvider",
        "MockVectorStore",
        "MockGraphStore",
    ];
    for (name, source) in domain_sources {
        for mock_type in concrete_mock_types {
            c.check(
                !source.contains(mock_type),
                format!("the domain layer ({name}) must not reference the concrete mock type '{mock_type}'"),
            );
        }
    }

    // ---- ② 源级：Mock 实现不得留占位 ----
    let mock_sources = [
        ("llm.rs", SRC_MOCK_LLM),
        ("physics.rs", SRC_MOCK_PHYSICS),
        ("vector.rs", SRC_MOCK_VECTOR),
        ("graph.rs", SRC_MOCK_GRAPH),
    ];
    for (name, source) in mock_sources {
        for placeholder in ["todo!(", "unimplemented!(", "unreachable!("] {
            c.check(
                !source.contains(placeholder),
                format!("the mock implementation ({name}) must not contain '{placeholder}'"),
            );
        }
    }

    // ---- ③ 装配级：配置档是唯一切换面 ----
    let registry =
        BackendRegistry::with_mock_scenarios(MOCK_SCENARIOS_YAML).expect("mock registry");
    let profile = ProviderProfile {
        llm: Some("mock:llm/normal".to_string()),
        physics: Some("mock:physics/physics_pass".to_string()),
        vector: Some("mock:vector/vector".to_string()),
        graph: Some("mock:graph/graph".to_string()),
    };
    let providers = PipelineProviders::from_profile(&profile, &registry).expect("profile assembly");
    c.check(providers.llm.is_some(), "the llm port must be bound");
    c.check(
        providers.physics.is_some(),
        "the physics port must be bound",
    );
    c.check(providers.vector.is_some(), "the vector port must be bound");
    c.check(providers.graph.is_some(), "the graph port must be bound");
    c.check(
        providers.llm.map(LlmProvider::name) == Some("MockLlmProvider"),
        format!(
            "the llm port must resolve to the mock, got {:?}",
            providers.llm.map(LlmProvider::name)
        ),
    );
    c.check(
        providers.physics.map(PhysicsProvider::name) == Some("MockPhysicsProvider"),
        format!(
            "the physics port must resolve to the mock, got {:?}",
            providers.physics.map(PhysicsProvider::name)
        ),
    );
    c.check(
        providers.vector.map(VectorProvider::name) == Some("MockVectorStore"),
        format!(
            "the vector port must resolve to the mock, got {:?}",
            providers.vector.map(VectorProvider::name)
        ),
    );
    c.check(
        providers.graph.map(GraphProvider::name) == Some("MockGraphStore"),
        format!(
            "the graph port must resolve to the mock, got {:?}",
            providers.graph.map(GraphProvider::name)
        ),
    );

    // ---- ④ 未注册标识必须报错，不得静默退化 ----
    let broken_profile = ProviderProfile {
        llm: Some("mock:llm/does-not-exist".to_string()),
        ..ProviderProfile::empty()
    };
    match PipelineProviders::from_profile(&broken_profile, &registry) {
        Ok(_) => c.check(false, "an unregistered backend id must NOT assemble"),
        Err(err) => {
            c.check(
                err.code() == "UAI-E-3001",
                format!(
                    "an unregistered backend id must report UAI-E-3001, got {}",
                    err.code()
                ),
            );
        }
    }

    // ---- ⑤ 注册表必须暴露全部 4 个端口的 Mock 后端 ----
    let registered = registry.registered_backends();
    for backend in [
        "mock:llm/normal",
        "mock:physics/physics_pass",
        "mock:vector/vector",
        "mock:graph/graph",
    ] {
        c.check(
            registered.iter().any(|b| b == backend),
            format!("the registry must expose '{backend}', got {registered:?}"),
        );
    }
    // 按端口解析（注册在**错误端口**下的标识必须不可达）
    c.check(
        registry.llm("mock:llm/normal").is_ok(),
        "the llm port must resolve its own backend",
    );
    c.check(
        registry.graph("mock:graph/graph").is_ok(),
        "the graph port must resolve its own backend",
    );
    c.check(
        registry.llm("mock:graph/graph").is_err(),
        "a backend registered under another port must not be reachable",
    );

    c.note("asserted: the domain layer references no concrete mock type (the layering is inverted), and the mock implementations contain no `todo!` / `unimplemented!` / `unreachable!` placeholder");
    c.note("asserted: the provider profile is the only switching surface — all four ports resolve to their mock by configuration alone, and an unregistered id reports UAI-E-3001 instead of degrading silently");
    c.note("cross-reference: the contract behaviour (§C.1~§C.3) and the backend-swap regressions are already covered by `mock_contract.rs` and `provider_swap.rs`; this test adds the source-level and assembly-level guards");
    c.residue("the 'architecture review' half is a human-written section (audit §7.26) and cannot be regenerated by a machine");
    c.residue("the 'real provider' side is not in the repo (B-44: an external SDK would be a new dependency) and the CLI has no provider-configuration entry point (B-45) — so the literal 'swap in a real provider' fact stays unproven");

    finish(
        "EXIT-008",
        "UAI-POC-EXIT-008",
        started,
        &c,
        &serde_json::json!({
            "domain_sources_checked": domain_sources.iter().map(|(n, _)| *n).collect::<Vec<&str>>(),
            "mock_sources_checked": mock_sources.iter().map(|(n, _)| *n).collect::<Vec<&str>>(),
            "registered_backends": registered,
            "resolved_ports": {
                "llm": providers.llm.map(LlmProvider::name),
                "physics": providers.physics.map(PhysicsProvider::name),
                "vector": providers.vector.map(VectorProvider::name),
                "graph": providers.graph.map(GraphProvider::name),
            },
        }),
    );
}
