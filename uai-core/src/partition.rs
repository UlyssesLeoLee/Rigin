//! # Partition 模块（层级化结构拆分 / Structural Decomposition Engine）
//!
//! 依 `UAI-BD-FUNC-003` / `UAI-DD-MOD-004` 实现：自顶向下递归执行 Structural Grammar
//! 规则集，对每个 Region 输出"继续拆分 / 终止"判定及**可追溯的**触发规则引用，
//! 产出 **Structural Part Graph**（层级树 + 每层判定依据）。
//!
//! 内部组件（对应 `UAI-DD-MOD-004`）：
//!
//! | 组件 | 本模块实现 |
//! |---|---|
//! | `GrammarRuleEngine` | [`evaluate_rule`] / [`evaluate_all_rules`] → [`RuleVerdict`] |
//! | `DecompositionController` | [`should_decompose_further`]（§7.2 加权求和） |
//! | `PartGraphBuilder` | [`partition_graph`] → [`StructuralPartGraph`] |
//!
//! ## 判定模型（`UAI-DD-ALG-002` §7.2，本实现的**明确口径**）
//!
//! 判定是**加权求和**，不是"首个命中即拆分"：
//!
//! ```text
//! triggered          = [v for v in verdicts if v.trigger]
//! weighted_confidence = Σ(conf_i × weight_i) / Σ(weight_i)      // 归一化
//! weighted_confidence > threshold_continue  =>  ContinueDecompose
//! 否则                                        =>  Terminate
//! ```
//!
//! | 项 | 口径 |
//! |---|---|
//! | 加权口径 | **归一化**加权平均：`Σ(conf×weight) / Σ(weight)`；`Σ(weight) == 0` 时取 `0.0` |
//! | 参与加权的集合 | **仅 `trigger == true`** 的 verdict（§7.2 `triggered` 过滤） |
//! | 阈值 | `threshold_continue` **可注入**（`PartitionConfig`），比较为**严格大于**（`>`），边界相等 ⇒ `Terminate` |
//! | 权重来源 | `PartitionConfig::rule_weights`（`BTreeMap<GrammarRule, f32>`）；未登记的规则权重记为 `0.0` |
//! | 无触发规则 | `Σ(weight) == 0` ⇒ 加权置信度 `0.0` ⇒ `Terminate`（CASE-034） |
//!
//! ## 规则评分与触发条件（本实现的**明确口径**）
//!
//! | 规则 | 评分 | 触发条件 | 默认权重 |
//! |---|---|---|---|
//! | `Bottleneck` | `bottleneck_score` = (区域节点数 − 移除瓶颈点后最大连通分量) / (区域节点数 − 1) | 存在 `degree >= bottleneck_min_degree` 的瓶颈点集；`\|B\| <= max(1, \|S\|/4)`；移除后连通分量 ≥ 2；评分 > 0.5 | 1.0 |
//! | `Hub` | `hub_score` = 同上（以枢纽节点 h 为割点） | 存在 h，移除后连通分量 ≥ 3；评分 > 0.5 | 1.0 |
//! | `Repetition` | `repetition_score` = 重复类别节点数 / 区域节点数 | 存在**局部签名**相同的节点群（≥ 2 个）且该群不覆盖整区 | 0.6 |
//! | `Symmetry` | `symmetry_score` = 存在镜像对应节点的节点数 / 区域节点数 | 评分 > 0.7 且存在镜像对 | 0.8 |
//! | `Chain` | `chain_score` = `degree <= 2` 的节点占比 | 区域**全部**节点 `degree <= 2` | **0.0** |
//! | `MotionIndependence` | — | **不可求值**（无运动数据） | 0.0 |
//! | `DeformationContinuity` | — | **不可求值**（无形变数据） | 0.0 |
//! | `PhysicsOverride` | — | **不可求值**（无物理数据） | 0.0 |
//!
//! `Chain` 默认权重为 **0.0**：链状结构的检出是**终止性证据** —— 若让它参与加权，
//! 链会被判为"值得继续拆分"，与"链即末端形态"的语义相反。
//!
//! ## 拆分方案（how）与判定（whether）解耦
//!
//! 加权求和决定**是否继续拆分**；拆分**怎么切**由命中的规则按固定优先级给出：
//! `Bottleneck` > `Hub` > `Repetition` > `Symmetry`。
//! 优先取第一个能产出**非退化**方案（≥ 2 个子区域）的命中规则。
//!
//! ## 关键口径补充
//!
//! | 项 | 口径 |
//! |---|---|
//! | 根区域 | id = 0，覆盖图中**全部**节点（按 id 升序），`depth = 0`，`parent = None` |
//! | 遍历顺序 | `VecDeque` FIFO；区域 id 按创建顺序递增分配，故 FIFO 顺序 ≡ 区域 id 升序 |
//! | 尺寸 / 深度约束 | 节点数 `< min_region_size` 或 `depth >= max_depth` ⇒ 强制 `Terminate`（优先于加权判定） |
//! | 退化拆分 | 无任何规则能给出 ≥ 2 个子区域的方案 ⇒ `Terminate`（不产出单子区域的退化拆分） |
//! | 规则引用 | 每个区域都带**非空** `triggering_rules`：命中规则优先；无命中时保留一条 `trigger = false` 的 verdict 引用（CASE-039） |
//! | 度数来源 | 取自 `GraphNode.degree`（`build_topology_graph` 产出时与邻接表大小一致）；邻居度数同样取自**全图** |
//! | 连通分量 | 一律在**诱导子图**（仅区域成员之间的边）上计算 |
//! | `Bottleneck` 护栏 | `\|B\| <= max(1, \|S\| / 4)`：区域内几乎每个节点都是高分叉点时（如管状网格的每个内部环点），按分叉点切分只会得到碎片区域 —— 那不是结构拆分，是噪声，故必须拒绝 |
//! | 角色 | 根区域恒为 `Trunk`；`ContinueDecompose` 的子区域为 `Appendage`；命中 `Chain` 的区域为 `Appendage` |
//! | 空输入 | 拓扑图无节点 ⇒ 安全返回**空** `StructuralPartGraph`（不 panic、不报错）（CASE-038） |
//! | 确定性 | 全部遍历使用 `BTreeMap` / `BTreeSet`，子区域按最小节点 id 升序编号 ⇒ 同一输入两次调用结果完全相等 |
//!
//! ## 不可求值规则（**已登记偏离**）
//!
//! | 规则 | 状态 | 依赖 |
//! |---|---|---|
//! | `MotionIndependence` | 本 `PoC` 阶段**未实装**（仅登记） | V1+ 运动数据 |
//! | `DeformationContinuity` | 本 `PoC` 阶段**未实装**（仅登记） | V1+ 形变数据 |
//! | `PhysicsOverride` | 本 `PoC` 阶段**未实装**（仅登记） | V1+ 物理仿真 |
//!
//! 三者的 `is_evaluable_without_physics()` 恒为 `false`；其 verdict 恒为
//! `trigger = false`、`confidence = 0.0`、explanation 分别为
//! `no motion evidence` / `no deformation evidence` / `no physics evidence`（CASE-032）。
//! 它们**不会**出现在 `applied_rules` 中 —— 登记而不假装实现。
//!
//! ## `UAI-BD-FUNC-003` 实现登记
//!
//! | 项 | 状态 |
//! |---|---|
//! | `GrammarRuleEngine`（规则判定 → `RuleVerdict`） | 已实装（8 条规则，5 条可求值） |
//! | `DecompositionController`（§7.2 加权求和判定） | 已实装 |
//! | `PartGraphBuilder`（层级树 + 触发规则引用） | 已实装 |
//! | **已登记偏离** | `MotionIndependence` / `DeformationContinuity` / `PhysicsOverride` 本 `PoC` 阶段未实装，依赖 V1+ 的运动 / 形变 / 物理数据 |

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::error::UaiError;
use crate::mesh::Vec3;
use crate::numeric::count_to_f32;
use crate::rig_types::PartRole;
use crate::topology::{NodeId, TopologyGraph};

/// `Bottleneck` / `Hub` 规则的触发评分下限
const JUNCTION_TRIGGER_FLOOR: f32 = 0.5;
/// `Symmetry` 规则的触发评分下限
const SYMMETRY_TRIGGER_FLOOR: f32 = 0.7;

/// Structural Grammar 规则（`UAI-BD-FUNC-003` / `UAI-DD-MOD-004`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
pub enum GrammarRule {
    /// 瓶颈规则：高分叉节点构成窄颈
    Bottleneck,
    /// 运动独立性规则（**本 `PoC` 阶段未实装**，依赖 V1+ 运动数据）
    MotionIndependence,
    /// 形变连续性规则（**本 `PoC` 阶段未实装**，依赖 V1+ 形变数据）
    DeformationContinuity,
    /// 对称规则：质心镜像对
    Symmetry,
    /// 重复规则：局部签名相同的节点群
    Repetition,
    /// 链规则：链状结构（**终止性**证据，默认权重 0.0）
    Chain,
    /// 枢纽规则：割点分裂出 3 块以上
    Hub,
    /// 物理覆盖规则（**本 `PoC` 阶段未实装**，依赖 V1+ 物理仿真）
    PhysicsOverride,
}

