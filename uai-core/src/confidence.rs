//! # 置信度与解释汇总（`UAI-BD-FUNC-008` / `UAI-DD-MOD-010`）
//!
//! 依 `UAI-BD-FUNC-008 §5.8` 与 `UAI-DD-MOD-010`：综合**规则触发证据**、
//! **检索相似度**、**LLM 自报置信度**、**物理验证结果**，计算最终 Confidence，
//! 并生成**正/负证据分离**的解释与备选假设摘要。
//!
//! ## 加权公式（CASE-091）
//!
//! ```text
//! final = Σ(weight_i × value_i) / Σ(weight_i)
//! ```
//!
//! 默认权重（`UAI-DD-MOD-010-A`）：
//!
//! | 分量 | 默认权重 |
//! |---|---|
//! | `rule_evidence` | 0.3 |
//! | `retrieval_similarity` | 0.2 |
//! | `llm_self_confidence` | 0.2 |
//! | `physics_score` | 0.3 |
//!
//! 自检：`0.3·0.8 + 0.2·0.6 + 0.2·0.7 + 0.3·0.9 = 0.78`。
//!
//! ## 降级 = **降权**，不是置零（CASE-092 / CASE-093）
//!
//! | 降级标志 | 影响 |
//! |---|---|
//! | `LlmDegraded` | `llm_self_confidence` 分量权重 × 0.5 |
//! | `PhysicsSkipped` | `physics_score` 分量权重 × 0.5 |
//!
//! 缺失分量取**中性先验 0.5**（不是 0，也不是 1）。
//! 置 0 会把"没做"读成"做得很差"；置 1 会虚报置信度。
//! 降权后其余分量**重新归一化**，保证 `final ∈ [0, 1]`。

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

use crate::hypothesis::Hypothesis;
use crate::retrieval::SimilarPattern;
use crate::rig_types::DegradedMode;
use crate::validation::ValidationReport;

/// 中性先验（分量缺失时使用）
pub const NEUTRAL_PRIOR: f32 = 0.5;
/// 降级分量的权重折扣
pub const DEGRADED_WEIGHT_FACTOR: f32 = 0.5;

/// 置信度分量权重
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ConfidenceWeights {
    /// 规则触发证据权重
    pub rule_evidence: f32,
    /// 检索相似度权重
    pub retrieval: f32,
    /// LLM 自报置信度权重
    pub llm: f32,
    /// 物理验证得分权重
    pub physics: f32,
}

impl Default for ConfidenceWeights {
    fn default() -> Self {
        Self {
            rule_evidence: 0.3,
            retrieval: 0.2,
            llm: 0.2,
            physics: 0.3,
        }
    }
}

/// 置信度计算输入
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfidenceInputs {
    /// 规则触发证据强度 `[0, 1]`
    pub rule_evidence: f32,
    /// 检索相似度 `[0, 1]`
    pub retrieval_similarity: f32,
    /// LLM 自报置信度；`None` 表示 LLM 未参与或已降级
    pub llm_self_confidence: Option<f32>,
    /// 物理得分；`None` 表示物理验证被跳过
    pub physics_score: Option<f32>,
    /// 降级模式标志
    pub degraded: Vec<DegradedMode>,
}

impl ConfidenceInputs {
    /// 新建（无降级）
    pub fn new(
        rule_evidence: f32,
        retrieval_similarity: f32,
        llm_self_confidence: Option<f32>,
        physics_score: Option<f32>,
    ) -> Self {
        Self {
            rule_evidence,
            retrieval_similarity,
            llm_self_confidence,
            physics_score,
            degraded: Vec::new(),
        }
    }
}

