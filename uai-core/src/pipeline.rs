//! # Pipeline 主流程（自动绑定流水线）
//!
//! 依 [`UAI-Logic-Design` §4.1-§4.3] 与基本设计书 `UAI-BD-FUNC-001~013` 串联：
//!
//! ```text
//! Ingestion(FUNC-013)
//!   → 拓扑图 + 几何/拓扑特征(FUNC-001/002)
//!   → 结构分区(FUNC-003)
//!   → 向量+图联合检索(FUNC-004)
//!   → LLM 结构假设 + 规则降级(FUNC-005)
//!   → DSL 编译(FUNC-006)
//!   → Rig 骨架导出(FUNC-011)
//!   → 物理验证(FUNC-007)
//!   → 置信度与解释(FUNC-008)
//! ```
//!
//! ## 降级口径（**不因单阶段失败而中断，但也不虚报**）
//!
//! | 阶段 | 失败 / 缺失时 | 降级标志 | 对置信度的处理 |
//! |---|---|---|---|
//! | LLM 推理（FUNC-005） | 回退到**规则驱动假设** | `LlmDegraded` | llm 分量**降权**（×0.5） |
//! | 物理验证（FUNC-007） | 该阶段**未参与** | `PhysicsSkipped` | physics 分量**降权**（×0.5） |
//! | 检索（FUNC-004） | 无 Provider → 无候选 | — | retrieval 分量为 0 |
//! | DSL 编译（FUNC-006） | 依次尝试候选；**全部失败则返回结构化错误** | — | 不得产出半成品 Rig |
//!
//! ## 确定性
//!
//! 相同输入 + 相同配置 + 相同 Provider 行为 → 相同输出。
//! 流水线内**不使用**时间、随机数或哈希迭代顺序（全部走 `BTreeMap` / `BTreeSet`）。
//!
//! [`UAI-Logic-Design` §4.1-§4.3]: ../../docs/03-detailed-design/UAI-Logic-Design.md

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

use crate::confidence::{
    compose_explanation, demote_vetoed_hypothesis, rank_hypotheses, ConfidenceInputs,
    ConfidenceWeights, Explanation,
};
use crate::dsl::{compile_dsl, CompiledRig};
use crate::error::{Result, UaiError};
use crate::evidence::{GeometryEvidence, GeometryEvidenceAggregator};
use crate::hypothesis::{Hypothesis, HypothesisGenerator, HypothesisOrigin};
use crate::mesh::{Mesh, MeshInput};
use crate::partition::{PartitionConfig, StructuralPartGraph};
use crate::providers::{
    GraphProvider, LlmProvider, PhysicsProvider, ProviderProfile, ProviderRegistry, VectorProvider,
};
use crate::retrieval::{PatternRetriever, SimilarPattern};
use crate::rig::{export_skeleton, Skeleton};
use crate::rig_types::DegradedMode;
use crate::skeleton::RigOutput;
use crate::topology::{self, TopologyGraph};
use crate::validation::{PhysicsValidator, ValidationReport};

/// 顶点合并容差（`UAI-Logic-Design` §4.3 `merge_eps`）
pub const MERGE_EPS: f32 = 1e-6;

/// 瓶颈候选的最小度数（`UAI-Logic-Design` §4.5 `min_degree`）
pub const BOTTLENECK_MIN_DEGREE: u32 = 4;

/// Pipeline 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    /// 随机种子（默认 `0xDEAD_BEEF`，见 D-26；当前阶段仅参与骨架 ID 计算）
    pub seed: u64,
    /// 顶点合并容差
    pub merge_eps: f32,
    /// 结构分区配置
    pub partition: PartitionConfig,
    /// LLM 调用超时（毫秒）
    pub llm_timeout_ms: u64,
    /// 物理验证超时（毫秒）
    pub physics_timeout_ms: u64,
    /// 检索候选数上限
    pub top_k: usize,
    /// 保留的假设数上限
    pub max_hypotheses: usize,
    /// 置信度权重
    pub confidence_weights: ConfidenceWeights,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            seed: 0xDEAD_BEEF,
            merge_eps: MERGE_EPS,
            partition: PartitionConfig::default(),
            llm_timeout_ms: 1_000,
            physics_timeout_ms: 1_000,
            top_k: 5,
            max_hypotheses: 4,
            confidence_weights: ConfidenceWeights::default(),
        }
    }
}

/// 流水线可用的 Provider 端口
///
/// 依赖倒置：`uai-core`（域层）只依赖 **trait**，
/// 具体实现由基础设施层（`uai-mock-providers`）注入。
/// 全部为 `None` 时，流水线仍能跑完（走降级路径）。
#[derive(Default)]
pub struct PipelineProviders<'a> {
    /// LLM 推理端口
    pub llm: Option<&'a dyn LlmProvider>,
    /// 物理验证端口
    pub physics: Option<&'a dyn PhysicsProvider>,
    /// 向量检索端口
    pub vector: Option<&'a dyn VectorProvider>,
    /// 图匹配端口
    pub graph: Option<&'a dyn GraphProvider>,
}

impl PipelineProviders<'_> {
    /// 全部端口均未配置
    pub fn empty() -> Self {
        Self::default()
    }
}

impl std::fmt::Debug for PipelineProviders<'_> {
    /// 只打印**各端口是否已绑定**，不打印实现内部状态
    ///
    /// 端口是 trait object（无 `Debug`），故不能 `#[derive]`；
    /// 而"哪个端口没装"正是降级排障时唯一有用的信息。
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PipelineProviders")
            .field("llm", &self.llm.map(LlmProvider::name))
            .field("physics", &self.physics.map(PhysicsProvider::name))
            .field("vector", &self.vector.map(VectorProvider::name))
            .field("graph", &self.graph.map(GraphProvider::name))
            .finish()
    }
}

impl<'a> PipelineProviders<'a> {
    /// **按配置档装配端口**（`UAI-POC-EXIT-008`「仅配置切换」的唯一装配入口）
    ///
    /// 调用方给出**配置**（[`ProviderProfile`]），本方法把它解析成端口实现；
    /// 调用方**不接触任何具体 Provider 类型**，核心模块代码因此在
    /// "换 mock / 换真实实现"之间**完全不变**。
    ///
    /// 配置档中某端口为 `None` ⇒ 该端口**不装配**（调用方须处理端口缺失的降级分支）；
    /// 为 `Some(id)` 而注册表里查不到 ⇒ [`UaiError::ProviderNotFound`]（`UAI-E-3001`），
    /// **不**静默回退成"端口未配置" —— 后者有降级标记，前者没有，混同会掩盖配置错误。
    ///
    /// # Errors
    /// 配置档引用的后端标识未注册时返回 [`UaiError::ProviderNotFound`]。
    pub fn from_profile(
        profile: &ProviderProfile,
        registry: &'a dyn ProviderRegistry,
    ) -> Result<Self> {
        Ok(Self {
            llm: profile
                .llm
                .as_deref()
                .map(|backend| registry.llm(backend))
                .transpose()?,
            physics: profile
                .physics
                .as_deref()
                .map(|backend| registry.physics(backend))
                .transpose()?,
            vector: profile
                .vector
                .as_deref()
                .map(|backend| registry.vector(backend))
                .transpose()?,
            graph: profile
                .graph
                .as_deref()
                .map(|backend| registry.graph(backend))
                .transpose()?,
        })
    }
}

/// 阶段执行状态（`UAI-DD-DATA §3.7` `stage_timeline[].status`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageStatus {
    /// 阶段正常完成
    Success,
    /// 阶段完成但带告警（部分降级）
    Degraded,
    /// 阶段失败
    Failed,
    /// 阶段未参与（如未配置 Provider）
    Skipped,
}

/// 单个阶段的执行轨迹记录（`UAI-DD-DATA §3.7`）
///
/// `start_at` / `end_at` 为**确定性刻度**（阶段序号与其后继刻度），
/// 不是墙钟时间 —— 核心逻辑禁时间源（`UAI-BD-NFR-009` 的可追溯性
/// 通过模块级阶段记录与告警落地，见 `UAI-DD-NFR-003`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageRecord {
    /// 阶段编号（1-10，与模块 MOD-001~MOD-010 一一对应）
    pub stage_id: u32,
    /// 阶段开始刻度
    pub start_at: u64,
    /// 阶段结束刻度
    pub end_at: u64,
    /// 阶段状态
    pub status: StageStatus,
    /// 该阶段的告警（降级原因等）
    pub warnings: Vec<String>,
}

