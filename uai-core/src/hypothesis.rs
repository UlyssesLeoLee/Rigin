//! # LLM 结构假设生成（`UAI-BD-FUNC-005` / `UAI-DD-MOD-007`）
//!
//! 依 `UAI-BD-FUNC-005 §5.5` 与 `UAI-DD-MOD-007`：以**结构化证据摘要**
//! （非原始几何）组装 Prompt，调用 LLM 推理端口，得到"主假设 + 备选假设"，
//! 每项以 Structural DSL 表达并附带自报置信度。
//!
//! ## 降级路径（规格强制要求，CASE-065）
//!
//! > "LLM 调用失败或返回不可解析 DSL 时，须触发降级路径（如回退至纯规则驱动假设），
//! > **不得让整体流程失败**"
//!
//! | 路径 | 触发条件 | 产物 |
//! |---|---|---|
//! | [`HypothesisOrigin::Llm`] | LLM 调用成功**且**至少一条候选 DSL 可解析 | LLM 候选（过滤掉不可解析者） |
//! | [`HypothesisOrigin::RuleFallback`] | 无 LLM 端口 / 调用失败 / 候选**全部**不可解析 | 确定性规则驱动假设 |
//!
//! ## 主备选假设数 ≥ 2（CASE-068）
//!
//! `UAI-FR-AI-003` 要求主假设**与**备选假设。LLM 只给出 1 条可用候选时，
//! 自动补入规则驱动假设作为备选（保证 `is_primary` 恰好 1 条、总数 ≥ 2）。
//!
//! ## Prompt 口径（CASE-062 / CASE-070）
//!
//! Prompt 含**固定 key**：`system_role` / `evidence_summary` / `similar_patterns` /
//! `output_schema_spec`，外加版本号。
//! **禁止**包含任何凭据（API key / token）—— Prompt 只由证据摘要与
//! 相似模式构成，二者都不来自环境变量。

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

use crate::dsl::compile_dsl;
use crate::error::{Result, UaiError};
use crate::evidence::GeometryEvidence;
use crate::joint::JointHypothesis;
use crate::partition::StructuralPartGraph;
use crate::providers::LlmProvider;
use crate::retrieval::SimilarPattern;
use crate::rig_types::JointType;

/// Prompt 模板版本
///
/// **固定值**而非当前日期：Prompt 模板参与回归测试，
/// 用日期会让"同输入同输出"这一确定性要求失效。
pub const PROMPT_VERSION: &str = "v1";

/// 假设来源
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HypothesisOrigin {
    /// 由 LLM 推理端口产生
    Llm,
    /// 降级：纯规则驱动
    RuleFallback,
}

/// 结构假设
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hypothesis {
    /// 假设 ID
    pub id: String,
    /// DSL 文本
    pub dsl: String,
    /// 置信度 `[0, 1]`
    pub confidence: f32,
    /// 是否为主假设
    pub is_primary: bool,
    /// 触发的规则引用
    pub source_rule_refs: Vec<String>,
    /// 来源
    pub origin: HypothesisOrigin,
    /// 排序名次（`None` = 未排序）
    pub rank: Option<u32>,
}

/// 假设生成器
pub struct HypothesisGenerator<'a> {
    llm: Option<&'a dyn LlmProvider>,
    timeout_ms: u64,
    max_candidates: usize,
}

impl<'a> HypothesisGenerator<'a> {
    /// 新建
    ///
    /// - `llm`：`None` 表示不启用 LLM 路径（直接走规则降级）。
    /// - `timeout_ms`：单次 LLM 调用超时（透传给端口）。
    /// - `max_candidates`：最多保留的候选数（主假设优先）。
    pub fn new(llm: Option<&'a dyn LlmProvider>, timeout_ms: u64, max_candidates: usize) -> Self {
        Self {
            llm,
            timeout_ms,
            max_candidates: max_candidates.max(1),
        }
    }