impl GrammarRule {
    /// 规则标识（与设计书命名一致）
    pub fn id(&self) -> &'static str {
        match self {
            Self::Bottleneck => "Bottleneck",
            Self::MotionIndependence => "MotionIndependence",
            Self::DeformationContinuity => "DeformationContinuity",
            Self::Symmetry => "Symmetry",
            Self::Repetition => "Repetition",
            Self::Chain => "Chain",
            Self::Hub => "Hub",
            Self::PhysicsOverride => "PhysicsOverride",
        }
    }

    /// 一句话说明（中文）
    pub fn description(&self) -> &'static str {
        match self {
            Self::Bottleneck => "高分叉节点构成窄颈：把瓶颈点与其周边连通分量切分开",
            Self::MotionIndependence => {
                "按各部分的相对运动独立性切分：需要运动数据，本 PoC 阶段未实装"
            }
            Self::DeformationContinuity => "按形变连续性边界切分：需要形变数据，本 PoC 阶段未实装",
            Self::Symmetry => "按质心镜像对称对切分：成对节点合并为同一子区域",
            Self::Repetition => "按重复出现的局部结构签名切分：同签名节点合并为同一子区域",
            Self::Chain => "链状结构本身即末端形态：不再拆分，权重记 0 不参与继续拆分判定",
            Self::Hub => "枢纽节点移除后分裂出三块以上：以枢纽为界把区域切分",
            Self::PhysicsOverride => "按物理仿真覆盖优先级切分：需要物理数据，本 PoC 阶段未实装",
        }
    }

    /// 是否**无需**运动 / 形变 / 物理数据即可求值
    ///
    /// `MotionIndependence` / `DeformationContinuity` / `PhysicsOverride` 需要
    /// V1+ 的运动、形变与物理数据，本 `PoC` 阶段恒为 `false`。
    pub fn is_evaluable_without_physics(&self) -> bool {
        !matches!(
            self,
            Self::MotionIndependence | Self::DeformationContinuity | Self::PhysicsOverride
        )
    }

    /// 全部规则（按声明顺序，判定顺序即此顺序）
    pub fn all() -> [Self; 8] {
        [
            Self::Bottleneck,
            Self::MotionIndependence,
            Self::DeformationContinuity,
            Self::Symmetry,
            Self::Repetition,
            Self::Chain,
            Self::Hub,
            Self::PhysicsOverride,
        ]
    }
}

/// 单条 Grammar 规则对某个 Region 的评估结果（`UAI-DD-MOD-004` `RuleVerdict`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuleVerdict {
    /// 被评估的规则
    pub rule: GrammarRule,
    /// 是否触发
    pub trigger: bool,
    /// 触发置信度（未触发时为 `0.0`）
    pub confidence: f32,
    /// 判定依据（可追溯；评分以 `键=值` 形式给出）
    pub explanation: String,
}

/// 区域携带的规则引用（`UAI-FR-GRAM-002` 可追溯性）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuleReference {
    /// 被引用的规则
    pub rule: GrammarRule,
    /// 该规则的置信度
    pub confidence: f32,
    /// 该规则的判定依据
    pub explanation: String,
}

impl RuleReference {
    /// 被引用的规则
    pub fn rule(&self) -> GrammarRule {
        self.rule
    }

    /// 规则标识（等价于 `self.rule().id()`，便于直接拼接到字符串）
    pub fn id(&self) -> &'static str {
        self.rule.id()
    }
}

impl From<&RuleVerdict> for RuleReference {
    fn from(verdict: &RuleVerdict) -> Self {
        Self {
            rule: verdict.rule,
            confidence: verdict.confidence,
            explanation: verdict.explanation.clone(),
        }
    }
}

/// 区域拆分判定
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitDecision {
    /// 继续拆分（已生成子区域）
    ContinueDecompose,
    /// 终止拆分（不再展开）
    Terminate,
}

/// 结构区域（`Structural Part Graph` 的节点）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Region {
    /// 区域 ID（根区域为 0，子区域按创建顺序递增）
    pub id: u64,
    /// 父区域 ID（根区域为 `None`）
    pub parent: Option<u64>,
    /// 子区域 ID 列表
    pub children: Vec<u64>,
    /// 该区域覆盖的拓扑节点 ID（升序）
    pub node_ids: Vec<NodeId>,
    /// 层级深度（根区域为 0）
    pub depth: usize,
    /// 部件角色（根为 `Trunk`，`ContinueDecompose` 子区域与 `Chain` 区域为 `Appendage`）
    pub role: Option<PartRole>,
    /// 触发规则引用（**非空**，指向对应的 `RuleVerdict`）
    pub triggering_rules: Vec<RuleReference>,
    /// 拆分判定
    pub decision: SplitDecision,
}

/// 结构部件图（`UAI-BD-FUNC-003` 的输出）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructuralPartGraph {
    /// 区域表（区域 ID → 区域）
    pub regions: BTreeMap<u64, Region>,
    /// 根区域 ID 列表
    pub roots: Vec<u64>,
    /// 实际触发的规则（去重，保持首次出现顺序）
    pub applied_rules: Vec<GrammarRule>,
}

/// 层级化拆分参数
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartitionConfig {
    /// 最小区域节点数：小于该值的区域不再拆分
    pub min_region_size: usize,
    /// 最大层级深度：深度达到该值的区域不再拆分
    pub max_depth: usize,
    /// 瓶颈判定所需的最小节点度数
    pub bottleneck_min_degree: u32,
    /// 继续拆分的阈值（`THRESHOLD_CONTINUE`，可注入）
    pub threshold_continue: f32,
    /// 规则权重（供加权求和使用；未登记的规则权重记为 `0.0`）
    pub rule_weights: BTreeMap<GrammarRule, f32>,
}

impl Default for PartitionConfig {
    fn default() -> Self {
        Self {
            min_region_size: 3,
            max_depth: 3,
            bottleneck_min_degree: 4,
            threshold_continue: 0.5,
            rule_weights: default_rule_weights(),
        }
    }
}

/// 默认规则权重
///
/// `Chain` 权重为 `0.0`：链状结构是**终止性**证据，不参与"是否继续拆分"的加权判定。
pub fn default_rule_weights() -> BTreeMap<GrammarRule, f32> {
    BTreeMap::from([
        (GrammarRule::Bottleneck, 1.0),
        (GrammarRule::Hub, 1.0),
        (GrammarRule::Repetition, 0.6),
        (GrammarRule::Symmetry, 0.8),
        (GrammarRule::Chain, 0.0),
        (GrammarRule::MotionIndependence, 0.0),
        (GrammarRule::DeformationContinuity, 0.0),
        (GrammarRule::PhysicsOverride, 0.0),
    ])
}

/// 归一化加权置信度（`UAI-DD-ALG-002` §7.2）
///
/// `Σ(conf_i × weight_i) / Σ(weight_i)`，其中 `i` 只遍历**已触发**（`trigger == true`）的
/// verdict；`Σ(weight_i) == 0` 时返回 `0.0`。
pub fn weighted_confidence(verdicts: &[RuleVerdict], weights: &BTreeMap<GrammarRule, f32>) -> f32 {
    let mut numerator = 0.0f32;
    let mut denominator = 0.0f32;
    for verdict in verdicts.iter().filter(|v| v.trigger) {
        let weight = weights.get(&verdict.rule).copied().unwrap_or(0.0);
        numerator += verdict.confidence * weight;
        denominator += weight;
    }
    if denominator == 0.0 {
        return 0.0;
    }
    numerator / denominator
}

/// 分解控制器判定（`UAI-DD-ALG-002` §7.2）
///
/// 加权置信度**严格大于** `threshold_continue` ⇒ [`SplitDecision::ContinueDecompose`]；
/// 否则（含边界相等）⇒ [`SplitDecision::Terminate`]。
pub fn should_decompose_further(
    verdicts: &[RuleVerdict],
    config: &PartitionConfig,
) -> SplitDecision {
    if weighted_confidence(verdicts, &config.rule_weights) > config.threshold_continue {
        SplitDecision::ContinueDecompose
    } else {
        SplitDecision::Terminate
    }
}

/// 层级化结构拆分（`UAI-BD-FUNC-003` / `UAI-DD-MOD-004`）
///
/// 自顶向下递归执行 Structural Grammar 规则集，对每个 Region 输出
/// "继续拆分 / 终止"判定及触发规则引用，产出 `StructuralPartGraph`。
///
/// # Errors
///
/// 仅在**层级不变量被破坏**时返回 `UAI-E-2012 InconsistentHierarchy`；
/// 空输入（无节点）安全返回空 `StructuralPartGraph`，不报错。
pub fn partition_graph(
    graph: &TopologyGraph,
    config: &PartitionConfig,
) -> Result<StructuralPartGraph, UaiError> {
    if graph.nodes.is_empty() {
        // CASE-038：空输入安全返回，不 panic、不报错
        return Ok(StructuralPartGraph {
            regions: BTreeMap::new(),
            roots: Vec::new(),
            applied_rules: Vec::new(),
        });
    }
    let part = Partitioner::new(graph, config).run();
    check_hierarchy_invariants(&part)?;
    Ok(part)
}

/// 校验层级不变量：每个区域的子区域必须**恰好划分**其节点集合
fn check_hierarchy_invariants(part: &StructuralPartGraph) -> Result<(), UaiError> {
    for region in part.regions.values() {
        if region.children.is_empty() {
            continue;
        }
        let mut child_nodes: Vec<NodeId> = Vec::new();
        for child_id in &region.children {
            let child =
                part.regions
                    .get(child_id)
                    .ok_or_else(|| UaiError::InconsistentHierarchy {
                        msg: format!("region {} references missing child {child_id}", region.id),
                    })?;
            child_nodes.extend(child.node_ids.iter().copied());
        }
        child_nodes.sort_unstable();
        let mut parent_nodes = region.node_ids.clone();
        parent_nodes.sort_unstable();
        if child_nodes != parent_nodes {
            return Err(UaiError::InconsistentHierarchy {
                msg: format!(
                    "children of region {} do not partition its node set exactly",
                    region.id
                ),
            });
        }
    }
    Ok(())
}

/// 单条规则对某个 Region 的评估（`GrammarRuleEngine`）
pub fn evaluate_rule(
    rule: GrammarRule,
    region: &Region,
    graph: &TopologyGraph,
    config: &PartitionConfig,
) -> RuleVerdict {
    let members: BTreeSet<NodeId> = region.node_ids.iter().copied().collect();
    match rule {
        GrammarRule::Bottleneck => evaluate_bottleneck(graph, config, &members),
        GrammarRule::Hub => evaluate_hub(graph, &members),
        GrammarRule::Repetition => evaluate_repetition(graph, &members),
        GrammarRule::Symmetry => evaluate_symmetry(graph, &members),
        GrammarRule::Chain => evaluate_chain(graph, &members),
        GrammarRule::MotionIndependence => unavailable_verdict(rule, "no motion evidence"),
        GrammarRule::DeformationContinuity => unavailable_verdict(rule, "no deformation evidence"),
        GrammarRule::PhysicsOverride => unavailable_verdict(rule, "no physics evidence"),
    }
}