impl StageRecord {
    /// 构造一条阶段记录；时间刻度由 `stage_id` 确定性派生
    fn new(stage_id: u32, status: StageStatus, warnings: Vec<String>) -> Self {
        let at = u64::from(stage_id);
        Self {
            stage_id,
            start_at: at,
            end_at: at + 1,
            status,
            warnings,
        }
    }
}

/// 依据告警与跳过标记推导阶段状态
fn stage_status(skipped: bool, warnings: &[String]) -> StageStatus {
    if skipped {
        StageStatus::Skipped
    } else if warnings.is_empty() {
        StageStatus::Success
    } else {
        StageStatus::Degraded
    }
}

/// 流水线完整产物
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PipelineOutput {
    /// 导出的骨架（FUNC-011）
    pub skeleton: Skeleton,
    /// 结构分区图（FUNC-003）
    pub part_graph: StructuralPartGraph,
    /// 结构证据（FUNC-001/002）
    pub evidence: GeometryEvidence,
    /// 结构假设（FUNC-005）
    pub hypotheses: Vec<Hypothesis>,
    /// DSL 编译产物（FUNC-006）；编译失败时为 `None`
    pub compiled: Option<CompiledRig>,
    /// 物理验证报告（FUNC-007）
    pub validations: Vec<ValidationReport>,
    /// 置信度与解释（FUNC-008）
    pub confidence: Explanation,
    /// 相似模式候选（FUNC-004）
    pub similar_patterns: Vec<SimilarPattern>,
    /// 降级模式标志
    pub degraded_modes: Vec<DegradedMode>,
    /// 非致命告警（mesh 校验告警等）
    pub warnings: Vec<String>,
    /// 阶段执行轨迹：模块 1-10 各一条（`UAI-POC-EXIT-006` / `UAI-DD-NFR-003`）
    pub stage_timeline: Vec<StageRecord>,
    /// 关节候选（含**联合置信度**与**联合证据**，`UAI-FR-TOP-006`）
    ///
    /// 2026-12-23 第 28 轮新增：`AC-03` 要求「每个 Joint Candidate 携带
    /// confidence / evidence / alternative」，而在此之前 `joint_candidates`
    /// **只是管线内的局部变量**（只喂给 `HypothesisGenerator::generate`）
    /// ⇒ 关节候选的置信度与证据在**任何输出面**都不可见
    /// （`submit` / `status` / `result` / `rig --json` 全部看不到）。
    ///
    /// 本字段把关节候选提升为**一等输出**：消费方可据此核对
    /// 「瓶颈证据 × 关节性证据」的联合判定，并按候选粒度审计
    /// `UAI-FR-TOP-006`（禁止把 Bottleneck 直接判定为 Joint）。
    pub joint_candidates: Vec<crate::joint::JointHypothesis>,
}

impl PipelineOutput {
    /// 摘要 DTO（供兼容入口使用）
    pub fn summary(&self) -> RigOutput {
        RigOutput {
            skeleton_id: self.skeleton.id,
            joint_count: u32::try_from(self.skeleton.joint_count()).unwrap_or(u32::MAX),
            confidence: self.confidence.confidence,
        }
    }
}

/// 运行主流程（带 Provider）
///
/// # Errors
/// - 输入解析失败（`UAI-E-1001/1002/4001/4003`）
/// - 拓扑图构建失败
/// - **全部**候选假设都无法编译（`UAI-E-6001/6002`）——此时**不会**产出半成品 Rig
///
/// **确定性**：相同输入 → 相同输出（`UAI-UT-CASE-018`）。
pub fn run_pipeline_with(
    input: &MeshInput,
    config: &PipelineConfig,
    providers: &PipelineProviders<'_>,
) -> Result<PipelineOutput> {
    // 阶段 1: Ingestion (UAI-BD-FUNC-013) + 校验（MOD-001）
    let (mesh, mut warnings) = ingest(input)?;
    let mut stage_timeline: Vec<StageRecord> = Vec::with_capacity(10);
    stage_timeline.push(StageRecord::new(
        1,
        stage_status(false, &warnings),
        warnings.clone(),
    ));

    // 阶段 2-4: 几何特征 / 拓扑图 / 结构分区（MOD-002/003/004）
    let mut aggregator = GeometryEvidenceAggregator::new();
    // 先构图（阶段 3 的真实动作），几何聚合需要拓扑图 —— 记录顺序仍按阶段编号排列
    let graph = topology::build_topology_graph(&mesh, config.merge_eps)?;
    let evidence = aggregator.aggregate_overall(&mesh, &graph)?;
    let part_graph = crate::partition::partition_graph(&graph, &config.partition)?;
    let geometry_warnings: Vec<String> = Vec::new();
    stage_timeline.push(StageRecord::new(
        2,
        stage_status(false, &geometry_warnings),
        geometry_warnings,
    ));
    let topology_warnings: Vec<String> = Vec::new();
    stage_timeline.push(StageRecord::new(
        3,
        stage_status(false, &topology_warnings),
        topology_warnings,
    ));
    let partition_warnings: Vec<String> = Vec::new();
    stage_timeline.push(StageRecord::new(
        4,
        stage_status(false, &partition_warnings),
        partition_warnings,
    ));

    // 阶段 5: 联合检索 (FUNC-004)（MOD-005）
    let retriever = PatternRetriever::new(providers.vector, providers.graph, config.top_k);
    let similar_patterns = retriever.retrieve(&evidence, &part_graph);
    let retrieval_warnings: Vec<String> = Vec::new();
    // 无向量端口 ⇒ 检索**根本没有执行**（`PatternRetriever::retrieve` 直接返回空）。
    // 此时必须如实标 `Skipped` —— 否则 `stage_timeline` 会把「没跑」读成「跑了且成功」，
    // 事后追溯失真（EXIT-006 要求阶段轨迹可用于追溯）。
    let retrieval_skipped = providers.vector.is_none();
    stage_timeline.push(StageRecord::new(
        5,
        stage_status(retrieval_skipped, &retrieval_warnings),
        retrieval_warnings,
    ));

    // 阶段 7: 结构假设 (FUNC-005 / MOD-007) —— 失败自动降级
    //
    // 关节候选的阈值取 `UAI-Logic-Design` §4.5 的**固定值**
    // （`min_degree = 4` ＋ `curvature_threshold = 0.5`），**不是**曲率均值：
    // 开放网格的边界边二面角接近 π，会把均值拉高到排除全部真实候选。
    let joint_candidates =
        crate::joint::infer_joint_candidates(&graph, crate::joint::MIN_JOINT_CURVATURE);
    let generator =
        HypothesisGenerator::new(providers.llm, config.llm_timeout_ms, config.max_hypotheses);
    let mut hypotheses =
        generator.generate(&evidence, &part_graph, &joint_candidates, &similar_patterns)?;
    rank_hypotheses(&mut hypotheses);

    // 阶段 6: Structural DSL 结构与校验（MOD-006）—— 逐条记录假设 DSL 的语法检查结果
    let mut dsl_check_warnings: Vec<String> = Vec::new();
    for h in &hypotheses {
        if let Err(err) = crate::dsl::parse_dsl(&h.dsl) {
            dsl_check_warnings.push(format!("hypothesis '{}' syntax rejected: {err}", h.id));
        }
    }
    stage_timeline.push(StageRecord::new(
        6,
        stage_status(false, &dsl_check_warnings),
        dsl_check_warnings,
    ));

    // 降级模式标志（阶段 8+9 的候选循环会写入 `PhysicsSkipped`）
    let mut degraded_modes: Vec<DegradedMode> = Vec::new();

    // 阶段 8 + 9: 候选循环（DSL 编译 → Rig 骨架导出 → 物理验证 → 采用 / 否决）
    //
    // 「Mock Physics 返回验证失败时，能观察到假设置信度相应降低（排序变化）」
    // （`UAI-POC-EXIT-004`）在旧架构下**结构上不可能**：排序在阶段 7 一次性完成，
    // 阶段 9 只验 `is_primary` 一条 ⇒ 被物理否决的候选**永远**是主假设，
    // 排序与置信度都不可能变化。
    //
    // 本循环的口径（与 `UAI-E-3020`「跳过物理验证, 仅输出骨架」并存）：
    // - 物理**通过**或**未参与**（跳过）⇒ 立即采用该候选；
    // - 物理**否决**（`overall_pass == Some(false)`）⇒ 该候选的置信度按物理得分折扣、
    //   重新排名，**不被采用**，继续尝试下一条候选；
    // - **全部**候选都被否决 ⇒ **仍然产出 rig**（取「最不坏」的一条），
    //   但其置信度已被折扣，且否决事实全程留痕（验证报告 ＋ 阶段 9 告警 ＋ 顶层告警）。
    let validator = PhysicsValidator::new(providers.physics, config.physics_timeout_ms);
    let selection = run_candidate_loop(
        &mut hypotheses,
        &graph,
        &part_graph,
        &validator,
        config.seed,
        &mut degraded_modes,
    )?;
    let CandidateSelection {
        adopted,
        compiled,
        skeleton,
        validations,
        compile_warnings,
        physics_warnings,
        all_vetoed,
    } = selection;

    // **主假设 = 实际产出 rig 的那条假设**。
    //
    // 置信度与解释必须归因于它 —— 否则会把分数算在一个**编译失败**的假设上：
    // 那条假设的自报置信度会进入最终分，而它根本没能产出 rig（**虚报**）。
    for h in &mut hypotheses {
        h.is_primary = false;
    }
    if let Some(idx) = hypotheses.iter().position(|h| h.id == adopted.id) {
        hypotheses[idx].is_primary = true;
    }
    // 物理验证后的**最终排名**：被否决的候选已折扣 ⇒ 它的 `rank` 必须靠后
    // （`UAI-POC-EXIT-004`「对应假设 rank 靠后」）。
    rank_hypotheses(&mut hypotheses);
    // 取**最终列表**里的那一条：折扣后的置信度才是真实值。
    // （若沿用否决前的克隆，就会带着**已被折扣掉的**旧分进最终分 —— 虚报。）
    let used = hypotheses
        .iter()
        .find(|h| h.id == adopted.id)
        .cloned()
        .unwrap_or(adopted);

    // 降级标志：依据**实际被编译采用的**假设的来源，
    // 而不是「列表里有没有 LLM 来源」 —— 混合列表（LLM + 规则兜底）会让真实降级**漏标**。
    if used.origin != HypothesisOrigin::Llm {
        degraded_modes.push(DegradedMode::LlmDegraded);
    }
    let hypothesis_warnings: Vec<String> = degraded_modes
        .iter()
        .filter(|m| **m == DegradedMode::LlmDegraded)
        .map(|m| {
            format!(
                "llm unavailable, fell back to rule-driven hypothesis: {}",
                m.as_str()
            )
        })
        .collect();
    stage_timeline.push(StageRecord::new(
        7,
        stage_status(false, &hypothesis_warnings),
        hypothesis_warnings,
    ));

    // 阶段 8: DSL 编译 (FUNC-006 / MOD-008) ＋ Rig 骨架导出 (FUNC-011，同属 MOD-008)
    stage_timeline.push(StageRecord::new(
        8,
        stage_status(false, &compile_warnings),
        compile_warnings,
    ));

    // 阶段 9: 物理验证 (FUNC-007 / MOD-009) —— 未参与时标 PhysicsSkipped
    let physics_skipped =
        providers.physics.is_none() || validations.iter().all(|r| r.validation_skipped);
    stage_timeline.push(StageRecord::new(
        9,
        stage_status(physics_skipped, &physics_warnings),
        physics_warnings,
    ));

    // 阶段 10: 置信度与解释 (FUNC-008 / MOD-010)
    // llm 分量取**实际被编译采用的**假设 —— 不是 `is_primary` 标志指向的那条。
    let llm_confidence = match used.origin {
        HypothesisOrigin::Llm => Some(used.confidence),
        HypothesisOrigin::RuleFallback => None,
    };
    let retrieval_similarity = similar_patterns
        .iter()
        .map(|p| p.vector_similarity)
        .fold(0.0f32, f32::max);
    let physics_score = validations
        .iter()
        .find(|r| Some(r.hypothesis_id.as_str()) == Some(used.id.as_str()))
        .and_then(ValidationReport::physics_score);

    let inputs = ConfidenceInputs {
        rule_evidence: rule_evidence(&part_graph, &used),
        retrieval_similarity,
        llm_self_confidence: llm_confidence,
        physics_score,
        degraded: degraded_modes.clone(),
    };
    let confidence = compose_explanation(
        &inputs,
        &config.confidence_weights,
        &hypotheses,
        &validations,
        &similar_patterns,
    );
    let confidence_warnings: Vec<String> = degraded_modes
        .iter()
        .map(|m| format!("degraded component: {}", m.as_str()))
        .collect();
    stage_timeline.push(StageRecord::new(
        10,
        stage_status(false, &confidence_warnings),
        confidence_warnings,
    ));

    if !skeleton.unresolved_names.is_empty() {
        let text = format!(
            "{} DSL identifier(s) could not be resolved to topology nodes",
            skeleton.unresolved_names.len()
        );
        warnings.push(text);
    }

    if all_vetoed {
        // 全部候选都被物理否决：rig **仍然产出**（`UAI-E-3020` 口径），
        // 但必须明确告知消费方「这个 rig 没有通过物理验证」——
        // 否则下游会把「产出了 rig」读成「rig 是好的」。
        warnings.push(
            "all candidate hypotheses were rejected by physics validation; \
             the produced rig has not passed physical validation"
                .to_string(),
        );
    }

    // 记录顺序规范化为阶段 1→10 升序（保证确定性消费方不必排序）
    stage_timeline.sort_by_key(|s| s.stage_id);

    Ok(PipelineOutput {
        skeleton,
        part_graph,
        evidence,
        hypotheses,
        compiled: Some(compiled),
        validations,
        confidence,
        similar_patterns,
        degraded_modes,
        warnings,
        stage_timeline,
        joint_candidates,
    })
}