/// 计算最终置信度
///
/// **确定性**：纯函数，不访问外部状态。
pub fn calculate_confidence(inputs: &ConfidenceInputs, weights: &ConfidenceWeights) -> f32 {
    let llm_degraded = inputs.degraded.contains(&DegradedMode::LlmDegraded);
    let physics_degraded = inputs.degraded.contains(&DegradedMode::PhysicsSkipped);

    let llm_value = inputs
        .llm_self_confidence
        .unwrap_or(NEUTRAL_PRIOR)
        .clamp(0.0, 1.0);
    let physics_value = inputs
        .physics_score
        .unwrap_or(NEUTRAL_PRIOR)
        .clamp(0.0, 1.0);

    let mut llm_weight = weights.llm.max(0.0);
    let mut physics_weight = weights.physics.max(0.0);
    if llm_degraded {
        llm_weight *= DEGRADED_WEIGHT_FACTOR;
    }
    if physics_degraded {
        physics_weight *= DEGRADED_WEIGHT_FACTOR;
    }

    let rule_weight = weights.rule_evidence.max(0.0);
    let retrieval_weight = weights.retrieval.max(0.0);

    let total_weight = rule_weight + retrieval_weight + llm_weight + physics_weight;
    if total_weight <= f32::EPSILON {
        return 0.0;
    }

    let weighted = rule_weight * inputs.rule_evidence.clamp(0.0, 1.0)
        + retrieval_weight * inputs.retrieval_similarity.clamp(0.0, 1.0)
        + llm_weight * llm_value
        + physics_weight * physics_value;

    (weighted / total_weight).clamp(0.0, 1.0)
}

/// 备选假设摘要
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Alternative {
    /// 假设 ID
    pub id: String,
    /// 摘要
    pub summary: String,
    /// 置信度
    pub confidence: f32,
}

/// 物理验证结果摘要
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidationSummary {
    /// 是否通过（`None` = 被跳过）
    pub overall_pass: Option<bool>,
    /// 是否穿透
    pub penetration: bool,
    /// 拉伸得分
    pub stretching_score: f32,
    /// 关节不稳定得分
    pub joint_instability_score: f32,
    /// 物理得分（`None` = 被跳过）
    pub physics_score: Option<f32>,
    /// 失败原因
    pub failure_reasons: Vec<String>,
}

/// 结构化解释（CASE-095 的五要素 + 正负证据分离）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Explanation {
    /// 最终置信度
    pub confidence: f32,
    /// 正向证据
    pub positive_evidence: Vec<String>,
    /// 负向证据
    pub negative_evidence: Vec<String>,
    /// 备选假设摘要
    pub alternatives_summary: Vec<Alternative>,
    /// 结论理由
    pub reason: String,
    /// 物理验证结果
    pub validation_result: Option<ValidationSummary>,
}

/// 构造**空解释**（CASE-097：没有任何假设时）
///
/// 没有假设 ⇒ 没有"被评估的对象" ⇒ 置信度必须为 `0.0`，
/// 且**不得**列出任何正向证据（否则等于凭空宣称"有证据支撑"）。
///
/// 注意：这里不能让 `calculate_confidence` 的中性先验 `0.5` 泄漏出去 ——
/// 那是"分量缺失"的处置，不是"结论为 0"的处置。
fn empty_explanation(inputs: &ConfidenceInputs) -> Explanation {
    let mut negative_evidence = vec!["no hypothesis was produced".to_string()];
    for flag in &inputs.degraded {
        negative_evidence.push(format!("degraded mode: {}", flag.as_str()));
    }
    Explanation {
        confidence: 0.0,
        positive_evidence: Vec::new(),
        negative_evidence,
        alternatives_summary: Vec::new(),
        reason: "no hypothesis was produced; confidence is 0".to_string(),
        validation_result: None,
    }
}