/// 全部规则对某个 Region 的评估（按规则声明顺序）
pub fn evaluate_all_rules(
    region: &Region,
    graph: &TopologyGraph,
    config: &PartitionConfig,
) -> Vec<RuleVerdict> {
    GrammarRule::all()
        .iter()
        .map(|rule| evaluate_rule(*rule, region, graph, config))
        .collect()
}

/// 不可求值规则的 verdict：恒不触发、置信度 `0.0`
fn unavailable_verdict(rule: GrammarRule, explanation: &str) -> RuleVerdict {
    RuleVerdict {
        rule,
        trigger: false,
        confidence: 0.0,
        explanation: explanation.to_string(),
    }
}

/// 局部签名：`(自身度数, 邻居度数的升序列表)`
type LocalSignature = (u32, Vec<u32>);

/// 一次规则命中后的拆分方案
struct SplitPlan {
    /// 命中的规则
    rule: GrammarRule,
    /// 子区域的节点分组（每组升序，组间按最小节点 id 升序）
    groups: Vec<Vec<NodeId>>,
}

/// 节点度数（取自拓扑图节点表）
fn node_degree(graph: &TopologyGraph, id: NodeId) -> u32 {
    graph.nodes.get(&id).map_or(0, |n| n.degree)
}

/// 邻接节点（升序）
fn neighbors_of(graph: &TopologyGraph, id: NodeId) -> Vec<NodeId> {
    graph
        .adjacency
        .get(&id)
        .map(|s| s.iter().copied().collect())
        .unwrap_or_default()
}

/// 节点位置
fn position_of(graph: &TopologyGraph, id: NodeId) -> Vec3 {
    graph
        .nodes
        .get(&id)
        .map_or_else(Vec3::zeros, |n| n.position)
}

/// 诱导子图（仅 `allowed` 成员之间的边）上的连通分量
///
/// 分量按其最小节点 id 升序排列，分量内节点升序排列。
fn components_within(graph: &TopologyGraph, allowed: &BTreeSet<NodeId>) -> Vec<Vec<NodeId>> {
    let mut visited: BTreeSet<NodeId> = BTreeSet::new();
    let mut components: Vec<Vec<NodeId>> = Vec::new();
    for &start in allowed {
        if visited.contains(&start) {
            continue;
        }
        let mut component: Vec<NodeId> = Vec::new();
        let mut queue: VecDeque<NodeId> = VecDeque::from([start]);
        while let Some(current) = queue.pop_front() {
            if !visited.insert(current) {
                continue;
            }
            component.push(current);
            for nb in neighbors_of(graph, current) {
                if allowed.contains(&nb) && !visited.contains(&nb) {
                    queue.push_back(nb);
                }
            }
        }
        component.sort_unstable();
        components.push(component);
    }
    components
}

/// 局部签名（自身度数 + 邻居度数升序列表）
fn local_signature(graph: &TopologyGraph, id: NodeId) -> LocalSignature {
    let mut neighbor_degrees: Vec<u32> = neighbors_of(graph, id)
        .iter()
        .map(|nb| node_degree(graph, *nb))
        .collect();
    neighbor_degrees.sort_unstable();
    (node_degree(graph, id), neighbor_degrees)
}

/// 割点分离度评分：(区域节点数 − 移除后最大连通分量) / (区域节点数 − 1)
fn separation_score(total: usize, largest_component: usize) -> f32 {
    if total <= 1 {
        return 0.0;
    }
    let separated = total.saturating_sub(largest_component);
    count_to_f32(separated) / count_to_f32(total - 1)
}

/// 瓶颈点集：区域内 `degree >= bottleneck_min_degree` 的节点
fn bottleneck_junctions(
    graph: &TopologyGraph,
    config: &PartitionConfig,
    members: &BTreeSet<NodeId>,
) -> BTreeSet<NodeId> {
    members
        .iter()
        .copied()
        .filter(|&v| node_degree(graph, v) >= config.bottleneck_min_degree)
        .collect()
}