/// 运行主流程（无 Provider；仅走降级路径）
///
/// # Errors
/// 见 [`run_pipeline_with`]。
pub fn run_pipeline(input: &MeshInput, config: &PipelineConfig) -> Result<RigOutput> {
    let out = run_pipeline_with(input, config, &PipelineProviders::default())?;
    Ok(out.summary())
}

/// 阶段 1-2: Ingestion + 校验
///
/// 退化面 / 重复顶点等只告警不终止（`UAI-BD-FUNC-013`）。
fn ingest(input: &MeshInput) -> Result<(Mesh, Vec<String>)> {
    let mesh = Mesh::parse(input)?;
    let mut warnings: Vec<String> = Vec::new();
    for w in mesh.validate() {
        let text = format!("{w:?}");
        tracing::warn!(warning = %text, "mesh validation warning");
        warnings.push(text);
    }
    Ok((mesh, warnings))
}

/// 候选循环的产物（阶段 8+9）
///
/// `validations` 是**逐候选**的验证报告（不是只有主假设那一条）——
/// 这是「物理否决 ⇒ 该候选 rank 靠后」得以成立的**必要条件**：
/// 只有把候选逐条送进物理验证，才知道哪一条被否决。
struct CandidateSelection {
    /// 被采用的假设（产出 rig 的那条）
    adopted: Hypothesis,
    /// 被采用假设的编译产物
    compiled: CompiledRig,
    /// 被采用假设导出的骨架
    skeleton: Skeleton,
    /// 逐候选的物理验证报告（按尝试顺序）
    validations: Vec<ValidationReport>,
    /// 阶段 8 告警（编译被拒 / 标识符未解析）
    compile_warnings: Vec<String>,
    /// 阶段 9 告警（跳过 / 否决）
    physics_warnings: Vec<String>,
    /// 是否「全部候选都被物理否决」
    all_vetoed: bool,
}