/// 组合解释
pub fn compose_explanation(
    inputs: &ConfidenceInputs,
    weights: &ConfidenceWeights,
    hypotheses: &[Hypothesis],
    validations: &[ValidationReport],
    similar_patterns: &[SimilarPattern],
) -> Explanation {
    // CASE-097: 空假设列表 ⇒ **空解释**（`Ok(EmptyExplanation)`，不 panic）
    if hypotheses.is_empty() {
        return empty_explanation(inputs);
    }

    let confidence = calculate_confidence(inputs, weights);

    let primary = hypotheses.iter().find(|h| h.is_primary).or_else(|| {
        hypotheses.iter().max_by(|a, b| {
            a.confidence
                .partial_cmp(&b.confidence)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    let primary_id = primary.map(|h| h.id.as_str());
    let report = validations
        .iter()
        .find(|r| Some(r.hypothesis_id.as_str()) == primary_id);

    let mut positive_evidence = Vec::new();
    let mut negative_evidence = Vec::new();

    // 规则证据为 0 ⇒ 进**负**证据（与检索分量、LLM 分量同一口径）。
    // 旧实现**无条件**把 "rule evidence 0.0000 × 0.30" 列为**正向**证据 ——
    // 那等于宣称"有证据支撑"，属虚报。
    if inputs.rule_evidence > f32::EPSILON {
        positive_evidence.push(format!(
            "rule evidence {:.4} × {:.2}",
            inputs.rule_evidence.clamp(0.0, 1.0),
            weights.rule_evidence
        ));
    } else {
        negative_evidence.push("no rule evidence".to_string());
    }
    if inputs.retrieval_similarity > f32::EPSILON {
        positive_evidence.push(format!(
            "retrieval similarity {:.4} × {:.2} ({} similar pattern(s))",
            inputs.retrieval_similarity.clamp(0.0, 1.0),
            weights.retrieval,
            similar_patterns.len()
        ));
    } else {
        negative_evidence.push("no similar pattern retrieved".to_string());
    }
    match inputs.llm_self_confidence {
        Some(c) if c > f32::EPSILON => positive_evidence.push(format!(
            "llm self confidence {:.4} × {:.2}",
            c.clamp(0.0, 1.0),
            weights.llm
        )),
        // 分量为 0 ⇒ **不构成**正向证据。
        //
        // 物理否决（`UAI-POC-EXIT-004`）会把假设的自报置信度折扣到 0 ——
        // 此时若仍把「llm self confidence 0.0000」列进**正向证据**，
        // 等于宣称"有证据支撑"，而它的贡献恰恰是 0：属**虚报**。
        Some(_) => negative_evidence.push("llm self confidence is zero".to_string()),
        None => negative_evidence.push("llm confidence unavailable".to_string()),
    }
    for flag in &inputs.degraded {
        negative_evidence.push(format!("degraded mode: {}", flag.as_str()));
    }

    let validation_result = report.map(|r| {
        for reason in &r.failure_reasons {
            negative_evidence.push(format!("validation failure: {reason}"));
        }
        ValidationSummary {
            overall_pass: r.overall_pass,
            penetration: r.metrics.penetration,
            stretching_score: r.metrics.stretching_score,
            joint_instability_score: r.metrics.joint_instability_score,
            physics_score: r.physics_score(),
            failure_reasons: r.failure_reasons.clone(),
        }
    });

    let alternatives_summary: Vec<Alternative> = hypotheses
        .iter()
        .filter(|h| Some(h.id.as_str()) != primary_id)
        .map(|h| Alternative {
            id: h.id.clone(),
            summary: format!(
                "{} (confidence {:.4}, source {:?})",
                h.id, h.confidence, h.origin
            ),
            confidence: h.confidence,
        })
        .collect();

    let reason = match primary {
        None => "no hypothesis was produced; confidence is 0".to_string(),
        Some(h) => format!(
            "primary hypothesis '{}' (self confidence {:.4}) combined with rule evidence {:.4}, retrieval {:.4}, physics {} → {:.4}",
            h.id,
            h.confidence,
            inputs.rule_evidence,
            inputs.retrieval_similarity,
            inputs
                .physics_score
                .map_or_else(|| "skipped".to_string(), |p| format!("{p:.4}")),
            confidence
        ),
    };

    Explanation {
        confidence,
        positive_evidence,
        negative_evidence,
        alternatives_summary,
        reason,
        validation_result,
    }
}

/// 假设排序（CASE-096）
///
/// 严格降序；**同分维持原始顺序**（稳定排序），并回填 `rank` 字段。
pub fn rank_hypotheses(hypotheses: &mut [Hypothesis]) {
    let mut indexed: Vec<(usize, f32)> = hypotheses
        .iter()
        .enumerate()
        .map(|(i, h)| (i, h.confidence))
        .collect();
    indexed.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    // **真正重排**：按排序结果重建数组，并把 `rank` 回填到**新位置**上。
    //
    // 旧实现只把 `rank` 写回**原下标**，数组顺序原封不动 ——
    // 于是「文档承诺的严格降序」没兑现，而流水线的编译顺序
    // （`compile_first` 按数组顺序试）也就**不是**置信度顺序。
    let mut ranked: Vec<Hypothesis> = Vec::with_capacity(hypotheses.len());
    for (rank, (index, _)) in indexed.iter().enumerate() {
        let mut h = hypotheses[*index].clone();
        h.rank = Some(u32::try_from(rank).unwrap_or(u32::MAX));
        ranked.push(h);
    }
    hypotheses.clone_from_slice(&ranked);
}

/// 物理否决 ⇒ 置信度折扣 ＋ 重排（`UAI-POC-EXIT-004`）
///
/// 口径：被物理验证**否决**（`overall_pass == Some(false)`）的假设，
/// 其自报置信度按**物理得分**折扣 —— `confidence' = confidence × physics_score`，
/// 随后**重新排名**（[`rank_hypotheses`]）——
/// 于是「被物理否决的假设 rank 靠后」成为**可观察**的事实，而不只是文档承诺。
///
/// | `physics_score` | 含义 | 折扣 |
/// |---|---|---|
/// | `1.0` | 物理满分（此路径不会到达：满分即通过） | 不变 |
/// | `0.0` | 物理完全否决（穿透 ＋ 高拉伸/不稳定） | 归零 |
/// | `None` | **没有数据**（未验证） | **不折扣** |
///
/// 「没做」≠「做失败」：没有验证数据时**不得**折扣 ——
/// 否则会把「没验证过」读成「验证不通过」，凭空压低一条假设的分。
///
/// 返回值：该假设是否被折扣（`false` = 未找到该假设，或没有验证数据）。
pub fn demote_vetoed_hypothesis(
    hypotheses: &mut [Hypothesis],
    vetoed_id: &str,
    physics_score: Option<f32>,
) -> bool {
    let Some(score) = physics_score else {
        return false;
    };
    let Some(idx) = hypotheses.iter().position(|h| h.id == vetoed_id) else {
        return false;
    };
    let factor = score.clamp(0.0, 1.0);
    hypotheses[idx].confidence = (hypotheses[idx].confidence * factor).clamp(0.0, 1.0);
    rank_hypotheses(hypotheses);
    true
}

/// 导出置信度校准数据（CASE-099）
///
/// 输入 `(predicted, actual)` 对，输出可序列化的校准样本，
/// 供离线计算 ECE / Brier Score。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibrationSample {
    /// 预测置信度
    pub predicted: f32,
    /// 实际结果（1.0 = 成立）
    pub actual: f32,
}

/// 构造校准数据
pub fn export_calibration_data(pairs: &[(f32, f32)]) -> Vec<CalibrationSample> {
    pairs
        .iter()
        .map(|(predicted, actual)| CalibrationSample {
            predicted: predicted.clamp(0.0, 1.0),
            actual: actual.clamp(0.0, 1.0),
        })
        .collect()
}

/// 模块实现状态标记
pub(crate) const MODULE_STATUS: &str = "implemented: 置信度与解释汇总已实装 (FUNC-008 / MOD-010)";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hypothesis::HypothesisOrigin;
    use crate::providers::ValidationMetrics;

    fn hypothesis(id: &str, confidence: f32, primary: bool) -> Hypothesis {
        Hypothesis {
            id: id.into(),
            dsl: "STRUCTURE s {}".into(),
            confidence,
            is_primary: primary,
            source_rule_refs: vec![],
            origin: HypothesisOrigin::Llm,
            rank: None,
        }
    }

    fn report(passed: bool, skipped: bool) -> ValidationReport {
        ValidationReport {
            hypothesis_id: "h1".into(),
            overall_pass: if skipped { None } else { Some(passed) },
            validation_skipped: skipped,
            metrics: ValidationMetrics {
                penetration: !passed,
                stretching_score: 0.1,
                joint_instability_score: 0.1,
                overall_pass: passed,
            },
            failure_reasons: if passed {
                vec![]
            } else {
                vec!["penetration detected".into()]
            },
            degraded_mode_flags: if skipped {
                vec![DegradedMode::PhysicsSkipped]
            } else {
                vec![]
            },
            provider: "Stub".into(),
        }
    }

    /// CASE-091: 加权计算 = 0.78
    #[test]
    fn test_case_091_weighted_confidence() {
        let inputs = ConfidenceInputs::new(0.8, 0.6, Some(0.7), Some(0.9));
        let weights = ConfidenceWeights::default();
        let c = calculate_confidence(&inputs, &weights);
        assert!((c - 0.78).abs() < 0.01, "expected 0.78, got {c}");
    }

    /// CASE-092: `LlmDegraded` → llm 分量**降权**（0.5x），**不是置零**。
    ///
    /// 旧断言把"分量**值**"（`None` vs `Some(0.7)`）与"**权重**"同时改了 ⇒
    /// 无论降权有没有生效，两个数都不同 ⇒ 断言**恒真**。
    /// 独立审核用变异 M2（移除 ×0.5 降权）实测该断言**照绿**，证实无牙齿。
    ///
    /// 本测试**只切换降级标志**，其余分量完全相同。
    #[test]
    fn test_case_092_llm_degraded_downweights() {
        let weights = ConfidenceWeights::default();
        let base = ConfidenceInputs::new(0.8, 0.6, Some(0.7), Some(0.9));

        let mut degraded_inputs = base.clone();
        degraded_inputs.degraded.push(DegradedMode::LlmDegraded);
        let degraded = calculate_confidence(&degraded_inputs, &weights);
        let normal = calculate_confidence(&base, &weights);

        // (1) 只切换降级标志 ⇒ 结果必须变（否则降权根本没生效）
        assert!(
            (degraded - normal).abs() > 1e-6,
            "degraded {degraded} must differ from normal {normal}"
        );

        // (2) 降权**不是置零**：置零（llm 分量贡献 0）必须与降权后的值不同
        let mut zeroed_inputs = base.clone();
        zeroed_inputs.llm_self_confidence = Some(0.0);
        let zeroed = calculate_confidence(&zeroed_inputs, &weights);
        assert!(
            (degraded - zeroed).abs() > 1e-6,
            "degraded {degraded} must differ from zeroed {zeroed} (downweight ≠ zeroing)"
        );

        // (3) 仍然有效
        assert!((0.0..=1.0).contains(&degraded));
    }

    /// CASE-093: `PhysicsSkipped` → physics 分量**降权**（0.5x）。
    ///
    /// 同 CASE-092：**只切换降级标志**，其余分量保持相同。
    #[test]
    fn test_case_093_physics_skipped_downweights() {
        let weights = ConfidenceWeights::default();
        let base = ConfidenceInputs::new(0.8, 0.6, Some(0.7), Some(0.9));

        let mut degraded_inputs = base.clone();
        degraded_inputs.degraded.push(DegradedMode::PhysicsSkipped);
        let degraded = calculate_confidence(&degraded_inputs, &weights);
        let normal = calculate_confidence(&base, &weights);

        assert!(
            (degraded - normal).abs() > 1e-6,
            "degraded {degraded} must differ from normal {normal}"
        );

        // 降权 ≠ 置零
        let mut zeroed_inputs = base.clone();
        zeroed_inputs.physics_score = Some(0.0);
        let zeroed = calculate_confidence(&zeroed_inputs, &weights);
        assert!(
            (degraded - zeroed).abs() > 1e-6,
            "degraded {degraded} must differ from zeroed {zeroed} (downweight ≠ zeroing)"
        );

        assert!((0.0..=1.0).contains(&degraded));
    }

    /// CASE-094: 正负证据**分离**，互不混合。
    ///
    /// 规格前置条件（`docs/07-ut-test-design/10-test-cases-modules.md` CASE-094）：
    /// 「假设 `h` 含: positive=`[rule_evidence, retrieval_match]`, negative=`[...]`」
    /// ⇒ 必须**有假设**参与汇总；空假设走 CASE-097 的空解释分支。
    #[test]
    fn test_case_094_positive_and_negative_evidence_separated() {
        let inputs = ConfidenceInputs::new(0.8, 0.0, None, Some(0.5));
        let hyps = vec![hypothesis("h1", 0.8, true)];
        let ex = compose_explanation(&inputs, &ConfidenceWeights::default(), &hyps, &[], &[]);
        assert!(ex
            .positive_evidence
            .iter()
            .any(|e| e.contains("rule evidence")));
        assert!(ex
            .negative_evidence
            .iter()
            .any(|e| e.contains("no similar pattern")));
        assert!(ex
            .negative_evidence
            .iter()
            .any(|e| e.contains("llm confidence unavailable")));
        // 正证据里不得出现负证据文案
        assert!(!ex
            .positive_evidence
            .iter()
            .any(|e| e.contains("no similar pattern")));
    }

    /// CASE-095: 解释含五要素。
    #[test]
    fn test_case_095_explanation_has_five_elements() {
        let hyps = vec![hypothesis("h1", 0.9, true), hypothesis("h2", 0.4, false)];
        let inputs = ConfidenceInputs::new(0.8, 0.6, Some(0.7), Some(0.9));
        let ex = compose_explanation(
            &inputs,
            &ConfidenceWeights::default(),
            &hyps,
            &[report(true, false)],
            &[SimilarPattern {
                pattern_ref: "p".into(),
                vector_similarity: 0.6,
                graph_match_score: None,
                source_instance_id: "i".into(),
            }],
        );
        assert!((0.0..=1.0).contains(&ex.confidence));
        assert_eq!(ex.alternatives_summary.len(), 1);
        assert!(!ex.reason.is_empty());
        assert!(ex.validation_result.is_some());
    }

    /// CASE-096: 排序稳定 + rank 回填。
    ///
    /// 规格（`docs/07-ut-test-design/10-test-cases-modules.md` CASE-096）：
    /// 「**严格降序**; ties 维持原始顺序 (stable sort); rank 字段填充 0..N-1」
    /// ⇒ 断言必须覆盖**数组顺序本身**，不只是 `rank` 字段 ——
    /// 只断言 rank 的话，数组没被重排也能过（那正是本轮修掉的 HIGH-C 缺陷）。
    #[test]
    fn test_case_096_rank_is_stable_and_fills_rank() {
        let mut hyps = vec![
            hypothesis("a", 0.5, false),
            hypothesis("b", 0.9, false),
            hypothesis("c", 0.5, false),
        ];
        rank_hypotheses(&mut hyps);
        // 严格降序：b(0.9) 在前
        assert_eq!(hyps[0].id, "b");
        assert_eq!(hyps[0].rank, Some(0));
        // 同分维持原始顺序：a 在 c 之前
        assert_eq!(hyps[1].id, "a");
        assert_eq!(hyps[1].rank, Some(1));
        assert_eq!(hyps[2].id, "c");
        assert_eq!(hyps[2].rank, Some(2));
        // 置信度确实非增
        for w in hyps.windows(2) {
            assert!(
                w[0].confidence >= w[1].confidence,
                "confidence must be non-increasing: {hyps:?}"
            );
        }
    }

    /// CASE-097: 空假设列表安全返回。
    #[test]
    fn test_case_097_empty_hypotheses_is_safe() {
        let inputs = ConfidenceInputs::new(0.0, 0.0, None, None);
        let ex = compose_explanation(&inputs, &ConfidenceWeights::default(), &[], &[], &[]);
        assert!(ex.confidence.abs() < f32::EPSILON);
        assert!(ex.alternatives_summary.is_empty());
        // 空假设 ⇒ 不得列出任何**正向证据**（凭空宣称"有证据"即为虚报）
        assert!(
            ex.positive_evidence.is_empty(),
            "no hypothesis must not produce positive evidence: {:?}",
            ex.positive_evidence
        );
        assert!(ex.reason.contains("no hypothesis"));
    }

    /// CASE-098: 置信度越界保护。
    #[test]
    fn test_case_098_confidence_is_clamped() {
        for (r, ret, llm, phy) in [
            (10.0f32, 10.0f32, Some(10.0f32), Some(10.0f32)),
            (-5.0, -5.0, Some(-5.0), Some(-5.0)),
        ] {
            let inputs = ConfidenceInputs::new(r, ret, llm, phy);
            let c = calculate_confidence(&inputs, &ConfidenceWeights::default());
            assert!((0.0..=1.0).contains(&c), "clamped confidence = {c}");
        }
    }

    /// CASE-099: 校准数据可导出且可序列化。
    #[test]
    fn test_case_099_calibration_export() {
        let data = export_calibration_data(&[(0.9, 1.0), (0.2, 0.0)]);
        assert_eq!(data.len(), 2);
        let json = serde_json::to_string(&data).expect("serializable");
        assert!(json.contains("predicted"));
    }

    /// 守卫测试：本模块**已实装**
    #[test]
    fn test_module_confidence_status_marker() {
        assert!(
            crate::confidence::MODULE_STATUS.starts_with("implemented: "),
            "已实装功能的模块必须自称 implemented: got {:?}",
            crate::confidence::MODULE_STATUS
        );
    }

    /// EXIT-004：物理否决 ⇒ 置信度按物理得分折扣 ＋ **重排**（rank 靠后）
    #[test]
    fn test_demote_vetoed_hypothesis_discounts_and_reorders() {
        let mut hyps = vec![hypothesis("h1", 0.9, true), hypothesis("h2", 0.4, false)];
        assert!(demote_vetoed_hypothesis(&mut hyps, "h1", Some(0.0)));

        let h1 = hyps.iter().find(|h| h.id == "h1").expect("h1");
        let h2 = hyps.iter().find(|h| h.id == "h2").expect("h2");
        // 被否决者被折扣；其它假设**不受牵连**
        assert!(
            (h1.confidence - 0.0).abs() < 1e-6,
            "the vetoed hypothesis must be discounted, got {}",
            h1.confidence
        );
        assert!(
            (h2.confidence - 0.4).abs() < 1e-6,
            "the other hypothesis must stay untouched, got {}",
            h2.confidence
        );
        // rank 靠后
        assert!(
            h1.rank.unwrap_or(0) > h2.rank.unwrap_or(u32::MAX),
            "the vetoed hypothesis must rank behind: h1={:?} h2={:?}",
            h1.rank,
            h2.rank
        );
    }

    /// 「没做」≠「做失败」：没有验证数据（`physics_score = None`）时**不得**折扣
    #[test]
    fn test_demote_vetoed_hypothesis_skips_when_no_score() {
        let mut hyps = vec![hypothesis("h1", 0.9, true)];
        assert!(!demote_vetoed_hypothesis(&mut hyps, "h1", None));
        assert!(
            (hyps[0].confidence - 0.9).abs() < 1e-6,
            "without a score there is nothing to discount, got {}",
            hyps[0].confidence
        );
    }

    /// 未知 ID ⇒ 不得误伤任何假设
    #[test]
    fn test_demote_vetoed_hypothesis_ignores_unknown_id() {
        let mut hyps = vec![hypothesis("h1", 0.9, true)];
        assert!(!demote_vetoed_hypothesis(&mut hyps, "nope", Some(0.0)));
        assert!((hyps[0].confidence - 0.9).abs() < 1e-6);
    }
}
