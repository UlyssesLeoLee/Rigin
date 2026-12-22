//! # Mock Provider 契约一致性测试（`UAI-MOCK-001` §C.1~§C.3）
//!
//! `UAI-POC-EXIT-008` 的前半句：「**全部 Mock Provider 严格实现 `UAI-MOCK-001`
//! 定义的契约**」。该准则的验证方式含"接口测试"，本文件把 §C.1~§C.3 的**每一条
//! 处理契约**落成可执行断言。
//!
//! 断言位置选在**消费方**（`uai-tests`）而不是 mock 实现内部 —— 契约是对**使用者**
//! 的承诺，写在实现内部只能证明"实现等于自己"。
//!
//! ## 逐条对应
//!
//! | 条款 | 用例 |
//! |---|---|
//! | §C.1 `mode=Normal` → 立即返回 `preset_hypotheses` | [`contract_c1_llm_normal_returns_preset_hypotheses_immediately`] |
//! | §C.1 `mode=Timeout` → 阻塞至 `timeout_ms` 后返回 `LlmError::Timeout` | [`contract_c1_llm_timeout_blocks_then_returns_timeout_error`] |
//! | §C.1 `mode=UnparsableDsl` → 返回语法非法 DSL，**由 DslValidator 触发解析失败** | [`contract_c1_llm_unparsable_is_rejected_by_the_dsl_validator`] |
//! | §C.2 `simulate` → 查表返回预置 `ValidationMetrics`，**不执行真实仿真** | [`contract_c2_physics_returns_preset_metrics_without_simulating`] |
//! | §C.3 `query` → 返回预置候选，**长度可小于 `top_k`** | [`contract_c3_vector_returns_preset_candidates_and_may_be_shorter_than_top_k`] |
//! | §C.3 `match_pattern` → 返回预置匹配结果 | [`contract_c3_graph_returns_preset_matches`] |
//! | 场景不得被装配层漏掉 | [`contract_registry_covers_every_scenario_in_the_yaml`] |

use std::time::Instant;

use uai_core::dsl::DslValidator;
use uai_core::providers::{
    GraphProvider, LlmError, LlmProvider, MotionProbe, PhysicsProvider, RigHypothesis,
    SubgraphQuery, VectorProvider,
};
use uai_mock_providers::{
    BackendRegistry, MockGraphStore, MockLlmProvider, MockPhysicsProvider, MockVectorStore,
    MOCK_SCENARIOS_YAML, UNPARSABLE_DSL,
};

/// §C.1 `mode=Normal` → **立即**返回 `preset_hypotheses`。
#[test]
fn contract_c1_llm_normal_returns_preset_hypotheses_immediately() {
    let llm =
        MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "normal").expect("scenario must exist");

    let started = Instant::now();
    let out = llm
        .invoke("evidence", 2000)
        .expect("normal mode must succeed");
    let elapsed = started.elapsed();

    // 预置候选逐字段一致（id / dsl / self_confidence / is_primary）
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].id, "h1");
    assert!(
        (out[0].self_confidence - 0.9).abs() < 1e-6,
        "self_confidence"
    );
    assert!(out[0].is_primary);
    assert_eq!(out[1].id, "h2");
    assert!(
        (out[1].self_confidence - 0.4).abs() < 1e-6,
        "self_confidence"
    );
    assert!(!out[1].is_primary);

    // 「立即」：不得阻塞到 `timeout_ms`（`mode=Timeout` 才会阻塞满）
    assert!(
        elapsed.as_millis() < 2000,
        "the normal mode must not block (took {elapsed:?})"
    );
}

/// §C.1 `mode=Timeout` → **阻塞至 `timeout_ms`** 后返回 `LlmError::Timeout`。
#[test]
fn contract_c1_llm_timeout_blocks_then_returns_timeout_error() {
    let llm =
        MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "timeout").expect("scenario must exist");

    let started = Instant::now();
    let err = llm
        .invoke("evidence", 60)
        .expect_err("the timeout mode must fail");
    let elapsed = started.elapsed();

    assert_eq!(
        err,
        LlmError::Timeout { ms: 60 },
        "the error must carry the configured timeout"
    );
    assert!(
        elapsed.as_millis() >= 60,
        "the mock must really block for the whole timeout (took {elapsed:?})"
    );
}

/// §C.1 `mode=UnparsableDsl` → 返回语法非法 DSL，**由 `DslValidator` 触发解析失败**。
///
/// 契约明确"本 Provider 不自行判定"——所以这里断言的是
/// "mock 交出了非法 DSL **且** 校验层确实拒绝它"，而不是"mock 返回了某个错误"。
#[test]
fn contract_c1_llm_unparsable_is_rejected_by_the_dsl_validator() {
    let llm =
        MockLlmProvider::from_yaml(MOCK_SCENARIOS_YAML, "unparsable").expect("scenario must exist");

    let out = llm
        .invoke("evidence", 1000)
        .expect("the mock itself succeeds");
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].dsl, UNPARSABLE_DSL);
    assert!(out[0].is_primary);
    // 场景级 `preset_self_confidence` 在此场景**生效**
    assert!(
        (out[0].self_confidence - 0.8).abs() < 1e-6,
        "self_confidence"
    );

    // 解析失败必须发生在**拥有解析规则的层**（域层 DslValidator）
    let err = DslValidator::validate(&out[0].dsl)
        .expect_err("the unparsable DSL must be rejected by the validator");
    assert_eq!(err.code(), "UAI-E-6001");
}