/// 阶段 8+9：候选循环（DSL 编译 → Rig 骨架导出 → 物理验证 → 采用 / 否决）
///
/// 口径（`UAI-POC-EXIT-004`「Mock Physics 返回验证失败时，能观察到假设置信度
/// 相应降低（排序变化）」）：
///
/// | 物理结果 | 处置 |
/// |---|---|
/// | 通过（`overall_pass == Some(true)`） | **采用**该候选，循环结束 |
/// | 未参与（`validation_skipped`） | **采用**该候选（「没做」≠「做失败」），打 `PhysicsSkipped` |
/// | 否决（`overall_pass == Some(false)`） | 该候选置信度按物理得分**折扣** ＋ **重排**，**不采用**；继续尝试下一条 |
///
/// 全部候选都被否决时：**仍然产出 rig**（取「最不坏」的一条），
/// 但否决事实必须留痕（验证报告 ＋ 阶段 9 告警 ＋ 顶层告警）。
///
/// 全部候选都**编译失败**时：返回结构化错误（`UAI-E-6001/6002`），
/// 不产出半成品 Rig。
fn run_candidate_loop(
    hypotheses: &mut [Hypothesis],
    graph: &TopologyGraph,
    part_graph: &StructuralPartGraph,
    validator: &PhysicsValidator<'_>,
    seed: u64,
    degraded_modes: &mut Vec<DegradedMode>,
) -> Result<CandidateSelection> {
    let mut attempted: Vec<String> = Vec::new();
    let mut validations: Vec<ValidationReport> = Vec::new();
    let mut compile_warnings: Vec<String> = Vec::new();
    let mut physics_warnings: Vec<String> = Vec::new();
    let mut compiled_candidates: Vec<(Hypothesis, CompiledRig, Skeleton)> = Vec::new();
    let mut first_error: Option<UaiError> = None;

    loop {
        // 尚未尝试过的候选（保持当前排名顺序）
        let remaining: Vec<Hypothesis> = hypotheses
            .iter()
            .filter(|h| !attempted.contains(&h.id))
            .cloned()
            .collect();
        if remaining.is_empty() {
            break;
        }

        // 阶段 8: 编译（主假设优先，其余按排名）
        let (used, compiled, err, rejected) = compile_first(&remaining);
        compile_warnings.extend(rejected);
        let Some(compiled) = compiled else {
            // 剩余候选**全部**编译失败 ⇒ 没有 rig 可产出 ⇒ 返回**结构化错误**
            // （`UAI-E-6001/6002`）：不得产出「空骨架 + 一条 warning」的半成品 ——
            // 那会把「没做出来」读成「做出来了」。
            first_error = err;
            break;
        };
        let used = used.expect("a compiled rig always comes from a hypothesis");
        // 本轮已尝试的候选（编译失败者 ＋ 本次采用者）不再重复尝试
        if let Some(pos) = remaining.iter().position(|h| h.id == used.id) {
            attempted.extend(remaining.iter().take(pos + 1).map(|h| h.id.clone()));
        }

        // 阶段 8 续: Rig 骨架导出 (FUNC-011，同属 MOD-008)
        let mut skeleton = export_skeleton(&compiled, graph, part_graph)?;
        skeleton.id = skeleton_content_hash(&skeleton, seed);
        if !skeleton.unresolved_names.is_empty() {
            compile_warnings.push(format!(
                "hypothesis '{}': {} DSL identifier(s) could not be resolved to topology nodes",
                used.id,
                skeleton.unresolved_names.len()
            ));
        }

        // 阶段 9: 物理验证
        let report = match validator.validate(&used, &skeleton.joints) {
            Some(report) => report,
            None => {
                // 没有物理 Provider → 该阶段**未参与**（`overall_pass = None` + `PhysicsSkipped`），
                // **不是**「做失败」（`UAI-DD-SEQ §5.2`）。
                ValidationReport {
                    hypothesis_id: used.id.clone(),
                    overall_pass: None,
                    validation_skipped: true,
                    metrics: crate::providers::ValidationMetrics {
                        penetration: false,
                        stretching_score: 0.0,
                        joint_instability_score: 0.0,
                        overall_pass: false,
                    },
                    failure_reasons: vec!["physics provider not configured".to_string()],
                    degraded_mode_flags: vec![DegradedMode::PhysicsSkipped],
                    provider: "none".to_string(),
                }
            }
        };
        if report.validation_skipped {
            degraded_modes.push(DegradedMode::PhysicsSkipped);
            physics_warnings.push(format!(
                "physics validation skipped for hypothesis '{}'",
                used.id
            ));
        }

        let vetoed = report.overall_pass == Some(false);
        let score = report.physics_score();
        validations.push(report);
        if vetoed {
            // 否决 ⇒ 置信度按物理得分折扣 ＋ 重排（`UAI-POC-EXIT-004`）
            demote_vetoed_hypothesis(hypotheses, &used.id, score);
            physics_warnings.push(format!(
                "hypothesis '{}' rejected by physics validation; demoted and not adopted",
                used.id
            ));
            compiled_candidates.push((used, compiled, skeleton));
            continue;
        }

        // 采用：物理通过，或物理未参与（「没做」≠「做失败」）
        return Ok(CandidateSelection {
            adopted: used,
            compiled,
            skeleton,
            validations,
            compile_warnings,
            physics_warnings,
            all_vetoed: false,
        });
    }

    // 没有候选被采用
    if compiled_candidates.is_empty() {
        // 一条候选都没编译成功 ⇒ 结构化错误（`UAI-E-6001/6002`）：不产出半成品 Rig
        return Err(first_error.unwrap_or(UaiError::DslSyntaxError {
            reason: "no hypothesis candidate could be compiled".into(),
        }));
    }

    // 全部候选都被物理否决 ⇒ **仍然产出 rig**（`UAI-E-3020` 口径：跳过物理验证, 仅输出骨架），
    // 取「最不坏」的一条（折扣后置信度最高者；并列取最先编译的）。
    let (adopted, compiled, skeleton) = pick_least_bad(&compiled_candidates, hypotheses);
    physics_warnings.push(format!(
        "all {} candidate(s) were rejected by physics validation; rig produced from the least-bad candidate '{}'",
        compiled_candidates.len(),
        adopted.id
    ));
    Ok(CandidateSelection {
        adopted,
        compiled,
        skeleton,
        validations,
        compile_warnings,
        physics_warnings,
        all_vetoed: true,
    })
}

/// 全部候选都被物理否决时，取「最不坏」的一条
///
/// 判据：**折扣后**的置信度最高者；并列时取**最先编译**的那条
/// （保持确定性，并与「优先采用高置信候选」的主线一致）。
fn pick_least_bad(
    candidates: &[(Hypothesis, CompiledRig, Skeleton)],
    hypotheses: &[Hypothesis],
) -> (Hypothesis, CompiledRig, Skeleton) {
    let confidence_of = |id: &str| {
        hypotheses
            .iter()
            .find(|h| h.id == id)
            .map_or(0.0, |h| h.confidence)
    };
    let mut best = &candidates[0];
    let mut best_confidence = confidence_of(&best.0.id);
    for candidate in candidates.iter().skip(1) {
        let confidence = confidence_of(&candidate.0.id);
        if confidence > best_confidence {
            best = candidate;
            best_confidence = confidence;
        }
    }
    best.clone()
}

/// 规则证据强度（`[0, 1]`）
///
/// 口径：**有触发规则的区域占比**（衡量"结构被规则解释了多少"）×
/// **规则侧支撑强度**（该假设的规则证据能站住多少）。
/// 全部区域都有规则 → 覆盖率 1.0；都没有 → 0.0。
///
/// **规则侧支撑强度**按假设来源区分：
/// - **规则驱动**（`RuleFallback`）：其规则证据**就是**关节性证据
///   （规则指向的关节候选的联合置信度）⇒ 乘以该值。
///   这是 `UAI-FR-TOP-006` 的落地：结构被规则解释得再充分，若规则所指向的
///   节点站不住（高瓶颈但非关节），规则证据强度也**必须**低。
/// - **LLM 假设**：LLM 自报置信度已在 `llm_self_confidence` 分量计入，
///   此处**不重复计**（同一证据计两次会虚报置信度）。
fn rule_evidence(part_graph: &StructuralPartGraph, adopted: &Hypothesis) -> f32 {
    if part_graph.regions.is_empty() {
        return 0.0;
    }
    // 只有**真正命中**的规则才算解释：`rule_references` 保证数组非空
    // （无命中时兜底保留一条 `trigger=false`），因此不能只判 `is_empty()` ——
    // 那会让覆盖率恒等于 1.0（EXIT-002 根因：反例与真关节的置信度分不开）。
    let explained = part_graph
        .regions
        .values()
        .filter(|r| r.triggering_rules.iter().any(|t| t.confidence > 0.0))
        .count();
    let coverage = crate::numeric::count_to_f32(explained)
        / crate::numeric::count_to_f32(part_graph.regions.len());
    coverage * rule_backed_strength(adopted)
}

/// 假设的**规则侧支撑强度**（`[0, 1]`）
fn rule_backed_strength(adopted: &Hypothesis) -> f32 {
    match adopted.origin {
        // 规则驱动假设：置信度即关节性联合置信度（`UAI-FR-TOP-006`）
        HypothesisOrigin::RuleFallback => adopted.confidence.clamp(0.0, 1.0),
        // LLM 假设：自报置信度另计于 `llm_self_confidence` 分量，此处不重复计
        HypothesisOrigin::Llm => 1.0,
    }
}