    /// 生成假设
    ///
    /// 永不因 LLM 失败而返回 `Err`：LLM 路径不可用时自动降级为规则驱动假设。
    ///
    /// # Errors
    /// 规则降级路径本身构造失败（分区图为空）时返回
    /// [`UaiError::JointInferenceFailed`]。
    pub fn generate(
        &self,
        evidence: &GeometryEvidence,
        part_graph: &StructuralPartGraph,
        joint_candidates: &[JointHypothesis],
        similar_patterns: &[SimilarPattern],
    ) -> Result<Vec<Hypothesis>> {
        let fallback = || rule_driven_hypotheses(part_graph, joint_candidates);

        let Some(llm) = self.llm else {
            return fallback();
        };

        let prompt = compose_prompt(evidence, part_graph, similar_patterns);
        let candidates = match llm.invoke(&prompt, self.timeout_ms) {
            Ok(candidates) => candidates,
            Err(e) => {
                tracing::warn!(error = %e, "LLM 调用失败，降级到规则驱动假设");
                return fallback();
            }
        };

        let mut out: Vec<Hypothesis> = candidates
            .into_iter()
            // **必须用 `compile_dsl` 过滤，而不是 `parse_dsl`**：
            // `parse_dsl` 只做语法 + AST 投影，**不**跑语义校验
            // （孤悬 JOINT / 重名 PART / 无 SEGMENT 的 PART 等），
            // 而流水线编译用的是 `compile_dsl`（含语义校验）。
            // 两套口径不一致 ⇒ **语义非法**的候选会被当作"可用假设"保留，
            // 甚至成为主假设 ⇒ 置信度被归因于一个**编译必然失败**的假设（虚报）。
            .filter(|c| compile_dsl(&c.dsl).is_ok())
            .map(|c| Hypothesis {
                id: c.id,
                dsl: c.dsl,
                confidence: c.self_confidence.clamp(0.0, 1.0),
                is_primary: c.is_primary,
                source_rule_refs: vec![],
                origin: HypothesisOrigin::Llm,
                rank: None,
            })
            .collect();

        if out.is_empty() {
            tracing::warn!("LLM 返回的候选全部不可解析，降级到规则驱动假设");
            return fallback();
        }

        // 保证恰有一个主假设
        if !out.iter().any(|h| h.is_primary) {
            out[0].is_primary = true;
        }
        out.truncate(self.max_candidates);

        // CASE-068: 主备选假设数 ≥ 2 —— 不足时补入规则驱动假设作为备选
        if out.len() < 2 {
            let mut fb = fallback()?;
            if let Some(h) = fb.first_mut() {
                h.is_primary = false;
                h.id = format!("{}-fallback", h.id);
            }
            out.extend(fb);
        }

        Ok(out)
    }
}

/// 组装 Prompt（CASE-062）
///
/// 固定 key：`system_role` / `evidence_summary` / `similar_patterns` /
/// `output_schema_spec` + 版本号。
pub fn compose_prompt(
    evidence: &GeometryEvidence,
    part_graph: &StructuralPartGraph,
    similar_patterns: &[SimilarPattern],
) -> String {
    use std::fmt::Write as _;

    let mut out = String::new();
    let _ = writeln!(out, "system_role: {PROMPT_VERSION}");
    let _ = writeln!(out, "system_role: structural rigging assistant");
    let _ = writeln!(out, "evidence_summary:");
    for (key, value) in &evidence.features {
        let _ = writeln!(out, "  {key}: {value:.6}");
    }
    let _ = writeln!(out, "  region_count: {}", part_graph.regions.len());
    let _ = writeln!(out, "  schema_version: {}", evidence.schema_version);
    let _ = writeln!(out, "similar_patterns:");
    if similar_patterns.is_empty() {
        let _ = writeln!(out, "  (none)");
    } else {
        for pattern in similar_patterns {
            let _ = writeln!(
                out,
                "  pattern_ref={} vector_similarity={:.4} graph_match_score={:?}",
                pattern.pattern_ref, pattern.vector_similarity, pattern.graph_match_score
            );
        }
    }
    let _ = writeln!(
        out,
        "output_schema_spec: STRUCTURE <name> {{ PART <name> {{ role: <role> SEGMENT <name> JOINT <type> }} }}"
    );
    let _ = writeln!(out, "prompt_version: {PROMPT_VERSION}");
    out
}

/// 结构化证据摘要（**不含原始几何**）
///
/// 规格要求 LLM 的输入是"结构化证据摘要（非原始几何）"（CASE-061）。
/// 本实现只喂**特征名与标量**，不喂顶点 / 三角形。
pub fn build_evidence_summary(
    evidence: &GeometryEvidence,
    part_graph: &StructuralPartGraph,
) -> String {
    use std::fmt::Write as _;

    let mut out = String::new();
    let _ = writeln!(out, "STRUCTURAL EVIDENCE SUMMARY");
    for (key, value) in &evidence.features {
        let _ = writeln!(out, "- {key}: {value:.6}");
    }
    let _ = writeln!(out, "- region_count: {}", part_graph.regions.len());
    let _ = writeln!(out, "- schema_version: {}", evidence.schema_version);
    out
}