/// §C.2 `simulate` → 查表返回预置 `ValidationMetrics`，**不执行真实仿真**。
///
/// "不执行真实仿真"的可观测形式：**结果与输入无关** ——
/// 换一份骨架假设、换一组探针，输出必须逐字段相同。
#[test]
fn contract_c2_physics_returns_preset_metrics_without_simulating() {
    let physics = MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_fail")
        .expect("scenario must exist");

    let hypothesis = RigHypothesis {
        id: "h1".to_string(),
        dsl: "STRUCTURE main { PART part_0 { role: trunk SEGMENT seg_0 JOINT hinge } }".to_string(),
    };
    let other = RigHypothesis {
        id: "other".to_string(),
        dsl: "STRUCTURE alt { PART part_1 { role: appendage SEGMENT seg_1 JOINT ball } }"
            .to_string(),
    };
    let probes = [MotionProbe {
        name: "bend".to_string(),
        axis: [1.0, 0.0, 0.0],
        magnitude: 0.5,
    }];

    let metrics = physics
        .simulate(&hypothesis, &probes, 1000)
        .expect("preset metrics");
    let metrics2 = physics
        .simulate(&other, &probes, 1000)
        .expect("preset metrics");

    // 与预置逐字段一致
    assert!(metrics.penetration);
    assert!(
        (metrics.stretching_score - 0.9).abs() < 1e-6,
        "stretching_score"
    );
    assert!(
        (metrics.joint_instability_score - 0.1).abs() < 1e-6,
        "joint_instability_score"
    );
    assert!(!metrics.overall_pass);
    // 与输入无关 ⇒ 未执行真实仿真
    assert_eq!(metrics, metrics2);
}

/// §C.3 `query` → 返回预置候选，**长度可小于 `top_k`**。
#[test]
fn contract_c3_vector_returns_preset_candidates_and_may_be_shorter_than_top_k() {
    let vector = MockVectorStore::from_yaml(MOCK_SCENARIOS_YAML, "vector").expect("scenario");

    let out = vector.query(&[1.0, 0.0], 10);
    assert_eq!(out.len(), 2, "the preset list may be shorter than top_k");
    assert_eq!(out[0].reference, "ref-a");
    assert!((out[0].score - 0.9).abs() < 1e-6, "score");
    assert_eq!(out[1].reference, "ref-b");
    assert!((out[1].score - 0.3).abs() < 1e-6, "score");

    // `top_k` 更小时截断
    assert_eq!(vector.query(&[1.0, 0.0], 1).len(), 1);
}

/// §C.3 `match_pattern` → 返回预置匹配结果。
#[test]
fn contract_c3_graph_returns_preset_matches() {
    let graph = MockGraphStore::from_yaml(MOCK_SCENARIOS_YAML, "graph").expect("scenario");

    let out = graph.match_pattern(&SubgraphQuery::default());
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].reference, "sub-1");
    assert!((out[0].score - 0.8).abs() < 1e-6, "score");
}

/// YAML 里的每个场景都**必须**被装配层认领（推导出至少一个端口）。
///
/// 漏掉一个场景 ⇒ 该场景在配置切换的视野里**消失**，
/// 而 YAML 本身看不出任何异常 —— 这正是"配置看起来正常、切换其实没生效"的温床。
#[test]
fn contract_registry_covers_every_scenario_in_the_yaml() {
    let config =
        uai_mock_providers::MockProviderConfig::from_yaml(MOCK_SCENARIOS_YAML).expect("yaml");
    // 7 个场景：normal / timeout / unparsable / physics_fail / physics_pass /
    // vector / graph（`physics_pass` 是 EXIT-004 的「物理通过」对照资产）
    assert_eq!(config.scenarios.len(), 7);

    let registry = BackendRegistry::with_mock_scenarios(MOCK_SCENARIOS_YAML).expect("registry");
    for scenario_id in config.scenarios.keys() {
        let covered = ["llm", "physics", "vector", "graph"].iter().any(|port| {
            let backend = format!("mock:{port}/{scenario_id}");
            registry.registered_backends().contains(&backend)
        });
        assert!(
            covered,
            "scenario {scenario_id} is not reachable through any port"
        );
    }
}

/// 装配层对**未知字段**的 YAML 必须报错（拼错字段 ⇒ 静默忽略 ⇒ 假绿）。
#[test]
fn contract_registry_rejects_malformed_yaml() {
    let err = BackendRegistry::with_mock_scenarios(
        "scenarios:\n  broken:\n    preset_overall_pas: false\n",
    )
    .expect_err("a typo in the field name must be rejected");
    assert_eq!(err.code(), "UAI-E-5021");
}

/// §C.2 对照：`preset_overall_pass: true` 的场景必须**如实报通过**
///
/// 「物理失败 ⇒ 置信度降低」需要**对照组**：若 mock 资产里没有「物理通过」的场景，
/// EXIT-004 的对照实验就没有基线 —— 只能证明「否决后分低了」，
/// 却无法排除「本来分就低」这种与物理无关的解释。
///
/// 断言位置在**消费方**（本文件），与同文件其它契约用例一致。
#[test]
fn contract_c2_physics_pass_scenario_reports_pass() {
    let physics = MockPhysicsProvider::from_yaml(MOCK_SCENARIOS_YAML, "physics_pass")
        .expect("scenario must exist");

    let hypothesis = RigHypothesis {
        id: "h1".to_string(),
        dsl: "STRUCTURE main { PART part_0 { role: trunk SEGMENT seg_0 JOINT hinge } }".to_string(),
    };
    let metrics = physics
        .simulate(&hypothesis, &[], 1000)
        .expect("preset metrics");

    assert!(metrics.overall_pass, "the pass scenario must report a pass");
    assert!(
        !metrics.penetration,
        "the pass scenario must not report penetration"
    );
    assert!(
        metrics.stretching_score <= 0.5 && metrics.joint_instability_score <= 0.5,
        "the pass scenario must stay below the local failure thresholds"
    );
}