/// 依次尝试候选假设，返回**被采用者**、编译结果、首个错误与被拒告警
///
/// 返回 `(被采用的假设, 编译结果, 首个编译错误, 被拒候选告警列表)`。
///
/// **被采用的假设**是降级标志与置信度归因的**唯一依据** ——
/// 不能用 `is_primary` 标志猜，也不能用"列表里有没有 LLM 来源"猜。
///
/// 尝试顺序：**先试主假设**，再按其余候选的顺序（排名后 = 置信度降序）试。
fn compile_first(
    hypotheses: &[Hypothesis],
) -> (
    Option<Hypothesis>,
    Option<CompiledRig>,
    Option<UaiError>,
    Vec<String>,
) {
    let mut order: Vec<&Hypothesis> = hypotheses.iter().filter(|h| h.is_primary).collect();
    order.extend(hypotheses.iter().filter(|h| !h.is_primary));

    let mut first_error: Option<UaiError> = None;
    let mut rejected: Vec<String> = Vec::new();
    for h in order {
        match compile_dsl(&h.dsl) {
            Ok(rig) => return (Some(h.clone()), Some(rig), None, rejected),
            Err(e) => {
                let mapped = if e.is_semantic() {
                    UaiError::DslSemanticError {
                        reason: e.to_string(),
                    }
                } else {
                    UaiError::DslSyntaxError {
                        reason: e.to_string(),
                    }
                };
                // 被拒候选留痕（`UAI-DD-SEQ §5.2`：DSL 编译失败记入 stage 8 告警）
                rejected.push(format!("hypothesis '{}' rejected: {e}", h.id));
                if first_error.is_none() {
                    first_error = Some(mapped);
                }
            }
        }
    }
    (None, None, first_error, rejected)
}

/// 骨架内容哈希（FNV-1a）
///
/// **内容寻址**：ID 由骨架**实际内容**（关节位置、轴、DOF、名称）派生，
/// 而不是由输入文件名或规模派生 —— 两个同名同规模但几何不同的 mesh
/// 必须得到不同的骨架 ID。
fn skeleton_content_hash(skeleton: &Skeleton, seed: u64) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            hash ^= u64::from(*b);
            hash = hash.wrapping_mul(0x1000_0000_01b3);
        }
    };
    feed(&seed.to_le_bytes());
    feed(skeleton.name.as_bytes());
    feed(&(skeleton.joints.len() as u64).to_le_bytes());
    for joint in &skeleton.joints {
        feed(joint.name.as_bytes());
        feed(&joint.position.x.to_le_bytes());
        feed(&joint.position.y.to_le_bytes());
        feed(&joint.position.z.to_le_bytes());
        feed(&joint.axis.x.to_le_bytes());
        feed(&joint.axis.y.to_le_bytes());
        feed(&joint.axis.z.to_le_bytes());
        feed(&joint.dof.total().to_le_bytes());
        // **层级必须进哈希**：只喂位置/轴/DOF 时，
        // "扁平" 与 "嵌套" 两种层级会得到**同一个** ID ——
        // 而层级是骨架内容的一部分（`Joint.parent` 存在于 `rig.rs`）。
        feed(&joint.parent.unwrap_or(u64::MAX).to_le_bytes());
        feed(&joint.region_id.unwrap_or(u64::MAX).to_le_bytes());
    }
    feed(&(skeleton.bones.len() as u64).to_le_bytes());
    hash
}

