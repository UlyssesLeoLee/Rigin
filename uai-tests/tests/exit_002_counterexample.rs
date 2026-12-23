//! EXIT-002 / AC-02 回归测试：**高 Bottleneck 但非关节**的反例不得被误判为高置信度关节。
//!
//! 依据（均为仓库既有成文标准）：
//! - `UAI-POC-EXIT-002`（`docs/04-poc-plan/05-exit-criteria.md`）：至少 1 个
//!   "高 Bottleneck 但非关节"反例资产，其**最终 Confidence**明显低于真实关节案例
//!   （`UAI-BD-TEST-002`）
//! - `UAI-FR-TOP-006`（★强约束）：禁止把 Bottleneck 直接判定为 Joint；
//!   瓶颈须与其他证据联合判断
//! - `UAI-DD-ALG-001` §7.1：瓶颈函数只产出证据分数，Joint 判定由综合判断决定
//! - `AC-02`（`docs/09-st-test-design/07-acceptance.md`）：
//!   - FIX-004 `final_confidence` 显著低于 FIX-005（建议差值 > 0.3）
//!   - FIX-004 不被输出为 Joint Candidate（高置信度）
//!   - FIX-005 关节候选 confidence > 0.7
//!
//! 对照资产：
//! - **FIX-004** 哑铃形单一刚体（高 Bottleneck、细颈**直穿** ⇒ 物理不可动）
//!   —— 文件 `tests/fixtures/edge_cases/dumbbell.obj`（与 CASE-021 夹具共用）
//! - **FIX-005** 铰接双段结构（真实关节对照组，接合处 90° 折角）
//!   —— 文件 `tests/fixtures/counterexamples/FIX-005_hinged_two_segment.obj`
//!
//! 登记见 `tests/fixtures/counterexamples/fixtures.toml`。

use std::path::{Path, PathBuf};

use uai_core::mesh::{Mesh, MeshInput};
use uai_core::pipeline::{run_pipeline_with, PipelineConfig, PipelineProviders};
use uai_core::topology;
use uai_core::topology_features::{self, RegionSet};

/// 夹具根目录（**不依赖当前工作目录**）
fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("fixtures")
}

/// 反例对资产路径
fn asset(relative: &str) -> PathBuf {
    fixture_root().join(relative)
}

/// FIX-004：哑铃形单一刚体（**高 Bottleneck 但非关节**）
const FIX_004: &str = "edge_cases/dumbbell.obj";
/// FIX-005：铰接双段结构（**真实关节对照组**）
const FIX_005: &str = "counterexamples/FIX-005_hinged_two_segment.obj";

/// 载入夹具网格
fn load(relative: &str) -> Mesh {
    let input = MeshInput::from_file(asset(relative)).expect("asset must load");
    Mesh::parse(&input).expect("asset must parse")
}

/// 与管线同口径的关节候选（`UAI-Logic-Design` §4.5 的曲率阈值 ＋
/// 自适应度数下限 ＋ `UAI-FR-TOP-006` 的折角门槛）
fn joint_candidates(relative: &str) -> Vec<uai_core::joint::JointHypothesis> {
    let mesh = load(relative);
    let graph = topology::build_topology_graph(&mesh, 1e-6).expect("topology graph");
    uai_core::joint::infer_joint_candidates(&graph, uai_core::joint::MIN_JOINT_CURVATURE)
}