/// 规则驱动降级假设
///
/// # Errors
/// 分区图为空时返回 [`UaiError::JointInferenceFailed`]。
fn rule_driven_hypotheses(
    part_graph: &StructuralPartGraph,
    joint_candidates: &[JointHypothesis],
) -> Result<Vec<Hypothesis>> {
    use std::fmt::Write as _;

    if part_graph.regions.is_empty() {
        return Err(UaiError::JointInferenceFailed {
            reason: "rule fallback requires a non-empty structural part graph".into(),
        });
    }

    // 节点 → 所属区域
    let mut node_to_region: std::collections::BTreeMap<u32, u64> =
        std::collections::BTreeMap::new();
    for region in part_graph.regions.values() {
        for node in &region.node_ids {
            node_to_region.insert(*node, region.id);
        }
    }

    let mut dsl = String::from("STRUCTURE rule_fallback @rule-fallback {\n");
    let mut parts_emitted = 0usize;
    let mut rule_refs: Vec<String> = Vec::new();
    // 规则驱动假设的置信度 = **所引用关节候选的最大联合置信度**
    // （`UAI-FR-TOP-006`：瓶颈/规则证据必须与关节性证据联合判断；
    //   硬编码 0.5 会让「高瓶颈但非关节」与「真实关节」拿到同一个分数）
    let mut joint_confidence = 0.0f32;

    for region in part_graph.regions.values() {
        // 取该区域内曲率最高的关节候选节点
        let best = joint_candidates
            .iter()
            .filter(|j| {
                node_to_region.get(&u32::try_from(j.id).unwrap_or(u32::MAX)) == Some(&region.id)
            })
            .max_by(|a, b| {
                a.confidence
                    .partial_cmp(&b.confidence)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

        let Some(best) = best else {
            continue;
        };
        if best.confidence > joint_confidence {
            joint_confidence = best.confidence;
        }
        let node_id = best.id;
        let region_refs: Vec<String> = region
            .triggering_rules
            .iter()
            .map(|r| r.rule.id().to_string())
            .collect();
        for r in &region_refs {
            if !rule_refs.contains(r) {
                rule_refs.push(r.clone());
            }
        }

        let annotation = if region_refs.is_empty() {
            String::new()
        } else {
            format!(" @{}", region_refs.join(","))
        };
        let joint_type = if region.node_ids.len() >= 4 {
            JointType::Ball
        } else {
            JointType::Hinge
        };
        // `role` 是 PART 的**必填**属性（`UAI-BD-DSL-002` / CASE-055），
        // 缺了会被 DslValidator 判为语义错误 —— 降级路径必须产出**可编译**的 DSL。
        let role = region.role.unwrap_or(crate::rig_types::PartRole::Trunk);
        let region_id = region.id;

        let _ = writeln!(dsl, "  PART part_{region_id}{annotation} {{");
        let _ = writeln!(dsl, "    role: {}", role.as_str());
        let _ = writeln!(dsl, "    SEGMENT seg_{node_id}");
        let _ = writeln!(dsl, "    JOINT {}", joint_type.as_str());
        let _ = writeln!(dsl, "  }}");
        parts_emitted += 1;
    }

    if parts_emitted == 0 {
        // 没有关节候选：产出最小可解析结构（保证下游 DSL 编译不失败）
        dsl.push_str("  PART part_0 @rule-fallback {\n    role: trunk\n    SEGMENT seg_0\n  }\n");
    }
    dsl.push_str("}\n");

    Ok(vec![Hypothesis {
        id: "rule-fallback".to_string(),
        dsl,
        confidence: joint_confidence,
        is_primary: true,
        source_rule_refs: rule_refs,
        origin: HypothesisOrigin::RuleFallback,
        rank: None,
    }])
}

/// 模块实现状态标记
pub(crate) const MODULE_STATUS: &str =
    "implemented: LLM 结构假设生成与降级路径已实装 (FUNC-005 / MOD-007)";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::{DslCandidate, LlmError};
    use std::sync::Mutex;

    /// 记录调用次数与入参 Prompt 的假 LLM 端口
    struct RecordingLlm {
        result: std::result::Result<Vec<DslCandidate>, LlmError>,
        calls: Mutex<Vec<String>>,
    }

    impl LlmProvider for RecordingLlm {
        fn invoke(
            &self,
            evidence_summary: &str,
            _timeout_ms: u64,
        ) -> std::result::Result<Vec<DslCandidate>, LlmError> {
            self.calls
                .lock()
                .expect("lock")
                .push(evidence_summary.to_string());
            self.result.clone()
        }

        fn name(&self) -> &'static str {
            "RecordingLlm"
        }
    }

    // `role` 是 PART 的**必填**属性（`UAI-BD-DSL-002` / CASE-055）：
    // 缺 role 会被 `DslValidator` 判为语义错误（`MissingPartRole`），
    // 因此 LLM 侧的"好 DSL"夹具必须带 role，否则解析即失败。
    const GOOD_DSL: &str =
        "STRUCTURE s {\n  PART part_0 {\n    role: trunk\n    SEGMENT seg_0\n    JOINT hinge\n  }\n}\n";
    const GOOD_DSL_ALT: &str =
        "STRUCTURE s2 {\n  PART part_1 {\n    role: trunk\n    SEGMENT seg_1\n    JOINT ball\n  }\n}\n";

    fn sample_graph() -> (
        crate::mesh::Mesh,
        crate::topology::TopologyGraph,
        StructuralPartGraph,
    ) {
        use crate::mesh::{Mesh, Triangle, Vec3};
        let v = [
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
            .map(|(a, b, c)| Triangle::new(v[*a], v[*b], v[*c]))
            .collect();
        let mesh = Mesh::new(v.to_vec(), triangles).expect("cube mesh");
        let graph = crate::topology::build_topology_graph(&mesh, 1e-6).expect("graph");
        let parts = crate::partition::partition_graph(
            &graph,
            &crate::partition::PartitionConfig::default(),
        )
        .expect("parts");
        (mesh, graph, parts)
    }

    #[test]
    fn test_llm_path_is_used_when_dsl_parses() {
        let (mesh, graph, parts) = sample_graph();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let llm = RecordingLlm {
            result: Ok(vec![
                DslCandidate {
                    id: "h1".into(),
                    dsl: GOOD_DSL.to_string(),
                    self_confidence: 0.8,
                    is_primary: true,
                },
                DslCandidate {
                    id: "h2".into(),
                    dsl: GOOD_DSL_ALT.to_string(),
                    self_confidence: 0.4,
                    is_primary: false,
                },
            ]),
            calls: Mutex::new(Vec::new()),
        };
        let gen = HypothesisGenerator::new(Some(&llm), 10, 4);
        let out = gen.generate(&ev, &parts, &[], &[]).expect("generate");
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].origin, HypothesisOrigin::Llm);
        assert!(out[0].is_primary);
        assert!((out[0].confidence - 0.8).abs() < f32::EPSILON);
    }

    /// CASE-065: LLM 返回不可解析 DSL 时**必须降级**，且不得让整体失败。
    #[test]
    fn test_case_065_unparsable_dsl_degrades() {
        let (mesh, graph, parts) = sample_graph();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let llm = RecordingLlm {
            result: Ok(vec![DslCandidate {
                id: "bad".into(),
                dsl: "module unclosed { dsl = ".into(),
                self_confidence: 0.9,
                is_primary: true,
            }]),
            calls: Mutex::new(Vec::new()),
        };
        let gen = HypothesisGenerator::new(Some(&llm), 10, 4);
        let out = gen.generate(&ev, &parts, &[], &[]).expect("must not fail");
        assert!(out
            .iter()
            .any(|h| h.origin == HypothesisOrigin::RuleFallback));
        // 降级假设自身必须**可编译**（不只是"可解析"）：
        // 解析通过但语义非法（孤悬 JOINT / 重名 / 无 SEGMENT）的 DSL，
        // 到了流水线编译阶段一样会失败 ⇒ 必须在这里就被挡住。
        for h in &out {
            assert!(
                compile_dsl(&h.dsl).is_ok(),
                "fallback DSL must compile: {}",
                h.dsl
            );
        }
    }

    /// CASE-067: LLM 超时 → 降级，不失败。
    #[test]
    fn test_case_067_llm_timeout_degrades() {
        let (mesh, graph, parts) = sample_graph();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let llm = RecordingLlm {
            result: Err(LlmError::Timeout { ms: 5 }),
            calls: Mutex::new(Vec::new()),
        };
        let gen = HypothesisGenerator::new(Some(&llm), 10, 4);
        let out = gen.generate(&ev, &parts, &[], &[]).expect("must not fail");
        assert!(out
            .iter()
            .any(|h| h.origin == HypothesisOrigin::RuleFallback));
    }

    /// CASE-068: 主假设 + 备选假设 ≥ 2。
    #[test]
    fn test_case_068_primary_and_alternative_at_least_two() {
        let (mesh, graph, parts) = sample_graph();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let llm = RecordingLlm {
            result: Ok(vec![DslCandidate {
                id: "h1".into(),
                dsl: GOOD_DSL.to_string(),
                self_confidence: 0.9,
                is_primary: true,
            }]),
            calls: Mutex::new(Vec::new()),
        };
        let gen = HypothesisGenerator::new(Some(&llm), 10, 4);
        let out = gen.generate(&ev, &parts, &[], &[]).expect("generate");
        assert!(out.len() >= 2, "must have primary + alternative");
        assert_eq!(out.iter().filter(|h| h.is_primary).count(), 1);
    }

    /// CASE-062: Prompt 含固定 key。
    #[test]
    fn test_case_062_prompt_has_fixed_keys() {
        let (mesh, graph, parts) = sample_graph();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let prompt = compose_prompt(&ev, &parts, &[]);
        for key in [
            "system_role",
            "evidence_summary",
            "similar_patterns",
            "output_schema_spec",
        ] {
            assert!(prompt.contains(key), "prompt must contain {key}");
        }
        assert!(prompt.contains(PROMPT_VERSION));
    }

    /// CASE-070: Prompt 不得包含凭据。
    #[test]
    fn test_case_070_prompt_has_no_credentials() {
        let (mesh, graph, parts) = sample_graph();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let prompt = compose_prompt(&ev, &parts, &[]);
        let lowered = prompt.to_lowercase();
        for secret in ["api_key", "apikey", "token", "password", "secret"] {
            assert!(
                !lowered.contains(secret),
                "prompt must not contain {secret}"
            );
        }
    }

    /// CASE-061: 证据摘要不含原始几何。
    ///
    /// 规格原文（`docs/07-ut-test-design/10-test-cases-modules.md` CASE-061）：
    /// 「输出含统计摘要字符串, **不含 vertex/face 数组**; token 数 < N」。
    /// ⇒ 允许出现 `triangle_count` 这类**标量计数**，禁止的是顶点/面**数组**。
    /// 本测试按"每一行都必须是 `key: 标量` 记录、且不得含数组定界符"来判定。
    #[test]
    fn test_case_061_evidence_summary_has_no_raw_geometry() {
        let (mesh, graph, parts) = sample_graph();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let summary = build_evidence_summary(&ev, &parts);

        // (1) 统计摘要存在：具名特征逐项出现
        assert!(summary.contains("curvature_mean"));
        for key in ev.features.keys() {
            assert!(summary.contains(key), "summary must carry feature {key}");
        }

        // (2) 不含原始几何：逐行必须是 `key: 标量` 记录
        for raw_line in summary.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line == "STRUCTURAL EVIDENCE SUMMARY" {
                continue;
            }
            assert!(
                !line.contains(','),
                "summary must not dump arrays/tuples (comma found): {line}"
            );
            assert!(
                !line.contains('[') && !line.contains(']'),
                "summary must not contain array literals: {line}"
            );
            if line.starts_with("- schema_version:") {
                continue;
            }
            let (_key, value) = line
                .split_once(": ")
                .unwrap_or_else(|| panic!("summary line must be 'key: value', got: {line}"));
            assert!(
                value.trim().parse::<f32>().is_ok(),
                "summary value must be a scalar float, got: {value}"
            );
        }

        // (3) token 数 < 2000（规格建议值；以字符数作保守代理）
        assert!(summary.chars().count() < 2000, "summary too long");
    }

    /// 无 LLM 端口时直接走规则降级。
    #[test]
    fn test_no_llm_port_uses_rule_fallback() {
        let (mesh, graph, parts) = sample_graph();
        let mut agg = crate::evidence::GeometryEvidenceAggregator::new();
        let ev = agg.aggregate_overall(&mesh, &graph).expect("evidence");
        let gen = HypothesisGenerator::new(None, 10, 4);
        let out = gen.generate(&ev, &parts, &[], &[]).expect("generate");
        assert_eq!(out[0].origin, HypothesisOrigin::RuleFallback);
    }

    /// 守卫测试：本模块**已实装**
    #[test]
    fn test_module_hypothesis_status_marker() {
        assert!(
            crate::hypothesis::MODULE_STATUS.starts_with("implemented: "),
            "已实装功能的模块必须自称 implemented: got {:?}",
            crate::hypothesis::MODULE_STATUS
        );
    }
}