/// 枢纽候选：移除后分裂出 ≥ 3 块的节点（取 id 最小者）
fn hub_candidate(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> Option<NodeId> {
    for &hub in members {
        let rest: BTreeSet<NodeId> = members.iter().copied().filter(|&v| v != hub).collect();
        if components_within(graph, &rest).len() >= 3 {
            return Some(hub);
        }
    }
    None
}

/// 重复类别：签名字典序最小的、成员数 ≥ 2 且不覆盖整区的类别
fn repeated_class(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> Option<Vec<NodeId>> {
    let mut classes: BTreeMap<LocalSignature, Vec<NodeId>> = BTreeMap::new();
    for &v in members {
        classes
            .entry(local_signature(graph, v))
            .or_default()
            .push(v);
    }
    classes
        .values()
        .find(|group| group.len() >= 2 && group.len() < members.len())
        .cloned()
}

/// 镜像对：节点 id 最小的那一对
fn first_mirror_pair(
    graph: &TopologyGraph,
    members: &BTreeSet<NodeId>,
) -> Option<(NodeId, NodeId)> {
    let centroid = centroid_of(graph, members);
    let tolerance = symmetry_tolerance(graph, members);
    for &v in members {
        let reflected = centroid * 2.0 - position_of(graph, v);
        for &w in members {
            if w <= v {
                continue;
            }
            if (position_of(graph, w) - reflected).norm() <= tolerance {
                return Some((v, w));
            }
        }
    }
    None
}

/// 存在镜像对应节点的节点集合
fn mirrored_nodes(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> BTreeSet<NodeId> {
    let centroid = centroid_of(graph, members);
    let tolerance = symmetry_tolerance(graph, members);
    let mut mirrored: BTreeSet<NodeId> = BTreeSet::new();
    for &v in members {
        let reflected = centroid * 2.0 - position_of(graph, v);
        for &w in members {
            if w == v {
                continue;
            }
            if (position_of(graph, w) - reflected).norm() <= tolerance {
                mirrored.insert(v);
                mirrored.insert(w);
            }
        }
    }
    mirrored
}

/// 节点集质心（位置算术平均）
fn centroid_of(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> Vec3 {
    if members.is_empty() {
        return Vec3::zeros();
    }
    let mut acc = Vec3::zeros();
    for &v in members {
        acc += position_of(graph, v);
    }
    acc / count_to_f32(members.len())
}

/// 镜像判定容差 = 0.01 × 包围盒对角线（退化为一点时为 0）
fn symmetry_tolerance(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> f32 {
    if members.is_empty() {
        return 0.0;
    }
    let (min, max) = bounding_box(graph, members);
    0.01 * (max - min).norm()
}

/// 节点集的轴对齐包围盒
fn bounding_box(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> (Vec3, Vec3) {
    let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
    let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for &v in members {
        let p = position_of(graph, v);
        min.x = min.x.min(p.x);
        min.y = min.y.min(p.y);
        min.z = min.z.min(p.z);
        max.x = max.x.max(p.x);
        max.y = max.y.max(p.y);
        max.z = max.z.max(p.z);
    }
    (min, max)
}

/// `Bottleneck` 规则评估
fn evaluate_bottleneck(
    graph: &TopologyGraph,
    config: &PartitionConfig,
    members: &BTreeSet<NodeId>,
) -> RuleVerdict {
    let junctions = bottleneck_junctions(graph, config, members);
    if junctions.is_empty() {
        return RuleVerdict {
            rule: GrammarRule::Bottleneck,
            trigger: false,
            confidence: 0.0,
            explanation: format!(
                "bottleneck_score={:.3}; no junction node (degree >= {})",
                0.0, config.bottleneck_min_degree
            ),
        };
    }
    let rest: BTreeSet<NodeId> = members.difference(&junctions).copied().collect();
    let components = components_within(graph, &rest);
    let largest = components.iter().map(Vec::len).max().unwrap_or(0);
    let score = separation_score(members.len(), largest);
    // 退化护栏：几乎每个节点都是高分叉点时，按分叉点切分只会得到碎片
    let max_junctions = std::cmp::max(1, members.len() / 4);
    let guard_ok = junctions.len() <= max_junctions;
    let structure_ok = components.len() >= 2;
    let trigger = guard_ok && structure_ok && score > JUNCTION_TRIGGER_FLOOR;
    let reason = if !guard_ok {
        "rejected: junction set exceeds the |S|/4 guard (degenerate split)"
    } else if !structure_ok {
        "rejected: removing junctions leaves fewer than 2 components"
    } else if !trigger {
        "rejected: separation score below trigger floor"
    } else {
        "triggered"
    };
    RuleVerdict {
        rule: GrammarRule::Bottleneck,
        trigger,
        confidence: if trigger { score } else { 0.0 },
        explanation: format!(
            "bottleneck_score={score:.3}; junction_nodes={}/{}; components_after_removal={}; {reason}",
            junctions.len(),
            members.len(),
            components.len()
        ),
    }
}

/// `Hub` 规则评估
fn evaluate_hub(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> RuleVerdict {
    let Some(hub) = hub_candidate(graph, members) else {
        return RuleVerdict {
            rule: GrammarRule::Hub,
            trigger: false,
            confidence: 0.0,
            explanation: "hub_score=0.000; no node splits the region into 3 or more parts"
                .to_string(),
        };
    };
    let rest: BTreeSet<NodeId> = members.iter().copied().filter(|&v| v != hub).collect();
    let components = components_within(graph, &rest);
    let largest = components.iter().map(Vec::len).max().unwrap_or(0);
    let score = separation_score(members.len(), largest);
    let trigger = score > JUNCTION_TRIGGER_FLOOR;
    RuleVerdict {
        rule: GrammarRule::Hub,
        trigger,
        confidence: if trigger { score } else { 0.0 },
        explanation: format!(
            "hub_score={score:.3}; hub_node={hub}; components_after_removal={}; {}",
            components.len(),
            if trigger {
                "triggered"
            } else {
                "rejected: score below trigger floor"
            }
        ),
    }
}

/// `Repetition` 规则评估
fn evaluate_repetition(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> RuleVerdict {
    let Some(group) = repeated_class(graph, members) else {
        return RuleVerdict {
            rule: GrammarRule::Repetition,
            trigger: false,
            confidence: 0.0,
            explanation: "repetition_score=0.000; no repeated local signature group".to_string(),
        };
    };
    let score = count_to_f32(group.len()) / count_to_f32(members.len());
    RuleVerdict {
        rule: GrammarRule::Repetition,
        trigger: true,
        confidence: score,
        explanation: format!(
            "repetition_score={score:.3}; repeated_nodes={}/{}; triggered",
            group.len(),
            members.len()
        ),
    }
}

/// `Symmetry` 规则评估
fn evaluate_symmetry(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> RuleVerdict {
    if members.is_empty() {
        return RuleVerdict {
            rule: GrammarRule::Symmetry,
            trigger: false,
            confidence: 0.0,
            explanation: "symmetry_score=0.000; empty region".to_string(),
        };
    }
    let mirrored = mirrored_nodes(graph, members);
    let score = count_to_f32(mirrored.len()) / count_to_f32(members.len());
    let has_pair = first_mirror_pair(graph, members).is_some();
    let trigger = score > SYMMETRY_TRIGGER_FLOOR && has_pair;
    RuleVerdict {
        rule: GrammarRule::Symmetry,
        trigger,
        confidence: if trigger { score } else { 0.0 },
        explanation: format!(
            "symmetry_score={score:.3}; mirrored_nodes={}/{}; {}",
            mirrored.len(),
            members.len(),
            if trigger {
                "triggered"
            } else {
                "rejected: score below trigger floor or no mirror pair"
            }
        ),
    }
}

/// `Chain` 规则评估
fn evaluate_chain(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> RuleVerdict {
    if members.is_empty() {
        return RuleVerdict {
            rule: GrammarRule::Chain,
            trigger: false,
            confidence: 0.0,
            explanation: "chain_score=0.000; empty region".to_string(),
        };
    }
    let chain_nodes = members
        .iter()
        .filter(|&&v| node_degree(graph, v) <= 2)
        .count();
    let score = count_to_f32(chain_nodes) / count_to_f32(members.len());
    let trigger = chain_nodes == members.len();
    RuleVerdict {
        rule: GrammarRule::Chain,
        trigger,
        confidence: if trigger { score } else { 0.0 },
        explanation: format!(
            "chain_score={score:.3}; nodes_with_degree_le_2={chain_nodes}/{}; {}",
            members.len(),
            if trigger {
                "triggered (terminal limb shape, weight 0)"
            } else {
                "rejected: region is not a pure chain"
            }
        ),
    }
}

/// 构造拆分计划：分组内升序、组间按最小节点 id 升序；子区域数 `< 2` 视为退化切分
fn make_plan(rule: GrammarRule, mut groups: Vec<Vec<NodeId>>) -> Option<SplitPlan> {
    for group in &mut groups {
        group.sort_unstable();
    }
    groups.retain(|g| !g.is_empty());
    groups.sort_by_key(|g| g[0]);
    if groups.len() < 2 {
        return None;
    }
    Some(SplitPlan { rule, groups })
}

/// `Bottleneck` 规则的拆分方案
fn bottleneck_plan(
    graph: &TopologyGraph,
    config: &PartitionConfig,
    members: &BTreeSet<NodeId>,
) -> Option<SplitPlan> {
    let junctions = bottleneck_junctions(graph, config, members);
    if junctions.is_empty() {
        return None;
    }
    let rest: BTreeSet<NodeId> = members.difference(&junctions).copied().collect();
    let components = components_within(graph, &rest);
    if components.len() < 2 {
        return None;
    }
    let mut groups: Vec<Vec<NodeId>> = junctions.iter().map(|&v| vec![v]).collect();
    groups.extend(components);
    make_plan(GrammarRule::Bottleneck, groups)
}

/// `Hub` 规则的拆分方案
fn hub_plan(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> Option<SplitPlan> {
    let hub = hub_candidate(graph, members)?;
    let rest: BTreeSet<NodeId> = members.iter().copied().filter(|&v| v != hub).collect();
    let components = components_within(graph, &rest);
    if components.is_empty() {
        return None;
    }
    let mut groups: Vec<Vec<NodeId>> = vec![vec![hub]];
    groups.extend(components);
    make_plan(GrammarRule::Hub, groups)
}

/// `Repetition` 规则的拆分方案
fn repetition_plan(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> Option<SplitPlan> {
    let group = repeated_class(graph, members)?;
    let group_set: BTreeSet<NodeId> = group.iter().copied().collect();
    let rest: BTreeSet<NodeId> = members.difference(&group_set).copied().collect();
    let components = components_within(graph, &rest);
    if components.is_empty() {
        return None;
    }
    let mut groups: Vec<Vec<NodeId>> = vec![group];
    groups.extend(components);
    make_plan(GrammarRule::Repetition, groups)
}

/// `Symmetry` 规则的拆分方案
fn symmetry_plan(graph: &TopologyGraph, members: &BTreeSet<NodeId>) -> Option<SplitPlan> {
    let (v, w) = first_mirror_pair(graph, members)?;
    let rest: BTreeSet<NodeId> = members
        .iter()
        .copied()
        .filter(|&x| x != v && x != w)
        .collect();
    let components = components_within(graph, &rest);
    if components.is_empty() {
        return None;
    }
    let mut groups: Vec<Vec<NodeId>> = vec![vec![v, w]];
    groups.extend(components);
    make_plan(GrammarRule::Symmetry, groups)
}

/// 拆分方案的选取顺序（与"是否继续拆分"的加权判定解耦）
const PLAN_RULES: [GrammarRule; 4] = [
    GrammarRule::Bottleneck,
    GrammarRule::Hub,
    GrammarRule::Repetition,
    GrammarRule::Symmetry,
];

/// 拆分器（持有拆分过程中的全部可变状态）
struct Partitioner<'a> {
    /// 输入拓扑图
    graph: &'a TopologyGraph,
    /// 拆分参数
    config: &'a PartitionConfig,
    /// 区域表
    regions: BTreeMap<u64, Region>,
    /// 已触发的规则
    applied_rules: Vec<GrammarRule>,
    /// 下一个区域 ID
    next_region_id: u64,
    /// 待处理区域队列（FIFO）
    queue: VecDeque<u64>,
}

impl<'a> Partitioner<'a> {
    /// 新建拆分器并建立根区域（覆盖全部节点）
    fn new(graph: &'a TopologyGraph, config: &'a PartitionConfig) -> Self {
        let root_nodes: Vec<NodeId> = graph.nodes.keys().copied().collect();
        let mut regions: BTreeMap<u64, Region> = BTreeMap::new();
        regions.insert(
            0,
            Region {
                id: 0,
                parent: None,
                children: Vec::new(),
                node_ids: root_nodes,
                depth: 0,
                role: Some(PartRole::Trunk),
                triggering_rules: Vec::new(),
                decision: SplitDecision::Terminate,
            },
        );
        Self {
            graph,
            config,
            regions,
            applied_rules: Vec::new(),
            next_region_id: 1,
            queue: VecDeque::from([0]),
        }
    }

    /// 跑完整个自顶向下拆分流程
    fn run(mut self) -> StructuralPartGraph {
        while let Some(region_id) = self.queue.pop_front() {
            self.evaluate_region(region_id);
        }
        StructuralPartGraph {
            regions: self.regions,
            roots: vec![0],
            applied_rules: self.applied_rules,
        }
    }

    /// 求值单个区域
    fn evaluate_region(&mut self, region_id: u64) {
        let Some((members, depth)) = self.region_members(region_id) else {
            return;
        };
        let verdicts = self.evaluate_members(&members);
        let weighted = should_decompose_further(&verdicts, self.config);
        // 尺寸 / 深度约束优先于加权判定；无可用拆分方案时也不产出退化拆分
        let plan = if weighted == SplitDecision::ContinueDecompose
            && members.len() >= self.config.min_region_size
            && depth < self.config.max_depth
        {
            self.select_plan(&verdicts, &members)
        } else {
            None
        };
        let decision = if plan.is_some() {
            SplitDecision::ContinueDecompose
        } else {
            SplitDecision::Terminate
        };
        let references = rule_references(&verdicts);
        if let Some(region) = self.regions.get_mut(&region_id) {
            region.triggering_rules = references;
            region.decision = decision;
            if decision == SplitDecision::Terminate && region.id != 0 {
                region.role = Some(PartRole::Appendage);
            }
        }
        for verdict in verdicts.iter().filter(|v| v.trigger) {
            self.record_rule(verdict.rule);
        }
        if let Some(plan) = plan {
            self.apply_split(region_id, plan);
        }
    }

    /// 区域成员集合与深度
    fn region_members(&self, region_id: u64) -> Option<(BTreeSet<NodeId>, usize)> {
        let region = self.regions.get(&region_id)?;
        Some((region.node_ids.iter().copied().collect(), region.depth))
    }

    /// 对一组节点求值全部规则
    fn evaluate_members(&self, members: &BTreeSet<NodeId>) -> Vec<RuleVerdict> {
        let region = Region {
            id: 0,
            parent: None,
            children: Vec::new(),
            node_ids: members.iter().copied().collect(),
            depth: 0,
            role: None,
            triggering_rules: Vec::new(),
            decision: SplitDecision::Terminate,
        };
        evaluate_all_rules(&region, self.graph, self.config)
    }

    /// 按固定优先级选取拆分方案
    fn select_plan(
        &self,
        verdicts: &[RuleVerdict],
        members: &BTreeSet<NodeId>,
    ) -> Option<SplitPlan> {
        for rule in PLAN_RULES {
            if !verdicts.iter().any(|v| v.rule == rule && v.trigger) {
                continue;
            }
            let plan = match rule {
                GrammarRule::Bottleneck => bottleneck_plan(self.graph, self.config, members),
                GrammarRule::Hub => hub_plan(self.graph, members),
                GrammarRule::Repetition => repetition_plan(self.graph, members),
                GrammarRule::Symmetry => symmetry_plan(self.graph, members),
                _ => None,
            };
            if plan.is_some() {
                return plan;
            }
        }
        None
    }

    /// 应用一次拆分：生成子区域并把父区域标记为 `ContinueDecompose`
    fn apply_split(&mut self, parent_id: u64, plan: SplitPlan) {
        let parent_depth = self.regions.get(&parent_id).map_or(0, |r| r.depth);
        let child_depth = parent_depth + 1;
        let mut child_ids: Vec<u64> = Vec::with_capacity(plan.groups.len());
        for group in plan.groups {
            let child_id = self.next_region_id;
            self.next_region_id += 1;
            self.regions.insert(
                child_id,
                Region {
                    id: child_id,
                    parent: Some(parent_id),
                    children: Vec::new(),
                    node_ids: group,
                    depth: child_depth,
                    role: Some(PartRole::Appendage),
                    triggering_rules: Vec::new(),
                    decision: SplitDecision::Terminate,
                },
            );
            child_ids.push(child_id);
            self.queue.push_back(child_id);
        }
        if let Some(parent) = self.regions.get_mut(&parent_id) {
            parent.children = child_ids;
            parent.decision = SplitDecision::ContinueDecompose;
        }
    }

    /// 登记已触发规则（去重，保持首次出现顺序）
    fn record_rule(&mut self, rule: GrammarRule) {
        if !self.applied_rules.contains(&rule) {
            self.applied_rules.push(rule);
        }
    }
}

/// 规则引用：命中规则优先；无命中时保留一条 `trigger = false` 的引用（不允许空数组）
fn rule_references(verdicts: &[RuleVerdict]) -> Vec<RuleReference> {
    let triggered: Vec<RuleReference> = verdicts
        .iter()
        .filter(|v| v.trigger)
        .map(RuleReference::from)
        .collect();
    if !triggered.is_empty() {
        return triggered;
    }
    verdicts.iter().take(1).map(RuleReference::from).collect()
}

/// 模块实现状态标记
///
/// 业务实现落地时**必须**同步更新本常量与
/// [`test_module_partition_status_marker`] 中的期望值——两处不一致即测试失败。
pub(crate) const MODULE_STATUS: &str = "implemented: 层级化结构拆分已实装 (FUNC-003)";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Mesh, Triangle};
    use crate::topology::{build_topology_graph, GraphNode};
    use proptest::prelude::*;

    // ------------------------------------------------------------------
    // 网格辅助
    // ------------------------------------------------------------------

    /// 立方体网格
    fn cube_mesh() -> Mesh {
        let v = vec![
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
        Mesh::new(v, triangles).expect("cube mesh")
    }

    /// 管状网格：**沿长度多环**（内部环点全部为高分叉点）
    fn tube_mesh(length: f32, radius: f32, rings: usize, seg: usize) -> Mesh {
        let mut vertices = Vec::new();
        for r in 0..rings {
            let z = length * count_to_f32(r) / count_to_f32(rings - 1);
            for i in 0..seg {
                let a = std::f32::consts::TAU * count_to_f32(i) / count_to_f32(seg);
                vertices.push(Vec3::new(a.cos() * radius, a.sin() * radius, z));
            }
        }
        let mut triangles = Vec::new();
        for r in 0..(rings - 1) {
            for i in 0..seg {
                let j = (i + 1) % seg;
                let b0 = r * seg + i;
                let b1 = r * seg + j;
                let t0 = (r + 1) * seg + i;
                let t1 = (r + 1) * seg + j;
                triangles.push(Triangle::new(vertices[b0], vertices[b1], vertices[t1]));
                triangles.push(Triangle::new(vertices[b0], vertices[t1], vertices[t0]));
            }
        }
        Mesh::new(vertices, triangles).expect("tube mesh")
    }

    /// 手工构造拓扑图（节点位置 + 无向边）
    ///
    /// `build_topology_graph` 产出的图满足 `node.degree == 邻接表大小`，
    /// 本辅助函数保持同一约定，便于针对单条规则构造精确场景。
    fn manual_graph(positions: &[(NodeId, Vec3)], edges: &[(NodeId, NodeId)]) -> TopologyGraph {
        let mut nodes: BTreeMap<NodeId, GraphNode> = BTreeMap::new();
        let mut adjacency: BTreeMap<NodeId, BTreeSet<NodeId>> = BTreeMap::new();
        for (id, position) in positions {
            adjacency.insert(*id, BTreeSet::new());
            nodes.insert(
                *id,
                GraphNode {
                    id: *id,
                    position: *position,
                    degree: 0,
                    normal: None,
                    curvature: None,
                    crease_angle: None,
                },
            );
        }
        for (a, b) in edges {
            adjacency.entry(*a).or_default().insert(*b);
            adjacency.entry(*b).or_default().insert(*a);
        }
        for (id, nbs) in &adjacency {
            if let Some(node) = nodes.get_mut(id) {
                node.degree = u32::try_from(nbs.len()).unwrap_or(u32::MAX);
            }
        }
        TopologyGraph {
            nodes,
            edges: BTreeMap::new(),
            adjacency,
        }
    }

    /// 对称十字星：中心 1 个 + 4 个叶节点（中心度数 4）
    ///
    /// 同时满足 `Bottleneck` 与 `Symmetry` 的命中前提。
    fn symmetric_star_graph() -> TopologyGraph {
        manual_graph(
            &[
                (0, Vec3::new(0.0, 0.0, 0.0)),
                (1, Vec3::new(1.0, 0.0, 0.0)),
                (2, Vec3::new(-1.0, 0.0, 0.0)),
                (3, Vec3::new(0.0, 1.0, 0.0)),
                (4, Vec3::new(0.0, -1.0, 0.0)),
            ],
            &[(0, 1), (0, 2), (0, 3), (0, 4)],
        )
    }

    /// Y 形：中心度数 3，三条臂各 2 个节点
    ///
    /// 中心度数 < 4 ⇒ `Bottleneck` 不命中；移除中心分裂出 3 块 ⇒ `Hub` 命中。
    fn y_graph() -> TopologyGraph {
        manual_graph(
            &[
                (0, Vec3::new(0.0, 0.0, 0.0)),
                (1, Vec3::new(1.0, 0.0, 0.0)),
                (2, Vec3::new(2.0, 0.0, 0.0)),
                (3, Vec3::new(0.0, 1.0, 0.0)),
                (4, Vec3::new(0.0, 2.0, 0.0)),
                (5, Vec3::new(-1.0, 0.0, 0.0)),
                (6, Vec3::new(-2.0, 0.0, 0.0)),
            ],
            &[(0, 1), (1, 2), (0, 3), (3, 4), (0, 5), (5, 6)],
        )
    }

    /// 4 节点链（路径 0-1-2-3）
    fn path_graph() -> TopologyGraph {
        manual_graph(
            &[
                (0, Vec3::new(0.0, 0.0, 0.0)),
                (1, Vec3::new(1.0, 0.0, 0.0)),
                (2, Vec3::new(2.0, 0.0, 0.0)),
                (3, Vec3::new(3.0, 0.0, 0.0)),
            ],
            &[(0, 1), (1, 2), (2, 3)],
        )
    }

    /// 4 节点菱形环（0-1-2-3-0）
    ///
    /// 全体节点同签名（覆盖整区 ⇒ `Repetition` 退化）且无割点 ⇒ `Symmetry` 命中。
    fn diamond_graph() -> TopologyGraph {
        manual_graph(
            &[
                (0, Vec3::new(-1.0, -1.0, 0.0)),
                (1, Vec3::new(-1.0, 1.0, 0.0)),
                (2, Vec3::new(1.0, 1.0, 0.0)),
                (3, Vec3::new(1.0, -1.0, 0.0)),
            ],
            &[(0, 1), (1, 2), (2, 3), (3, 0)],
        )
    }

    /// 三角形 + 一段短链（两个连通分量）
    ///
    /// 三角形块（全体度数 2、整区同签名、无镜像对）⇒ `Chain` 命中。
    fn triangle_plus_link_graph() -> TopologyGraph {
        manual_graph(
            &[
                (0, Vec3::new(0.0, 0.0, 0.0)),
                (1, Vec3::new(1.0, 0.0, 0.0)),
                (2, Vec3::new(0.0, 1.0, 0.0)),
                (3, Vec3::new(-2.0, 0.0, 0.0)),
                (4, Vec3::new(-1.0, 0.0, 0.0)),
            ],
            &[(0, 1), (1, 2), (2, 0), (3, 4)],
        )
    }

    // ------------------------------------------------------------------
    // 辅助断言
    // ------------------------------------------------------------------

    /// 叶子区域（无子区域的终止区域）
    fn leaf_regions(part: &StructuralPartGraph) -> Vec<&Region> {
        part.regions
            .values()
            .filter(|r| r.children.is_empty())
            .collect()
    }

    /// 叶子区域覆盖的节点（升序）
    fn leaf_node_ids(part: &StructuralPartGraph) -> Vec<NodeId> {
        let mut ids: Vec<NodeId> = leaf_regions(part)
            .iter()
            .flat_map(|r| r.node_ids.iter().copied())
            .collect();
        ids.sort_unstable();
        ids
    }

    /// 构造一条 verdict（测试用）
    fn verdict(rule: GrammarRule, trigger: bool, confidence: f32) -> RuleVerdict {
        RuleVerdict {
            rule,
            trigger,
            confidence,
            explanation: format!("{}={confidence:.3}", rule.id().to_lowercase()),
        }
    }

    // ------------------------------------------------------------------
    // 测试
    // ------------------------------------------------------------------

    /// 守卫测试：本模块**已实装**，状态标记必须自称 implemented。
    #[test]
    fn test_module_partition_status_marker() {
        assert!(
            crate::partition::MODULE_STATUS.starts_with("implemented: "),
            "已实装模块必须自称 implemented: got {:?}",
            crate::partition::MODULE_STATUS
        );
    }

    /// `PartitionConfig::default()` 的默认值必须固定（编排层按此绑定）。
    #[test]
    fn test_partition_config_defaults() {
        let config = PartitionConfig::default();
        assert_eq!(config.min_region_size, 3);
        assert_eq!(config.max_depth, 3);
        assert_eq!(config.bottleneck_min_degree, 4);
        assert!((config.threshold_continue - 0.5).abs() < f32::EPSILON);
        assert_eq!(
            config.rule_weights.get(&GrammarRule::Bottleneck),
            Some(&1.0)
        );
        assert_eq!(config.rule_weights.get(&GrammarRule::Hub), Some(&1.0));
        assert_eq!(config.rule_weights.get(&GrammarRule::Symmetry), Some(&0.8));
        assert_eq!(
            config.rule_weights.get(&GrammarRule::Repetition),
            Some(&0.6)
        );
        assert_eq!(config.rule_weights.get(&GrammarRule::Chain), Some(&0.0));
    }

    /// CASE-038：空输入安全返回（不 panic、不报错）。
    #[test]
    fn test_partition_empty_graph_returns_empty_part_graph() {
        let graph = TopologyGraph::default();
        let part = partition_graph(&graph, &PartitionConfig::default())
            .expect("empty input must not error");
        assert!(part.regions.is_empty(), "no region for an empty graph");
        assert!(part.roots.is_empty());
        assert!(part.applied_rules.is_empty());
    }

    /// 立方体：区域集合必须**恰好划分**全图节点（无重叠、无遗漏）。
    #[test]
    fn test_partition_cube_regions_exactly_cover_all_nodes() {
        let mesh = cube_mesh();
        let graph = build_topology_graph(&mesh, 1e-6).expect("graph");
        let part = partition_graph(&graph, &PartitionConfig::default()).expect("partition");

        assert!(!part.regions.is_empty(), "must produce at least one region");
        assert_eq!(part.roots, vec![0]);

        let root = &part.regions[&0];
        assert_eq!(root.parent, None);
        assert_eq!(root.depth, 0);
        assert_eq!(root.node_ids.len(), graph.node_count());

        // 叶子区域并集 == 全图节点（长度相等 ⇒ 既无重叠也无遗漏）
        let covered = leaf_node_ids(&part);
        let mut expected: Vec<NodeId> = graph.nodes.keys().copied().collect();
        expected.sort_unstable();
        assert_eq!(
            covered, expected,
            "leaf regions must partition the node set"
        );
    }

    /// 管状网格：必须真的拆出多个区域（而不是恒真断言）。
    #[test]
    fn test_partition_tube_yields_multiple_regions() {
        let mesh = tube_mesh(10.0, 0.5, 8, 24);
        let graph = build_topology_graph(&mesh, 1e-6).expect("graph");
        let part = partition_graph(&graph, &PartitionConfig::default()).expect("partition");

        assert!(
            part.regions.len() > 1,
            "tube must split into multiple regions, got {}",
            part.regions.len()
        );
        assert!(
            !part.applied_rules.is_empty(),
            "tube must trigger at least one grammar rule"
        );
        assert!(
            part.applied_rules.contains(&GrammarRule::Repetition),
            "tube rings share identical local signatures => Repetition must fire, got {:?}",
            part.applied_rules
        );
        assert_eq!(part.regions[&0].decision, SplitDecision::ContinueDecompose);
    }

    /// `min_region_size` 生效：不存在"节点数不足却仍被拆分"的区域。
    #[test]
    fn test_partition_respects_min_region_size() {
        let config = PartitionConfig::default();
        let cube = build_topology_graph(&cube_mesh(), 1e-6).expect("cube graph");
        let tube = build_topology_graph(&tube_mesh(10.0, 0.5, 8, 24), 1e-6).expect("tube graph");

        for graph in [&cube, &tube] {
            let part = partition_graph(graph, &config).expect("partition");
            for region in part.regions.values() {
                if region.node_ids.len() < config.min_region_size {
                    assert_eq!(
                        region.decision,
                        SplitDecision::Terminate,
                        "undersized region {} must terminate",
                        region.id
                    );
                }
            }
        }
    }

    /// `max_depth` 生效：不存在深度超限的区域。
    #[test]
    fn test_partition_respects_max_depth() {
        let config = PartitionConfig::default();
        let graph = build_topology_graph(&tube_mesh(10.0, 0.5, 8, 24), 1e-6).expect("graph");
        let part = partition_graph(&graph, &config).expect("partition");

        for region in part.regions.values() {
            assert!(
                region.depth <= config.max_depth,
                "region {} exceeds max_depth: {} > {}",
                region.id,
                region.depth,
                config.max_depth
            );
        }
        // 必须真的用到深度上限（否则该断言是空断言）
        assert!(
            part.regions.values().any(|r| r.depth == config.max_depth),
            "tube must reach max_depth, got depths {:?}",
            part.regions.values().map(|r| r.depth).collect::<Vec<_>>()
        );
    }

    /// 层级不变量：`ContinueDecompose` 必有 ≥ 2 子区域；父子关系与深度自洽；无环。
    #[test]
    fn test_partition_hierarchy_invariants() {
        let config = PartitionConfig::default();
        let graph = build_topology_graph(&tube_mesh(10.0, 0.5, 8, 24), 1e-6).expect("graph");
        let part = partition_graph(&graph, &config).expect("partition");

        for region in part.regions.values() {
            if region.decision == SplitDecision::ContinueDecompose {
                assert!(
                    region.children.len() >= 2,
                    "decomposed region {} must have >= 2 children, got {}",
                    region.id,
                    region.children.len()
                );
            }
            for &child_id in &region.children {
                let child = part.regions.get(&child_id).expect("child region exists");
                assert_eq!(child.parent, Some(region.id));
                assert_eq!(child.depth, region.depth + 1);
            }
        }

        // 无环：沿 parent 链必然终止于根
        for region in part.regions.values() {
            let mut cursor = Some(region.id);
            let mut steps = 0usize;
            while let Some(id) = cursor {
                assert!(steps <= part.regions.len(), "cycle detected at region {id}");
                cursor = part.regions.get(&id).and_then(|r| r.parent);
                steps += 1;
            }
        }
        // 根唯一
        assert_eq!(part.roots.len(), 1);
        assert_eq!(
            part.regions.values().filter(|r| r.parent.is_none()).count(),
            1
        );
    }

    /// 每层的子区域必须**恰好划分**父区域的节点集合。
    #[test]
    fn test_partition_children_partition_parent_nodes() {
        let config = PartitionConfig::default();
        let graph = build_topology_graph(&tube_mesh(10.0, 0.5, 8, 24), 1e-6).expect("graph");
        let part = partition_graph(&graph, &config).expect("partition");

        for region in part.regions.values() {
            if region.children.is_empty() {
                continue;
            }
            let mut child_nodes: Vec<NodeId> = region
                .children
                .iter()
                .flat_map(|c| part.regions[c].node_ids.iter().copied())
                .collect();
            child_nodes.sort_unstable();
            let mut parent_nodes = region.node_ids.clone();
            parent_nodes.sort_unstable();
            assert_eq!(
                child_nodes, parent_nodes,
                "children of region {} must partition its nodes exactly",
                region.id
            );
        }
    }

    /// 确定性：同一输入连续两次调用结果完全相等。
    #[test]
    fn test_partition_is_deterministic() {
        let config = PartitionConfig::default();
        let graph = build_topology_graph(&tube_mesh(10.0, 0.5, 8, 24), 1e-6).expect("graph");

        let first = partition_graph(&graph, &config).expect("first");
        let second = partition_graph(&graph, &config).expect("second");
        assert_eq!(first, second, "partition must be deterministic");
    }

    /// 角色约定：根区域为 `Trunk`；`Chain` 命中的**非根**区域为 `Appendage`。
    #[test]
    fn test_partition_role_conventions() {
        let config = PartitionConfig::default();
        let graph = y_graph();
        let part = partition_graph(&graph, &config).expect("partition");

        assert_eq!(part.regions[&0].role, Some(PartRole::Trunk));

        // Y 形的每条臂（2 个节点、度数 ≤ 2）是一个非根链状区域
        let chain_region = part
            .regions
            .values()
            .find(|r| {
                r.id != 0
                    && r.triggering_rules
                        .iter()
                        .any(|t| t.rule == GrammarRule::Chain)
            })
            .expect("a non-root Chain region must exist");
        assert_eq!(chain_region.role, Some(PartRole::Appendage));
        assert_eq!(chain_region.decision, SplitDecision::Terminate);
    }

    /// 整区皆为链（所有节点度数 ≤ 2）⇒ 该区域终止（链即末端形态）。
    #[test]
    fn test_chain_region_terminates_when_whole_region_is_a_chain() {
        let config = PartitionConfig::default();
        let graph = triangle_plus_link_graph();
        let part = partition_graph(&graph, &config).expect("partition");

        let root = &part.regions[&0];
        assert_eq!(
            root.decision,
            SplitDecision::Terminate,
            "a pure chain region must not be decomposed"
        );
        assert!(
            root.triggering_rules
                .iter()
                .any(|t| t.rule == GrammarRule::Chain),
            "the Chain verdict must be recorded: {:?}",
            root.triggering_rules
        );
        assert_eq!(
            root.role,
            Some(PartRole::Trunk),
            "the root role convention wins over the Chain convention"
        );
        for &node in &root.node_ids {
            assert!(node_degree(&graph, node) <= 2);
        }
    }

    /// CASE-039：每个区域节点都必须携带**非空**的触发规则引用。
    #[test]
    fn test_partition_every_region_carries_rule_references() {
        let config = PartitionConfig::default();
        let cube = build_topology_graph(&cube_mesh(), 1e-6).expect("cube graph");
        let tube = build_topology_graph(&tube_mesh(10.0, 0.5, 8, 24), 1e-6).expect("tube graph");
        let star = symmetric_star_graph();

        for graph in [&cube, &tube, &star] {
            let part = partition_graph(graph, &config).expect("partition");
            for region in part.regions.values() {
                assert!(
                    !region.triggering_rules.is_empty(),
                    "region {} must carry a non-empty rule reference list",
                    region.id
                );
                for reference in &region.triggering_rules {
                    assert!(!reference.explanation.is_empty());
                    assert!(reference.confidence >= 0.0);
                }
            }
        }
    }

    /// CASE-032：无运动数据 ⇒ `MotionIndependence` 不触发、置信度 0、说明为 `no motion evidence`。
    #[test]
    fn test_case_032_motion_rule_is_not_triggered_without_motion_data() {
        let config = PartitionConfig::default();
        let graph = symmetric_star_graph();
        let region = Region {
            id: 0,
            parent: None,
            children: Vec::new(),
            node_ids: graph.nodes.keys().copied().collect(),
            depth: 0,
            role: Some(PartRole::Trunk),
            triggering_rules: Vec::new(),
            decision: SplitDecision::Terminate,
        };

        let verdict = evaluate_rule(GrammarRule::MotionIndependence, &region, &graph, &config);
        assert!(!verdict.trigger, "no motion evidence must not trigger");
        assert!(verdict.confidence.abs() < f32::EPSILON);
        assert_eq!(verdict.explanation, "no motion evidence");

        // 不可求值规则绝不进入 applied_rules
        let part = partition_graph(&graph, &config).expect("partition");
        for rule in [
            GrammarRule::MotionIndependence,
            GrammarRule::DeformationContinuity,
            GrammarRule::PhysicsOverride,
        ] {
            assert!(!rule.is_evaluable_without_physics());
            assert!(!part.applied_rules.contains(&rule));
            for region in part.regions.values() {
                assert!(
                    !region.triggering_rules.iter().any(|t| t.rule == rule),
                    "{} must never be referenced as triggered",
                    rule.id()
                );
            }
        }
    }

    /// CASE-031：`Bottleneck` 命中 ⇒ `trigger = true`、`confidence > 0.5`、说明含 `bottleneck_score=<值>`。
    #[test]
    fn test_case_031_bottleneck_rule_triggers_with_score_explanation() {
        let config = PartitionConfig::default();
        let graph = symmetric_star_graph();
        let region = Region {
            id: 0,
            parent: None,
            children: Vec::new(),
            node_ids: graph.nodes.keys().copied().collect(),
            depth: 0,
            role: Some(PartRole::Trunk),
            triggering_rules: Vec::new(),
            decision: SplitDecision::Terminate,
        };

        let verdict = evaluate_rule(GrammarRule::Bottleneck, &region, &graph, &config);
        assert!(verdict.trigger, "bottleneck must trigger: {verdict:?}");
        assert!(
            verdict.confidence > 0.5,
            "confidence must exceed 0.5: {}",
            verdict.confidence
        );
        assert!(
            verdict.explanation.contains("bottleneck_score="),
            "explanation must carry the key=value score: {}",
            verdict.explanation
        );
    }

    /// CASE-033：`Symmetry` 命中 ⇒ `trigger = true`、`confidence > 0.7`、说明含 `symmetry_score`。
    #[test]
    fn test_case_033_symmetry_rule_triggers_with_score_explanation() {
        let config = PartitionConfig::default();
        let graph = build_topology_graph(&cube_mesh(), 1e-6).expect("graph");
        let region = Region {
            id: 0,
            parent: None,
            children: Vec::new(),
            node_ids: graph.nodes.keys().copied().collect(),
            depth: 0,
            role: Some(PartRole::Trunk),
            triggering_rules: Vec::new(),
            decision: SplitDecision::Terminate,
        };

        let verdict = evaluate_rule(GrammarRule::Symmetry, &region, &graph, &config);
        assert!(verdict.trigger, "symmetry must trigger: {verdict:?}");
        assert!(
            verdict.confidence > 0.7,
            "confidence must exceed 0.7: {}",
            verdict.confidence
        );
        assert!(
            verdict.explanation.contains("symmetry_score"),
            "explanation must carry the symmetry score: {}",
            verdict.explanation
        );
    }

    /// CASE-035：多规则加权求和 —— `conf=[0.4, 0.3, 0.5]`、`weight=[1, 2, 1]`
    /// ⇒ 加权 = 0.4 + 0.6 + 0.5 = 1.5，归一化后 0.375 > 阈值 ⇒ `ContinueDecompose`。
    #[test]
    fn test_case_035_weighted_sum_uses_normalized_confidence() {
        let verdicts = vec![
            verdict(GrammarRule::Bottleneck, true, 0.4),
            verdict(GrammarRule::Hub, true, 0.3),
            verdict(GrammarRule::Symmetry, true, 0.5),
        ];
        let weights = BTreeMap::from([
            (GrammarRule::Bottleneck, 1.0),
            (GrammarRule::Hub, 2.0),
            (GrammarRule::Symmetry, 1.0),
        ]);

        // 原始加权 = 0.4*1 + 0.3*2 + 0.5*1 = 1.5，归一化后 = 1.5 / 4 = 0.375
        let weighted = weighted_confidence(&verdicts, &weights);
        assert!(
            (weighted - 0.375).abs() < 1e-6,
            "normalized weighted confidence must be 0.375, got {weighted}"
        );

        let below_threshold = PartitionConfig {
            rule_weights: weights.clone(),
            threshold_continue: 0.3,
            ..PartitionConfig::default()
        };
        assert_eq!(
            should_decompose_further(&verdicts, &below_threshold),
            SplitDecision::ContinueDecompose,
            "0.375 > 0.3 must continue"
        );

        let above_threshold = PartitionConfig {
            rule_weights: weights.clone(),
            threshold_continue: 0.4,
            ..PartitionConfig::default()
        };
        assert_eq!(
            should_decompose_further(&verdicts, &above_threshold),
            SplitDecision::Terminate,
            "0.375 <= 0.4 must terminate"
        );
    }

    /// CASE-040：`THRESHOLD_CONTINUE` 可注入，且比较为**严格**大于（边界相等 ⇒ 终止）。
    #[test]
    fn test_case_040_threshold_continue_is_injectable_and_strict() {
        let config = PartitionConfig {
            threshold_continue: 0.7,
            ..PartitionConfig::default()
        };

        let below = vec![verdict(GrammarRule::Bottleneck, true, 0.65)];
        assert_eq!(
            should_decompose_further(&below, &config),
            SplitDecision::Terminate,
            "0.65 must terminate"
        );

        let equal = vec![verdict(GrammarRule::Bottleneck, true, 0.70)];
        assert_eq!(
            should_decompose_further(&equal, &config),
            SplitDecision::Terminate,
            "the boundary is compared strictly: 0.70 is not > 0.70"
        );

        let above = vec![verdict(GrammarRule::Bottleneck, true, 0.75)];
        assert_eq!(
            should_decompose_further(&above, &config),
            SplitDecision::ContinueDecompose,
            "0.75 must continue"
        );
    }

    /// CASE-034：全 empty verdicts ⇒ `Terminate`。
    #[test]
    fn test_case_034_no_triggered_rule_terminates() {
        let config = PartitionConfig::default();
        let verdicts = vec![
            verdict(GrammarRule::Bottleneck, false, 0.0),
            verdict(GrammarRule::Hub, false, 0.0),
            verdict(GrammarRule::Symmetry, false, 0.0),
        ];
        assert!(
            weighted_confidence(&verdicts, &config.rule_weights).abs() < f32::EPSILON,
            "no triggered rule => zero weighted confidence"
        );
        assert_eq!(
            should_decompose_further(&verdicts, &config),
            SplitDecision::Terminate
        );
    }

    /// 加权求和：权重全为 0 ⇒ 置信度 0.0（`Σ(weight) == 0` 口径）。
    #[test]
    fn test_weighted_confidence_is_zero_when_total_weight_is_zero() {
        let verdicts = vec![verdict(GrammarRule::Chain, true, 1.0)];
        let weights = BTreeMap::from([(GrammarRule::Chain, 0.0)]);
        assert!(weighted_confidence(&verdicts, &weights).abs() < f32::EPSILON);
        assert_eq!(
            should_decompose_further(&verdicts, &PartitionConfig::default()),
            SplitDecision::Terminate,
            "Chain has weight 0 => a chain region must not be decomposed"
        );
    }

    /// 退化切分被拒绝：区域内几乎每个节点都是高分叉点时，`Bottleneck` 不触发。
    ///
    /// 该测试专门证明 `|B| <= max(1, |S| / 4)` 这条护栏**有牙齿**。
    #[test]
    fn test_partition_rejects_degenerate_bottleneck_split() {
        let config = PartitionConfig::default();
        // 夹具改为**手工图**（K6）：6 个节点两两相连，每个节点度 5 ≥
        // `bottleneck_min_degree` ⇒ 瓶颈点集 B = 整个区域（S = 6），
        // 护栏 `|B| <= max(1, |S| / 4) = 1.5` 必然拒绝这次切分。
        //
        // 为什么不再用管状网格夹具：移植 dev 7d3011d 的**共面缝判定**后，
        // 管的**环向边**与其两侧三角形落在同一过轴竖直平面内 ⇒ 被判为三角化缝
        // ⇒ 结构度数只剩轴向的 2（度数口径已改为结构度数），"几乎每个节点都是
        // 高分叉点"的前提不再成立（实测 0/192）。网格夹具不再可靠，改用手工图
        // 精确构造前提，与被测规则（护栏）解耦。
        let positions: Vec<(NodeId, Vec3)> = (0..6u32)
            .map(|i| {
                (
                    i,
                    Vec3::new(
                        crate::numeric::u32_count_to_f32(i) * 0.37,
                        crate::numeric::u32_count_to_f32(i) * 0.23,
                        crate::numeric::u32_count_to_f32(i) * 0.11,
                    ),
                )
            })
            .collect();
        let mut edges: Vec<(NodeId, NodeId)> = Vec::new();
        for a in 0..6u32 {
            for b in (a + 1)..6u32 {
                edges.push((a, b));
            }
        }
        let graph = manual_graph(&positions, &edges);

        // 护栏前提成立：高分叉点数量远超 |S| / 4
        let high = graph
            .nodes
            .values()
            .filter(|n| n.degree >= config.bottleneck_min_degree)
            .count();
        assert!(
            high * 4 > graph.node_count(),
            "fixture must have nearly every node highly branched: {high}/{}",
            graph.node_count()
        );

        let part = partition_graph(&graph, &config).expect("partition");
        assert!(
            !part.applied_rules.contains(&GrammarRule::Bottleneck),
            "degenerate bottleneck split must be rejected, got {:?}",
            part.applied_rules
        );
    }

    /// `Hub` 规则评估：Y 形结构的枢纽分裂出 3 块。
    #[test]
    fn test_hub_rule_triggers_on_three_way_junction() {
        let config = PartitionConfig::default();
        let graph = y_graph();
        let region = Region {
            id: 0,
            parent: None,
            children: Vec::new(),
            node_ids: graph.nodes.keys().copied().collect(),
            depth: 0,
            role: Some(PartRole::Trunk),
            triggering_rules: Vec::new(),
            decision: SplitDecision::Terminate,
        };

        let verdict = evaluate_rule(GrammarRule::Hub, &region, &graph, &config);
        assert!(verdict.trigger, "hub must trigger: {verdict:?}");
        assert!(verdict.confidence > 0.5);
        assert!(verdict.explanation.contains("hub_score="));

        let part = partition_graph(&graph, &config).expect("partition");
        assert!(part.applied_rules.contains(&GrammarRule::Hub));
        assert_eq!(part.regions[&0].children.len(), 4, "expected hub + 3 arms");
    }

    /// `Repetition` 规则评估：同签名的端点被合并为同一子区域。
    #[test]
    fn test_repetition_rule_groups_identical_signatures() {
        let config = PartitionConfig::default();
        let graph = path_graph();
        let part = partition_graph(&graph, &config).expect("partition");
        let root = &part.regions[&0];

        assert!(part.applied_rules.contains(&GrammarRule::Repetition));
        assert_eq!(root.children.len(), 2);
        let mut endpoint_regions: Vec<u64> = Vec::new();
        for &child in &root.children {
            let child_region = &part.regions[&child];
            if child_region.node_ids.contains(&0) {
                endpoint_regions.push(child);
                assert!(
                    child_region.node_ids.contains(&3),
                    "endpoints sharing a signature must stay in one region"
                );
            }
        }
        assert_eq!(endpoint_regions.len(), 1);
    }

    /// `Symmetry` 规则评估：镜像对合并，其余按连通分量拆分。
    #[test]
    fn test_symmetry_rule_splits_mirror_pair() {
        let config = PartitionConfig::default();
        let graph = diamond_graph();
        let part = partition_graph(&graph, &config).expect("partition");
        let root = &part.regions[&0];

        assert!(part.applied_rules.contains(&GrammarRule::Symmetry));
        assert_eq!(
            root.children.len(),
            3,
            "expected mirror pair + 2 singletons"
        );
        let mut pair_region = None;
        for &child in &root.children {
            let child_region = &part.regions[&child];
            if child_region.node_ids.contains(&0) {
                pair_region = Some(child_region);
            }
        }
        let pair_region = pair_region.expect("mirror pair region");
        assert!(pair_region.node_ids.contains(&2), "0 and 2 are mirrors");
        assert_eq!(pair_region.node_ids.len(), 2);
    }

    /// `Chain` 规则评估：链状区域触发（但权重为 0，不驱动继续拆分）。
    #[test]
    fn test_chain_rule_triggers_on_pure_chain_region() {
        let config = PartitionConfig::default();
        let graph = y_graph();
        let part = partition_graph(&graph, &config).expect("partition");

        // Y 形的每条臂（2 个节点、度数 ≤ 2）是一个非根链状区域
        let chain_region = part
            .regions
            .values()
            .find(|r| {
                r.id != 0
                    && r.triggering_rules
                        .iter()
                        .any(|t| t.rule == GrammarRule::Chain)
            })
            .expect("non-root Chain region");
        assert_eq!(chain_region.decision, SplitDecision::Terminate);
        assert!(chain_region.children.is_empty(), "Chain must not split");
        assert_eq!(chain_region.role, Some(PartRole::Appendage));
        for &node in &chain_region.node_ids {
            assert!(node_degree(&graph, node) <= 2);
        }

        // 规则级判定：链状区域 ⇒ Chain 触发且评分写入 explanation
        let verdict = evaluate_rule(GrammarRule::Chain, chain_region, &graph, &config);
        assert!(verdict.trigger, "Chain must trigger: {verdict:?}");
        assert!(verdict.explanation.contains("chain_score="));
    }

    /// CASE-037：未知 / 异常输入（不连通、孤立节点）仍产出非空 PartGraph，不抛异常。
    #[test]
    fn test_case_037_odd_input_still_produces_a_part_graph() {
        let config = PartitionConfig::default();
        let graph = manual_graph(
            &[
                (0, Vec3::new(0.0, 0.0, 0.0)),
                (1, Vec3::new(5.0, 0.0, 0.0)),
                (2, Vec3::new(0.0, 7.0, 0.0)),
            ],
            &[(0, 1)],
        );
        let part = partition_graph(&graph, &config).expect("odd input must not error");
        assert!(!part.regions.is_empty(), "must still produce a part graph");
        assert_eq!(part.roots.len(), 1);
        let mut covered = leaf_node_ids(&part);
        covered.sort_unstable();
        assert_eq!(covered, vec![0, 1, 2]);
    }

    /// 规则元数据：id / description 必须齐备且自洽。
    #[test]
    fn test_partition_grammar_rule_metadata() {
        for rule in GrammarRule::all() {
            assert!(!rule.id().is_empty());
            assert!(!rule.description().is_empty());
        }
        assert_eq!(GrammarRule::Bottleneck.id(), "Bottleneck");
        assert_eq!(GrammarRule::PhysicsOverride.id(), "PhysicsOverride");
        assert_eq!(GrammarRule::all().len(), 8);
    }

    /// 规则引用可追溯：`RuleReference::id()` 可直接拼接到字符串。
    #[test]
    fn test_rule_reference_exposes_rule_id() {
        let reference = RuleReference {
            rule: GrammarRule::Bottleneck,
            confidence: 0.85,
            explanation: "bottleneck_score=0.850".to_string(),
        };
        assert_eq!(reference.id(), "Bottleneck");
        assert_eq!(reference.rule(), GrammarRule::Bottleneck);
        assert_eq!(reference.id().to_string(), "Bottleneck");
    }

    // CASE-036（属性）：随机拓扑图 ⇒ 层级树严格不变量（无环 / 根唯一 / 每节点有规则引用）。
    proptest! {
        #[test]
        fn prop_part_graph_keeps_strict_hierarchy_invariants(
            node_count in 1usize..20,
            raw_edges in prop::collection::vec((0u8..20, 0u8..20), 0..40),
        ) {
            let count = u32::try_from(node_count).unwrap_or(u32::MAX);
            let positions: Vec<(NodeId, Vec3)> = (0..count)
                .map(|i| {
                    let fi = crate::numeric::u32_count_to_f32(i);
                    (
                        i,
                        Vec3::new(fi * 0.5, fi % 3.0 * 0.25, fi % 5.0 * 0.1),
                    )
                })
                .collect();
            let edges: Vec<(NodeId, NodeId)> = raw_edges
                .iter()
                .map(|(a, b)| (u32::from(*a) % count, u32::from(*b) % count))
                .collect();
            let graph = manual_graph(&positions, &edges);
            let part = partition_graph(&graph, &PartitionConfig::default())
                .expect("random input must never error");

            // (1) 无环
            for region in part.regions.values() {
                let mut cursor = Some(region.id);
                let mut steps = 0usize;
                while let Some(id) = cursor {
                    prop_assert!(steps <= part.regions.len());
                    cursor = part.regions.get(&id).and_then(|r| r.parent);
                    steps += 1;
                }
            }
            // (2) 根唯一
            prop_assert_eq!(part.roots.len(), 1);
            prop_assert_eq!(part.roots[0], 0);
            prop_assert_eq!(
                part.regions.values().filter(|r| r.parent.is_none()).count(),
                1
            );
            // (3) 每节点有触发规则引用
            for region in part.regions.values() {
                prop_assert!(!region.triggering_rules.is_empty());
                if region.decision == SplitDecision::ContinueDecompose {
                    prop_assert!(region.children.len() >= 2);
                }
            }
        }
    }

    // 属性：加权判定与阈值严格边界一致（`weighted > threshold` ⇔ `ContinueDecompose`）。
    proptest! {
        #[test]
        fn prop_weighted_decision_matches_strict_threshold(
            confidence in 0.0f32..1.0,
            threshold in 0.0f32..1.0,
        ) {
            let verdicts = vec![verdict(GrammarRule::Bottleneck, true, confidence)];
            let config = PartitionConfig {
                threshold_continue: threshold,
                ..PartitionConfig::default()
            };
            let expected = if confidence > threshold {
                SplitDecision::ContinueDecompose
            } else {
                SplitDecision::Terminate
            };
            prop_assert_eq!(should_decompose_further(&verdicts, &config), expected);
        }
    }
}