/// 模块实现状态标记
pub(crate) const MODULE_STATUS: &str = "implemented: 自动绑定主流程已实装 (FUNC-001~013)";

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    /// 单关节骨架（测试辅助）：除 `x` 外其余内容完全一致
    fn skeleton_with_single_joint(x: f32) -> Skeleton {
        Skeleton {
            id: 0,
            name: "same_name".to_string(),
            joints: vec![crate::rig::Joint {
                id: 0,
                name: "joint_0".to_string(),
                position: crate::mesh::Vec3::new(x, 0.0, 0.0),
                axis: crate::mesh::Vec3::new(0.0, 1.0, 0.0),
                dof: crate::rig_types::Dof::from_joint_type(crate::rig_types::JointType::Hinge),
                range_of_motion: crate::rig::RangeOfMotion::default_for(
                    crate::rig_types::JointType::Hinge,
                ),
                parent: None,
                region_id: None,
                source_rule_refs: Vec::new(),
            }],
            bones: Vec::new(),
            unresolved_names: Vec::new(),
            source_rule_refs: Vec::new(),
        }
    }

    /// 两个关节的骨架（测试辅助）：关节 1 的父关节由 `second_parent` 决定
    fn skeleton_with_two_joints(second_parent: Option<u64>) -> Skeleton {
        let joint = |id: u64, name: &str, x: f32, parent: Option<u64>| crate::rig::Joint {
            id,
            name: name.to_string(),
            position: crate::mesh::Vec3::new(x, 0.0, 0.0),
            axis: crate::mesh::Vec3::new(0.0, 1.0, 0.0),
            dof: crate::rig_types::Dof::from_joint_type(crate::rig_types::JointType::Hinge),
            range_of_motion: crate::rig::RangeOfMotion::default_for(
                crate::rig_types::JointType::Hinge,
            ),
            parent,
            region_id: None,
            source_rule_refs: Vec::new(),
        };
        Skeleton {
            id: 0,
            name: "same_name".to_string(),
            joints: vec![
                joint(0, "joint_0", 0.0, None),
                joint(1, "joint_1", 1.0, second_parent),
            ],
            bones: Vec::new(),
            unresolved_names: Vec::new(),
            source_rule_refs: Vec::new(),
        }
    }

    /// 返回固定候选的假 LLM 端口（测试辅助）
    struct StubLlm {
        candidates: Vec<crate::providers::DslCandidate>,
    }

    impl crate::providers::LlmProvider for StubLlm {
        fn invoke(
            &self,
            _evidence_summary: &str,
            _timeout_ms: u64,
        ) -> std::result::Result<Vec<crate::providers::DslCandidate>, crate::providers::LlmError>
        {
            Ok(self.candidates.clone())
        }

        fn name(&self) -> &'static str {
            "StubLlm"
        }
    }

    /// `UAI-UT-CASE-010`: `PipelineConfig` 的形状与序列化
    #[test]
    fn test_case_010_module_skeleton_processing_run() {
        // (1) PipelineConfig::default() seed 固定为 0xDEAD_BEEF
        let cfg = PipelineConfig::default();
        assert_eq!(cfg.seed, 0xDEAD_BEEF);
        // (2) PipelineConfig 可 Debug + Clone + Serialize
        let cfg2 = cfg.clone();
        let _ = format!("{cfg2:?}");
        // (3) JSON 序列化往返（serde 输出十进制，不含 0x 前缀）
        let json = serde_json::to_string(&cfg).expect("PipelineConfig serializable");
        assert!(json.contains("3735928559"));
    }

    /// UAI-UT-CASE-018: 同一输入 → 同一输出（确定性）
    #[test]
    fn test_case_018_module_skeleton_parallel_serial() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let cfg = PipelineConfig::default();

        // 串行
        let first = run_pipeline(&input, &cfg).expect("pipeline must succeed");
        // "并行" = 独立再跑一次, 结果必须完全一致
        let second = run_pipeline(&input, &cfg).expect("pipeline must succeed");

        assert_eq!(first, second, "pipeline must be deterministic");
        assert!(first.confidence > 0.0, "confidence must be positive");
    }

    /// 真实失败语义：输入不存在 → `UAI-E-4001`，而不是"未实现"
    #[test]
    fn test_pipeline_reports_real_input_errors() {
        let input = MeshInput::from_file(fixture("nonexistent.obj")).expect("path resolves");
        let cfg = PipelineConfig::default();
        let err = run_pipeline(&input, &cfg).expect_err("missing file must fail");
        assert_eq!(err.code(), "UAI-E-4001");
    }

    /// 有效输入必须产出骨架
    #[test]
    fn test_pipeline_produces_skeleton_for_valid_mesh() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let out = run_pipeline(&input, &PipelineConfig::default()).expect("pipeline must succeed");
        // `skeleton_id != 0` 几乎恒真（空骨架的内容哈希也非 0）⇒ 补**有意义的**断言：
        // 关节数必须与摘要一致、置信度必须落在 [0,1]。
        assert_ne!(out.skeleton_id, 0);
        assert!(
            out.joint_count > 0,
            "a real rig must carry joints, got {}",
            out.joint_count
        );
        assert!((0.0..=1.0).contains(&out.confidence));
    }

    /// 完整流水线必须产出**真实骨架**（有关节、有轴、有 DOF），
    /// 而不只是三个数字。
    #[test]
    fn test_full_pipeline_produces_real_skeleton() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let out = run_pipeline_with(
            &input,
            &PipelineConfig::default(),
            &PipelineProviders::default(),
        )
        .expect("pipeline must succeed");
        assert!(out.skeleton.joint_count() > 0, "skeleton must have joints");
        assert!(
            out.skeleton.total_dof() > 0,
            "skeleton must carry degrees of freedom"
        );
        assert!(out.compiled.is_some(), "DSL must compile");
        assert!(!out.hypotheses.is_empty());
        assert!(!out.part_graph.regions.is_empty());
        assert!(!out.evidence.vector.is_empty());
    }

    /// 无 LLM / 无物理 Provider 时必须**标记降级**，
    /// 不得把"没做"读成"做得好"。
    #[test]
    fn test_degraded_modes_are_flagged() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let out = run_pipeline_with(
            &input,
            &PipelineConfig::default(),
            &PipelineProviders::default(),
        )
        .expect("pipeline must succeed");
        assert!(out.degraded_modes.contains(&DegradedMode::LlmDegraded));
        assert!(out.degraded_modes.contains(&DegradedMode::PhysicsSkipped));
        // 物理验证必须表达"跳过"而不是"失败"
        assert!(out.validations[0].validation_skipped);
        assert_eq!(out.validations[0].overall_pass, None);
    }

    /// 回归防线（R7-05）：骨架 ID 必须**内容寻址** ——
    /// **仅位置不同**的两个骨架（名称、关节数、轴、DOF 全相同）必须得到不同的 ID。
    ///
    /// 变异测试实测：把 `skeleton_content_hash` 里关节内容的喂入删掉后，
    /// 本仓库原有的 ID 相关测试（"同输入同 ID" / "换 seed 换 ID"）**全部照绿** ——
    /// 即"内容寻址"当时**并没有被真正证明**，只有 seed 与计数参与哈希。
    #[test]
    fn test_skeleton_hash_depends_on_joint_geometry() {
        let base = skeleton_with_single_joint(0.0);
        let moved = skeleton_with_single_joint(1.5);
        // 前置：两个骨架除位置外完全一致
        assert_eq!(base.name, moved.name);
        assert_eq!(base.joints.len(), moved.joints.len());
        assert!((base.joints[0].position.x - moved.joints[0].position.x).abs() > f32::EPSILON);
        // 内容寻址：位置不同 ⇒ ID 不同
        assert_ne!(
            skeleton_content_hash(&base, 7),
            skeleton_content_hash(&moved, 7),
            "content-addressed id must change when joint geometry changes"
        );
    }

    /// 回归防线（R7-05 补强）：**层级**不同 ⇒ ID 不同。
    ///
    /// 只喂位置/轴/DOF 时，"扁平"（两个根关节）与"嵌套"（第二个关节挂在第一个下）
    /// 会得到**同一个** ID —— 而层级是骨架内容的一部分。
    #[test]
    fn test_skeleton_hash_depends_on_joint_hierarchy() {
        let flat = skeleton_with_two_joints(None);
        let nested = skeleton_with_two_joints(Some(0));
        // 前置：位置 / 名称 / 数量全同，只差层级
        assert_eq!(flat.joints.len(), nested.joints.len());
        assert!((flat.joints[0].position.x - nested.joints[0].position.x).abs() < f32::EPSILON);
        assert!((flat.joints[1].position.x - nested.joints[1].position.x).abs() < f32::EPSILON);
        assert_ne!(flat.joints[1].parent, nested.joints[1].parent);
        // 内容寻址：层级不同 ⇒ ID 不同
        assert_ne!(
            skeleton_content_hash(&flat, 7),
            skeleton_content_hash(&nested, 7),
            "content-addressed id must change when joint hierarchy changes"
        );
    }

    /// 骨架 ID 必须是**内容寻址**：不同配置 → 不同 ID。
    #[test]
    fn test_skeleton_id_is_content_addressed() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let cfg = PipelineConfig::default();
        let a = run_pipeline(&input, &cfg).expect("pipeline");
        let b = run_pipeline(&input, &cfg).expect("pipeline");
        assert_eq!(a.skeleton_id, b.skeleton_id, "same input → same id");

        // 换一个 seed → ID 必须变（证明 ID 确实由内容与配置派生，而非常量）
        let mut cfg2 = cfg.clone();
        cfg2.seed = cfg.seed.wrapping_add(1);
        let c = run_pipeline(&input, &cfg2).expect("pipeline");
        assert_ne!(a.skeleton_id, c.skeleton_id);
    }

    /// 回归防线：全部候选编译失败 ⇒ **结构化错误**（`UAI-E-6001/6002`），
    /// 不得产出"空骨架 + warning"的半成品（口径见 `UAI-DD-SEQ §5.2` 与审计 §7.3）。
    #[test]
    fn test_all_candidates_failing_to_compile_yields_structured_error() {
        let bad = Hypothesis {
            id: "bad".into(),
            // 缺 `role` ⇒ 语义错误（`MissingPartRole`）
            dsl: "STRUCTURE broken { PART p { SEGMENT seg0 } }".into(),
            confidence: 0.9,
            is_primary: true,
            source_rule_refs: vec![],
            origin: crate::hypothesis::HypothesisOrigin::Llm,
            rank: None,
        };
        let (used, compiled, err, _rejected) = compile_first(&[bad]);
        assert!(used.is_none(), "no candidate must compile");
        assert!(compiled.is_none(), "no candidate must compile");
        let err = err.expect("the first compile error must be carried");
        assert!(
            err.code() == "UAI-E-6001" || err.code() == "UAI-E-6002",
            "must be a structured DSL error, got {}",
            err.code()
        );
    }

    /// 回归防线（HIGH-B）：`compile_first` 必须回传**被采用者**，
    /// 且**优先尝试主假设** —— 降级标志与置信度归因都靠它。
    #[test]
    fn test_compile_first_prefers_primary_and_reports_the_adopted_hypothesis() {
        let good = |id: &str, conf: f32, primary: bool| Hypothesis {
            id: id.into(),
            dsl: "STRUCTURE s { PART p { role: trunk SEGMENT seg0 JOINT hinge } }".into(),
            confidence: conf,
            is_primary: primary,
            source_rule_refs: vec![],
            origin: crate::hypothesis::HypothesisOrigin::Llm,
            rank: None,
        };
        // 数组顺序：低置信在前、高置信在后，但**主假设**是后者
        let hyps = vec![good("low", 0.2, false), good("primary", 0.6, true)];
        let (used, compiled, err, _rejected) = compile_first(&hyps);
        assert!(err.is_none());
        assert!(compiled.is_some());
        assert_eq!(
            used.expect("adopted hypothesis must be reported").id,
            "primary",
            "the primary hypothesis must be compiled first"
        );
    }

    /// 回归防线（HIGH-A / HIGH-B）：LLM 返回**语义非法**的 DSL 时，
    /// ① 该候选**不得**被当作可用假设（更不得成为主假设）；
    /// ② 真实降级必须打 `LlmDegraded`；
    /// ③ 正向证据里**不得**出现该候选的自报置信度（否则是虚报）。
    ///
    /// 独立审核 `PROBE2b` / `PROBE4` 实测：修复前该候选会**存活为主假设**，
    /// 置信度被归因于它（0.6647），且**未**打 `LlmDegraded` 标志。
    #[test]
    fn test_semantically_invalid_llm_candidate_is_rejected_and_degradation_is_flagged() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        // 语法合法但**语义非法**：重复 PART 名（`DuplicatePartName`）
        let llm = StubLlm {
            candidates: vec![crate::providers::DslCandidate {
                id: "broken".into(),
                dsl: "STRUCTURE s { PART p { role: trunk SEGMENT seg0 } \
                       PART p { role: trunk SEGMENT seg1 } }"
                    .into(),
                self_confidence: 0.95,
                is_primary: true,
            }],
        };
        let providers = PipelineProviders {
            llm: Some(&llm),
            ..PipelineProviders::default()
        };
        let out = run_pipeline_with(&input, &PipelineConfig::default(), &providers)
            .expect("pipeline must not fail");

        // ① 语义非法的候选不得留在假设列表里
        assert!(
            !out.hypotheses.iter().any(|h| h.id == "broken"),
            "a semantically invalid candidate must not survive as a hypothesis: {:?}",
            out.hypotheses
        );
        // ② 真实降级必须打标志
        assert!(
            out.degraded_modes.contains(&DegradedMode::LlmDegraded),
            "actual degradation must be flagged: {:?}",
            out.degraded_modes
        );
        // ③ 正向证据里不得出现 LLM 自报置信度（它根本没参与）
        assert!(
            !out.confidence
                .positive_evidence
                .iter()
                .any(|e| e.contains("llm self confidence")),
            "a rejected LLM candidate must not contribute positive evidence: {:?}",
            out.confidence.positive_evidence
        );
    }

    /// 回归防线（骨架不变量）：关节 / 骨骼 / 层级必须自洽。
    ///
    /// 独立审核 LOW-J：全仓库**零断言**覆盖这些关系 ⇒ 骨架导出改坏也测不出来。
    #[test]
    fn test_skeleton_invariants_hold() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let out = run_pipeline_with(
            &input,
            &PipelineConfig::default(),
            &PipelineProviders::default(),
        )
        .expect("pipeline must succeed");
        let skel = &out.skeleton;

        // (1) 总 DOF == 各关节 DOF 之和
        let sum: u32 = skel.joints.iter().map(|j| j.dof.total()).sum();
        assert_eq!(
            skel.total_dof(),
            sum,
            "total DOF must equal the sum of joint DOFs"
        );

        // (2) 骨骼数 == 非根关节数（每个非根关节连一条到父关节的骨）
        let root_count = skel.joints.iter().filter(|j| j.parent.is_none()).count();
        assert_eq!(
            skel.bone_count(),
            skel.joint_count() - root_count,
            "one bone per non-root joint"
        );

        // (3) 骨骼的 parent/child 必须指向真实存在的关节，且互为对应
        for bone in &skel.bones {
            let parent = bone.parent_joint.expect("bone must have a parent joint");
            let child = bone.child_joint.expect("bone must have a child joint");
            assert!(
                skel.joints.iter().any(|j| j.id == parent),
                "bone parent joint {parent} must exist"
            );
            assert!(
                skel.joints.iter().any(|j| j.id == child),
                "bone child joint {child} must exist"
            );
            let child_joint = skel.joints.iter().find(|j| j.id == child).expect("child");
            assert_eq!(
                child_joint.parent,
                Some(parent),
                "bone parent/child must agree with the joint hierarchy"
            );
        }

        // (4) 关节父子链**无环**（每个关节沿 parent 上溯必须终止）
        for joint in &skel.joints {
            let mut seen = std::collections::BTreeSet::new();
            let mut cursor = joint.parent;
            let mut steps = 0usize;
            while let Some(pid) = cursor {
                assert!(seen.insert(pid), "joint hierarchy must be acyclic");
                assert!(
                    steps <= skel.joint_count(),
                    "joint parent chain must terminate"
                );
                steps += 1;
                cursor = skel
                    .joints
                    .iter()
                    .find(|j| j.id == pid)
                    .and_then(|j| j.parent);
            }
        }
    }

    /// 守卫测试：EXIT-006 / UAI-DD-NFR-003 —— `stage_timeline` 必须精确覆盖模块 1-10。
    #[test]
    fn test_stage_timeline_covers_modules_1_to_10() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let out = run_pipeline_with(
            &input,
            &PipelineConfig::default(),
            &PipelineProviders::default(),
        )
        .expect("pipeline must succeed");

        let ids: Vec<u32> = out.stage_timeline.iter().map(|s| s.stage_id).collect();
        assert_eq!(
            ids,
            (1..=10).collect::<Vec<u32>>(),
            "stage_timeline must contain exactly modules 1-10 in order, got {ids:?}"
        );
        for stage in &out.stage_timeline {
            assert!(
                stage.end_at > stage.start_at,
                "stage {} must have end_at > start_at",
                stage.stage_id
            );
        }
        // 无 Provider ⇒ 阶段 9（物理验证）必须如实标记为跳过，不得伪报成功
        let stage9 = out
            .stage_timeline
            .iter()
            .find(|s| s.stage_id == 9)
            .expect("stage 9 must exist");
        assert_eq!(stage9.status, StageStatus::Skipped);
        // 无 Provider ⇒ 阶段 5（联合检索）同理：没跑就标 Skipped，不得伪报 Success
        let stage5 = out
            .stage_timeline
            .iter()
            .find(|s| s.stage_id == 5)
            .expect("stage 5 must exist");
        assert_eq!(
            stage5.status,
            StageStatus::Skipped,
            "a retrieval that never ran must be reported as skipped, not as success"
        );
    }

    /// EXIT-006 确定性：相同输入两次运行的阶段轨迹必须完全一致。
    #[test]
    fn test_stage_timeline_is_deterministic() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let cfg = PipelineConfig::default();
        let first = run_pipeline_with(&input, &cfg, &PipelineProviders::default())
            .expect("pipeline must succeed");
        let second = run_pipeline_with(&input, &cfg, &PipelineProviders::default())
            .expect("pipeline must succeed");
        assert_eq!(first.stage_timeline, second.stage_timeline);
    }

    /// UAI-DD-SEQ §5.2：被拒候选的编译失败必须留痕（不得静默丢弃）。
    ///
    /// 候选在进入阶段 7 前会被 `compile_dsl` 预筛，因此阶段 8 的拒绝分支
    /// 主要作为**防御性护栏**存在 —— 这里直接对 `compile_first` 断言其回传。
    #[test]
    fn test_compile_first_records_rejected_candidate_failures() {
        let hyp = |id: &str, dsl: &str, primary: bool| Hypothesis {
            id: id.into(),
            dsl: dsl.into(),
            confidence: 0.9,
            is_primary: primary,
            source_rule_refs: vec![],
            origin: crate::hypothesis::HypothesisOrigin::Llm,
            rank: None,
        };
        let hyps = vec![
            hyp(
                "broken",
                "STRUCTURE s { PART p { role: trunk SEGMENT seg0 } \
                 PART p { role: trunk SEGMENT seg1 } }",
                true,
            ),
            hyp(
                "good",
                "STRUCTURE s { PART p { role: trunk SEGMENT seg0 JOINT hinge } }",
                false,
            ),
        ];
        let (used, compiled, err, rejected) = compile_first(&hyps);
        assert!(err.is_none(), "a fallback candidate compiles: {err:?}");
        assert!(compiled.is_some());
        assert_eq!(
            used.expect("adopted hypothesis").id,
            "good",
            "the primary is tried first, then the fallback"
        );
        assert!(
            rejected.iter().any(|w| w.contains("broken")),
            "rejected candidate must be recorded: {rejected:?}"
        );
    }

    /// 阶段 8 的降级告警必须如实进入 `stage_timeline`：DSL 标识符无法解析到
    /// 拓扑节点时，阶段 8 的状态须为 `Degraded` 且告警原文可见。
    #[test]
    fn test_stage_8_records_unresolved_identifier_warning() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let llm = StubLlm {
            candidates: vec![crate::providers::DslCandidate {
                id: "good".into(),
                dsl: "STRUCTURE s { PART p { role: trunk SEGMENT seg0 JOINT hinge } }".into(),
                self_confidence: 0.6,
                is_primary: true,
            }],
        };
        let providers = PipelineProviders {
            llm: Some(&llm),
            ..PipelineProviders::default()
        };
        let out = run_pipeline_with(&input, &PipelineConfig::default(), &providers)
            .expect("pipeline must succeed via the good candidate");

        let stage8 = out
            .stage_timeline
            .iter()
            .find(|s| s.stage_id == 8)
            .expect("stage 8 must exist");
        assert!(
            stage8
                .warnings
                .iter()
                .any(|w| w.contains("could not be resolved")),
            "unresolved identifier must be recorded in stage 8 warnings: {:?}",
            stage8.warnings
        );
        assert_eq!(stage8.status, StageStatus::Degraded);
    }

    /// 守卫测试：本模块**已实装**
    #[test]
    fn test_module_pipeline_status_marker() {
        assert!(
            crate::pipeline::MODULE_STATUS.starts_with("implemented: "),
            "已实装功能的模块必须自称 implemented: got {:?}",
            crate::pipeline::MODULE_STATUS
        );
    }

    /// 物理端口测试替身：按假设 ID 决定**通过 / 否决**
    ///
    /// mock crate 的物理预置是**场景级**的（`UAI-MOCK-001` §C.2 无 per-candidate 字段），
    /// 单个场景内无法区分候选 —— 而「物理否决 ⇒ 对应假设 rank 靠后」
    /// 恰恰要求**区分**候选。故域层用例自带这个替身。
    struct SelectivePhysics {
        /// 被物理否决的假设 ID
        vetoed: Vec<String>,
    }

    impl crate::providers::PhysicsProvider for SelectivePhysics {
        fn simulate(
            &self,
            rig_hypothesis: &crate::providers::RigHypothesis,
            _motion_probes: &[crate::providers::MotionProbe],
            _timeout_ms: u64,
        ) -> std::result::Result<crate::providers::ValidationMetrics, crate::providers::PhysicsError>
        {
            if self.vetoed.iter().any(|id| id == &rig_hypothesis.id) {
                // 穿透 ＋ 高拉伸 ⇒ 物理得分归零 ⇒ 置信度折扣到 0
                Ok(crate::providers::ValidationMetrics {
                    penetration: true,
                    stretching_score: 0.9,
                    joint_instability_score: 0.1,
                    overall_pass: false,
                })
            } else {
                Ok(crate::providers::ValidationMetrics {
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

    /// 两个候选的 LLM 替身（高置信 ＋ 主假设 ＝ `h1`；低置信 ＝ `h2`）
    fn two_candidate_llm() -> StubLlm {
        StubLlm {
            candidates: vec![
                crate::providers::DslCandidate {
                    id: "h1".into(),
                    dsl: "STRUCTURE main { PART part_0 { role: trunk SEGMENT seg_0 JOINT hinge } }"
                        .into(),
                    self_confidence: 0.9,
                    is_primary: true,
                },
                crate::providers::DslCandidate {
                    id: "h2".into(),
                    dsl:
                        "STRUCTURE alt { PART part_1 { role: appendage SEGMENT seg_1 JOINT ball } }"
                            .into(),
                    self_confidence: 0.4,
                    is_primary: false,
                },
            ],
        }
    }

    /// EXIT-004：物理否决 ⇒ 该假设置信度降低、**rank 靠后**，且**不被采用**
    ///
    /// `UAI-POC-EXIT-004`：「Mock Physics 返回『验证失败』时，能观察到假设置信度
    /// 相应降低（排序变化）」；仓库内的操作性口径见 `UAI-MOCK-001` §C.4：
    /// 「`preset_overall_pass=false` 场景下**对应假设 rank 靠后**」。
    ///
    /// 旧架构下这在**结构上不可能**（排序在物理验证之前一次性完成，且只验主假设一条），
    /// 本用例把「不可能」变成可观察的事实。
    #[test]
    fn test_exit_004_physics_veto_demotes_candidate_and_reorders_rank() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let llm = two_candidate_llm();
        let physics = SelectivePhysics {
            vetoed: vec!["h1".to_string()],
        };
        let providers = PipelineProviders {
            llm: Some(&llm),
            physics: Some(&physics),
            ..PipelineProviders::default()
        };
        let out = run_pipeline_with(&input, &PipelineConfig::default(), &providers)
            .expect("pipeline must succeed");

        // ① 被否决的候选：置信度被折扣
        let h1 = out
            .hypotheses
            .iter()
            .find(|h| h.id == "h1")
            .expect("h1 must survive");
        let h2 = out
            .hypotheses
            .iter()
            .find(|h| h.id == "h2")
            .expect("h2 must survive");
        assert!(
            h1.confidence < 0.9,
            "a vetoed hypothesis must lose confidence, got {}",
            h1.confidence
        );

        // ② 被否决的候选 **rank 靠后**
        let rank_of = |h: &Hypothesis| h.rank.unwrap_or(u32::MAX);
        assert!(
            rank_of(h1) > rank_of(h2),
            "the vetoed hypothesis must rank behind: h1={:?} h2={:?}",
            h1.rank,
            h2.rank
        );

        // ③ 被否决的候选**不被采用**；产出 rig 的是幸存候选
        assert!(!h1.is_primary, "a vetoed hypothesis must not be adopted");
        assert!(h2.is_primary, "the surviving candidate must be adopted");
        assert_eq!(
            out.compiled.as_ref().expect("compiled rig").name,
            "alt",
            "the rig must come from the candidate that passed physics"
        );

        // ④ 逐候选留痕：否决事实必须有验证报告
        assert_eq!(out.validations.len(), 2, "one report per candidate");
        let v1 = out
            .validations
            .iter()
            .find(|r| r.hypothesis_id == "h1")
            .expect("h1 report");
        assert_eq!(v1.overall_pass, Some(false));
        assert!(
            !v1.failure_reasons.is_empty(),
            "a veto must leave a machine-readable reason"
        );

        // ⑤ 阶段 9 必须如实记下否决（不得静默）
        let stage9 = out
            .stage_timeline
            .iter()
            .find(|s| s.stage_id == 9)
            .expect("stage 9 must exist");
        assert!(
            stage9
                .warnings
                .iter()
                .any(|w| w.contains("h1") && w.contains("rejected")),
            "stage 9 must record the veto: {:?}",
            stage9.warnings
        );
    }

    /// EXIT-004 边界：**全部**候选都被物理否决 ⇒ 仍产出 rig，但否决事实必须留痕
    ///
    /// 口径依据 `UAI-E-3020`（物理仿真失败 ⇒ 跳过物理验证, 仅输出骨架）：
    /// 「物理失败」**不**等于「整条流水线失败」—— 但产出的 rig **没有**通过物理验证，
    /// 这一点必须写进告警，否则下游会把「产出了 rig」读成「rig 是好的」。
    #[test]
    fn test_exit_004_all_candidates_vetoed_still_produces_rig_with_veto_recorded() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let llm = two_candidate_llm();
        let physics = SelectivePhysics {
            vetoed: vec!["h1".to_string(), "h2".to_string()],
        };
        let providers = PipelineProviders {
            llm: Some(&llm),
            physics: Some(&physics),
            ..PipelineProviders::default()
        };
        let out = run_pipeline_with(&input, &PipelineConfig::default(), &providers)
            .expect("physics rejection must not fail the whole pipeline");

        // rig 仍然产出
        assert!(
            out.skeleton.joint_count() > 0,
            "the rig must still be produced"
        );
        assert!(out.compiled.is_some(), "the rig must still be compiled");

        // 全部候选的验证报告都是「失败」（不是「跳过」）
        assert_eq!(out.validations.len(), 2);
        assert!(
            out.validations
                .iter()
                .all(|r| r.overall_pass == Some(false)),
            "every candidate must be recorded as rejected"
        );

        // 顶层告警必须说明「这个 rig 没有通过物理验证」
        assert!(
            out.warnings
                .iter()
                .any(|w| w.contains("has not passed physical validation")),
            "the top-level warning must state the rig failed physics: {:?}",
            out.warnings
        );

        // 阶段 9 必须说明「全部候选被否决」
        let stage9 = out
            .stage_timeline
            .iter()
            .find(|s| s.stage_id == 9)
            .expect("stage 9 must exist");
        assert!(
            stage9
                .warnings
                .iter()
                .any(|w| w.contains("were rejected by physics validation")),
            "stage 9 must record the blanket veto: {:?}",
            stage9.warnings
        );
    }

    /// EXIT-004 对照：同一组候选，物理**否决** vs 物理**通过**
    ///
    /// 「能观察到假设置信度相应降低」的**直接**证据：
    /// 两次运行只有物理结果不同，最终置信度必须**更低**。
    ///
    /// **有牙齿**：若把折扣环节去掉（被否决的候选照旧采用、照旧带原置信度），
    /// 两次运行的置信度会**相等** ⇒ 本断言立刻失败。
    #[test]
    fn test_exit_004_confidence_is_lower_when_physics_rejects() {
        let input = MeshInput::from_file(fixture("cube.obj")).expect("cube.obj must be present");
        let cfg = PipelineConfig::default();

        let llm_pass = two_candidate_llm();
        let physics_pass = SelectivePhysics { vetoed: Vec::new() };
        let passed = run_pipeline_with(
            &input,
            &cfg,
            &PipelineProviders {
                llm: Some(&llm_pass),
                physics: Some(&physics_pass),
                ..PipelineProviders::default()
            },
        )
        .expect("passing physics must succeed");

        let llm_reject = two_candidate_llm();
        let physics_reject = SelectivePhysics {
            vetoed: vec!["h1".to_string(), "h2".to_string()],
        };
        let rejected = run_pipeline_with(
            &input,
            &cfg,
            &PipelineProviders {
                llm: Some(&llm_reject),
                physics: Some(&physics_reject),
                ..PipelineProviders::default()
            },
        )
        .expect("rejecting physics must still succeed");

        // ① 被否决那次的最终置信度**更低**
        assert!(
            rejected.confidence.confidence < passed.confidence.confidence,
            "physics rejection must lower the confidence: rejected={} passed={}",
            rejected.confidence.confidence,
            passed.confidence.confidence
        );

        // ② 被否决候选的自报置信度**必须**被折扣（不是只看最终分）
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
            "the vetoed hypothesis must lose confidence: rejected={} passed={}",
            rejected_h1.confidence,
            passed_h1.confidence
        );

        // ③ 置信度为 0 的分量**不得**被列进正向证据（那是虚报）
        assert!(
            !rejected
                .confidence
                .positive_evidence
                .iter()
                .any(|e| e.contains("llm self confidence")),
            "a zero confidence must not be listed as positive evidence: {:?}",
            rejected.confidence.positive_evidence
        );
    }
}