/// 规则驱动链路（**无 Provider** ⇒ 走降级路径）的最终置信度
fn rule_driven_final_confidence(relative: &str) -> (f32, f32) {
    let input = MeshInput::from_file(asset(relative)).expect("asset must load");
    let config = PipelineConfig::default();
    let out = run_pipeline_with(&input, &config, &PipelineProviders::default())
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
/// 用它证明 FIX-004 **确实是高瓶颈资产** —— 否则"反例"就不成立：
/// 一个既不高瓶颈、也不像关节的资产 trivially 满足任何置信度分离断言。
///
/// 区域划分**与 CASE-021 完全一致**（颈区 ＋ 两端椭球共 3 区）：
/// 瓶颈分数是**相对邻居区域**的截面积比算出来的
/// （`UAI-DD-ALG-001`：`clamp(1 − 本区最小截面积 / 邻区平均最小截面积, 0, 1)`，
/// **无邻居 ⇒ 0.0**）⇒ 只建一个区域会让分数恒为 0，测不到任何东西。
fn counterexample_neck_bottleneck() -> f32 {
    let mesh = load(FIX_004);
    let graph = topology::build_topology_graph(&mesh, 1e-6).expect("topology graph");
    let mut regions: RegionSet = RegionSet::new();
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
    let config = topology_features::TopologyFeatureConfig::default();
    let out =
        topology_features::extract_topology(&mesh, &regions, &config).expect("topology features");
    out.evidence[&1].bottleneck_score
}

/// EXIT-002：反例必须**仍是高瓶颈资产**，但**不得**产出高置信度关节候选
///
/// 断言（逐条对应 `AC-02`）：
/// ① FIX-004 的颈区瓶颈分数落在 `[0.7, 1.0]`（CASE-021 的同一口径）
///    ⇒ 反例确实"高 Bottleneck"；
/// ② FIX-004 的**全部**关节候选置信度 < 0.5
///    ⇒ "不被输出为 Joint Candidate（高置信度）"；
/// ③ FIX-004 的关节候选集合**为空**
///    ⇒ 细颈处没有任何折痕，不是关节；
/// ④ FIX-005 存在置信度 > 0.7 的关节候选
///    ⇒ 真实关节确实被识别且高置信。
#[test]
fn test_exit_002_counterexample_is_high_bottleneck_but_not_a_joint() {
    // ① 反例确实高瓶颈（CASE-021 口径）
    let neck_bottleneck = counterexample_neck_bottleneck();
    assert!(
        (0.7..=1.0).contains(&neck_bottleneck),
        "FIX-004 neck region must stay a HIGH bottleneck asset, got {neck_bottleneck}"
    );

    let counterexample = joint_candidates(FIX_004);
    let real_joint = joint_candidates(FIX_005);

    // ② 反例不得有高置信度关节候选
    for candidate in &counterexample {
        assert!(
            candidate.confidence < 0.5,
            "FIX-004 candidate {} must stay below the high-confidence bar, got {}",
            candidate.id,
            candidate.confidence
        );
    }

    // ③ 反例的细颈没有折痕 ⇒ 候选集为空（实测口径）
    assert!(
        counterexample.is_empty(),
        "FIX-004 must yield no joint candidate (smooth neck, no crease), got {}",
        counterexample.len()
    );

    // ④ 真实关节必须有高置信候选
    let joint_high = real_joint.iter().filter(|c| c.confidence > 0.7).count();
    assert!(
        joint_high >= 1,
        "FIX-005 must contain at least one joint candidate above 0.7 confidence, got {joint_high}"
    );
}

/// EXIT-002：真实关节的置信度必须**显著高于**反例
///
/// `AC-02`：「FIX-005 关节候选 confidence > 0.7」且与反例的差值 > 0.3。
#[test]
fn test_exit_002_joint_confidence_far_below_real_joint() {
    let counterexample = joint_candidates(FIX_004);
    let real_joint = joint_candidates(FIX_005);

    assert!(
        !real_joint.is_empty(),
        "FIX-005 must produce joint candidates"
    );
    let counter_best = counterexample.first().map_or(0.0, |c| c.confidence);
    let joint_best = real_joint[0].confidence;

    assert!(
        joint_best > 0.7,
        "FIX-005 best joint candidate confidence must exceed 0.7, got {joint_best}"
    );
    let gap = joint_best - counter_best;
    assert!(
        gap > 0.3,
        "FIX-005 must exceed FIX-004 by more than 0.3, got {gap} \
         (FIX-004={counter_best}, FIX-005={joint_best})"
    );

    // 差异必须来自**关节性证据**，不是来自瓶颈强度
    // （反例的颈区瓶颈分数已在上一条用例中证明为高）
    assert!(
        real_joint[0].evidence.articulation_score > 0.0,
        "FIX-005 must carry non-zero joint-ness evidence"
    );
}

/// EXIT-002：完整链路（规则驱动路径）的最终置信度必须分离
///
/// `UAI-DD-ALG-003` §7.3 把假设的最终置信度记作 `h.final_confidence`
/// （ST 设计「fail 假设 `final_confidence` 降权」用的正是这一口径）。
/// 本用例同时校验**假设级**与**管线汇总级**两级置信度都显著分离 ——
/// 后者是消费方（CLI / API）实际读到的数字。
#[test]
fn test_exit_002_pipeline_final_confidence_separates_counterexample() {
    let (counter_hypothesis, counter_pipeline) = rule_driven_final_confidence(FIX_004);
    let (joint_hypothesis, joint_pipeline) = rule_driven_final_confidence(FIX_005);

    // 假设级 final_confidence（§7.3 口径）
    assert!(
        joint_hypothesis - counter_hypothesis > 0.3,
        "hypothesis final_confidence must differ by more than 0.3 \
         (FIX-004={counter_hypothesis}, FIX-005={joint_hypothesis})"
    );
    assert!(
        counter_hypothesis < joint_hypothesis,
        "FIX-004 final_confidence must be lower than FIX-005 \
         (FIX-004={counter_hypothesis}, FIX-005={joint_hypothesis})"
    );

    // 管线汇总级置信度（消费方读到的数字）
    assert!(
        counter_pipeline < joint_pipeline,
        "the composed confidence must be lower for the counterexample \
         (FIX-004={counter_pipeline}, FIX-005={joint_pipeline})"
    );
    assert!(
        joint_pipeline - counter_pipeline > 0.2,
        "the composed confidence must separate by more than 0.2 \
         (FIX-004={counter_pipeline}, FIX-005={joint_pipeline})"
    );
}
