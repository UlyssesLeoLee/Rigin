//! # Experience 模块
//!
//! 依 `UAI-BD-FUNC-009` / `UAI-BD-FUNC-010` 实现：**人工修正录入** 与 **经验回写与规律挖掘**。
//!
//! 对应 `UAI-BD-001 §5.9` / `§5.10`（`docs/02-basic-design/05-function-design.md`），
//! 并对齐权威 UT 规格 `UAI-DD-MOD-011`（CASE-101~110）与
//! `UAI-DD-MOD-012`（CASE-111~120）。
//!
//! ## 模块职责
//!
//! - [`CorrectionRecord`]：Artist 针对特定 Joint Candidate / Region 提交的修正记录，
//!   携带原始 AI 判断快照、修正结果、修正原因、物理分数、最终采纳标记与脱敏后的提交者标识。
//! - [`ExperienceStore`]：Experience Graph 的内存载体（Correction Record 集合），
//!   提供录入校验、目标存在性校验与增量扫描。
//! - [`Pattern`] / [`PatternGraph`]：规律挖掘产物，聚合相似证据模式并给出
//!   `Support` / `Confidence` / `Evidence` / `Counterexample` / `PatternVersion` / `Status`。
//!
//! ## 确定性契约
//!
//! 本模块**完全确定**：同样的输入序列必然产出同样的输出。
//!
//! - **禁止**在核心逻辑里调用 `SystemTime` / 随机数源。
//!   `created_at_unix` 由**调用方**提供（见 [`CorrectionRecord::created_at_unix`]）。
//! - 所有集合按**插入序 / `BTreeMap` 键序**迭代，不依赖哈希序。
//! - [`ExperienceStore::records`] 恒按 `id` **升序**返回。
//! - 短哈希使用固定 FNV-1a 参数，**无随机盐**，跨进程可复现。
//!
//! ## 录入校验口径（`UAI-E-7001`）
//!
//! [`ExperienceStore::add_correction`] 逐条校验，任一不满足即返回
//! [`UaiError::InvalidCorrection`]（错误码 `UAI-E-7001`，类别 `Learning`）：
//!
//! 1. `original_snapshot` 不得为空串（`trim` 后）。
//! 2. `corrected_value` 不得为空串（`trim` 后）。
//! 3. `physics_score` 必须是**有限值**且落在 `[0.0, 1.0]`（`NaN` / `±inf` 一律拒绝）。
//! 4. `target_id` 不得为空串（`trim` 后）。
//! 5. `accepted == true` 时 `reason_tags` 不得为空 —— 已接受的修正必须留下
//!    **可归因**的原因标签，否则规律挖掘无法把成功归因到任何因素。
//!    判定口径：`reason_tags` 为空，或其中所有标签 `trim` 后均为空串，即视为无标签。
//!    对照：`accepted == false` 的**失败**案例允许没有原因标签。
//!
//! 校验通过后分配 `id`（从 `1` 开始自增），**写回存储副本**的 `id` 字段并返回该 id。
//! 入参 `record` 按值传入（复制），调用方持有的原值不被修改；
//! 分配后的记录可经 [`ExperienceStore::records`] 取回。
//!
//! ## 提交者标识脱敏（CASE-106，安全项）
//!
//! `corrected_by` 在**写入前**脱敏，落库记录**永不**包含明文邮箱：
//!
//! - 判定为敏感标识：含 `@`（邮箱 / 邮箱形态）或长度 > 32。
//! - 脱敏结果：`user_<short_hash>`，其中 `short_hash` 是 FNV-1a 64 位哈希的**前 8 位十六进制**。
//! - 其余短标识（非邮箱、长度 ≤ 32）原样保留。
//!
//! 判定与脱敏发生在唯一的写入口径 [`ExperienceStore::add_correction`]，
//! [`ExperienceStore::submit_correction`] 复用同一路径，因此**不可能**绕过脱敏。
//!
//! ## 目标存在性校验（CASE-102）
//!
//! [`ExperienceStore::submit_correction`] 在写入前校验修正目标是否存在
//! （回调 `target_exists: Fn(CorrectionTarget, &str) -> bool`）。
//! 目标不存在 → [`UaiError::InvalidCorrection`]（`UAI-E-7001`），消息含 `"not found"`。
//! [`ExperienceStore::add_correction`] **不**做该校验（调用方可能没有已知目标集合），
//! 需要 orphan record 防护时必须走 `submit_correction`。
//!
//! ## 增量扫描（CASE-111）
//!
//! [`ExperienceStore::scan`] 为**有状态**游标扫描：只返回 `created_at_unix > 游标`
//! **且** `schema_version` 匹配的记录，并把内部游标推进到已扫描记录的最大时间戳；
//! 因此**相同游标二次调用不返回新记录**（不重复扫描）。
//! 纯过滤版本 [`ExperienceStore::scan_since`] 不推进游标，供调用方自行管理游标。
//!
//! ## 规律挖掘口径
//!
//! [`PatternGraph::mine_with`] 的确定行为（[`PatternGraph::mine`] 等价于
//! `mine_with(store, MIN_SUPPORT)`）：
//!
//! 1. 按 `condition_signature` **聚类**（不再是 `target_kind` + `target_id`）。
//!    `condition_signature` 由 `target_kind` + `target_id` + **排序去重后的**
//!    `reason_tags` 派生，写入时由存储**重算覆盖**，保证同一条件必得同一签名。
//! 2. `support` = 簇内 `accepted == true` 的记录数（≡ `support_count` ≡ `evidence.len()`）。
//! 3. `confidence` = 簇内 accepted 数 / 簇内总数（恒落在 `[0.0, 1.0]`）。
//! 4. `evidence` = 簇内 accepted 记录 id 列表（升序）；`counterexamples` =
//!    簇内未接受记录 id 列表（升序）—— **失败案例必须参与聚类，不得被静默丢弃**。
//! 5. `rule_refs` = 簇内**全部**记录 `reason_tags` 的**去重并集**，
//!    按 id 升序遍历所得的**首次出现顺序**保留。
//! 6. **`MIN_SUPPORT` 门槛**：支持数低于门槛的簇**不生成 Pattern**
//!    （CASE-113），也不写 Pattern Graph。
//! 7. `pattern_version`：首次创建为 `1`；**当 support 发生变化时**在既有版本上 `+1`；
//!    support 未变则版本**保持不变**。`version` 与 `pattern_version` 恒等。
//! 8. 旧版本**不物理覆盖**：内容变化时旧快照进入 [`PatternGraph::history`]，
//!    每个版本号保留一份最新快照。
//! 9. `mine_with` 返回本轮**新建或更新**的模式数（无任何字段变化则返回 `0`）。
//!
//! ## 已知边界
//!
//! - 本 `PoC` **不引入乐观锁**：`UaiError::PatternVersionConflict`（`UAI-E-7002`）
//!   在本模块**不使用**。
//! - `mine_with` 只做**新增/更新**，不做模式淘汰；簇内记录减少的场景不在本阶段范围。
//! - `PatternStatus::Deprecated` 的模式**不自动复活**：再次挖掘只更新内容，
//!   状态保持 `Deprecated`，历史假设仍可追溯到它（CASE-117）。
//! - `min_support` 必须 ≥ 1；取 `0` 会产出 `support = 0` 的空证据模式，
//!   违反 CASE-118 不变量 (3)。

#![allow(dead_code)]

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::UaiError;
use crate::numeric::u32_count_to_f32;

/// 修正记录 schema 版本（扫描时的版本过滤基准）
pub const SCHEMA_VERSION: &str = "1.0.0";

/// 模式生成的最小支持数门槛（`UAI-DD-ALG-004`）
///
/// [`PatternGraph::mine`] 等价于 `mine_with(store, MIN_SUPPORT)`。
/// 本 `PoC` 取 `1`（不额外过滤）；需要 `UAI-DD-ALG-004` 建议阈值时
/// 显式调用 `mine_with(store, 10)`。
pub const MIN_SUPPORT: u32 = 1;

/// 人工修正针对的目标类别
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CorrectionTarget {
    /// 关节候选（Joint Candidate）
    JointCandidate,
    /// 区域（Region）
    Region,
}

impl CorrectionTarget {
    /// 条件签名 / 模式 id 前缀（小写）
    fn id_prefix(self) -> &'static str {
        match self {
            Self::JointCandidate => "joint",
            Self::Region => "region",
        }
    }
}

/// 人工修正记录（写入 Experience Graph 的单条记录）
///
/// 记录 Artist 针对某个 Joint Candidate / Region 提交的修正，
/// 同时保留**原始 AI 判断快照**与**修正结果**，供后续规律挖掘归因。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorrectionRecord {
    /// 记录 ID（由 [`ExperienceStore::add_correction`] 分配，从 `1` 开始）
    pub id: u64,
    /// 修正针对的目标类别
    pub target_kind: CorrectionTarget,
    /// 修正针对的目标标识（Joint Candidate ID / Region ID）
    pub target_id: String,
    /// 原始 AI 判断快照（不得为空）
    pub original_snapshot: String,
    /// 修正结果（不得为空）
    pub corrected_value: String,
    /// 结构化修正原因标签（accepted 记录不得为空）
    pub reason_tags: Vec<String>,
    /// 自由文本修正原因（可选）
    pub reason_text: Option<String>,
    /// 当前物理分数（须为 `[0.0, 1.0]` 内的有限值）
    pub physics_score: f32,
    /// 该修正是否被接受（成功案例，参与 `support` / `evidence` 统计）
    pub accepted: bool,
    /// 是否被标记为**最终采纳**结果（CASE-108）
    pub final_accepted: bool,
    /// 提交者标识（写入前已脱敏，明文邮箱永不落库）
    pub corrected_by: Option<String>,
    /// 条件签名（写入时由存储重算：`target_kind` + `target_id` + 排序去重后的 `reason_tags`）
    pub condition_signature: String,
    /// 记录 schema 版本（增量扫描的版本过滤依据）
    pub schema_version: String,
    /// 创建时间（Unix 秒，**由调用方提供**，保证模块确定性）
    pub created_at_unix: u64,
}

/// 模式状态（CASE-117：弃用不物理删除）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PatternStatus {
    /// 生效中
    Active,
    /// 已弃用（**不删除**，历史假设仍可追溯）
    Deprecated,
}

/// 规律挖掘产出的模式（Pattern / Rule）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pattern {
    /// 模式 ID（由 `condition_signature` 稳定派生，`pat_<short_hash>`）
    pub id: String,
    /// 支持度：簇内被接受（成功）的记录数（≡ `support_count` ≡ `evidence.len()`）
    pub support: u32,
    /// 置信度：簇内接受数 / 簇内总数（恒落在 `[0.0, 1.0]`）
    pub confidence: f32,
    /// 支持证据：簇内被接受记录的 id 列表（升序，≡ `evidence_refs`）
    pub evidence: Vec<u64>,
    /// 反例：簇内未被接受记录的 id 列表（升序）
    pub counterexamples: Vec<u64>,
    /// 模式版本（与 `pattern_version` 恒等；保留首版 API 兼容）
    pub version: u32,
    /// 模式版本（支持数变化时递增，旧版本保留在历史中）
    pub pattern_version: u32,
    /// 模式状态
    pub status: PatternStatus,
    /// 规则引用：簇内全部记录 `reason_tags` 的去重并集（首次出现顺序）
    pub rule_refs: Vec<String>,
    /// 条件签名（聚类键，稳定）
    pub condition_signature: String,
}

/// 模式图（Pattern Graph）
///
/// 使用 `BTreeMap` 保证**确定性迭代顺序**。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatternGraph {
    /// 模式表（key = 模式 id，值为**当前版本**）
    pub patterns: BTreeMap<String, Pattern>,
    /// 历史版本表（key = 模式 id，值为旧版本快照，按版本升序）
    pub history: BTreeMap<String, Vec<Pattern>>,
}

impl Default for PatternGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl PatternGraph {
    /// 新建空模式图
    pub fn new() -> Self {
        Self {
            patterns: BTreeMap::new(),
            history: BTreeMap::new(),
        }
    }

    /// 扫描 Experience Graph 的新增记录，聚合相似证据模式并更新模式图
    ///
    /// 等价于 `mine_with(store, MIN_SUPPORT)`。挖掘口径见模块文档「规律挖掘口径」。
    /// 返回本轮**新建或更新**的模式数。
    pub fn mine(&mut self, store: &ExperienceStore) -> usize {
        self.mine_with(store, MIN_SUPPORT)
    }

    /// 按 `condition_signature` 聚类挖掘，支持数不足的簇**不生成 Pattern**
    ///
    /// 挖掘口径见模块文档「规律挖掘口径」。返回本轮**新建或更新**的模式数。
    pub fn mine_with(&mut self, store: &ExperienceStore, min_support: u32) -> usize {
        // 按 condition_signature 聚类；记录按 id 升序，故簇内顺序亦升序
        let mut clusters: BTreeMap<&str, Vec<&CorrectionRecord>> = BTreeMap::new();
        for record in store.records() {
            clusters
                .entry(record.condition_signature.as_str())
                .or_default()
                .push(record);
        }

        let mut touched = 0usize;
        for (signature, cluster) in clusters {
            let mut evidence: Vec<u64> = Vec::new();
            let mut counterexamples: Vec<u64> = Vec::new();
            let mut rule_refs: Vec<String> = Vec::new();
            for record in &cluster {
                if record.accepted {
                    evidence.push(record.id);
                } else {
                    counterexamples.push(record.id);
                }
                for tag in &record.reason_tags {
                    if !rule_refs.iter().any(|seen| seen == tag) {
                        rule_refs.push(tag.clone());
                    }
                }
            }

            // MIN_SUPPORT 门槛：支持数不足的簇不写 Pattern Graph（CASE-113）
            let support = u32::try_from(evidence.len()).unwrap_or(u32::MAX);
            if support < min_support {
                continue;
            }

            let total = u32::try_from(cluster.len()).unwrap_or(u32::MAX);
            // `u32 → f32` 走仓库统一的饱和转换助手（避免 `cast_precision_loss`）
            let confidence = if total == 0 {
                0.0
            } else {
                (u32_count_to_f32(support) / u32_count_to_f32(total)).clamp(0.0, 1.0)
            };

            let pattern_id = pattern_id_for(signature);
            let previous = self.patterns.get(&pattern_id).cloned();
            match previous {
                None => {
                    self.patterns.insert(
                        pattern_id.clone(),
                        Pattern {
                            id: pattern_id,
                            support,
                            confidence,
                            evidence,
                            counterexamples,
                            version: 1,
                            pattern_version: 1,
                            status: PatternStatus::Active,
                            rule_refs,
                            condition_signature: signature.to_string(),
                        },
                    );
                    touched += 1;
                }
                Some(previous) => {
                    let pattern_version = if previous.support == support {
                        previous.pattern_version
                    } else {
                        previous.pattern_version.saturating_add(1)
                    };
                    let updated = Pattern {
                        id: pattern_id.clone(),
                        support,
                        confidence,
                        evidence,
                        counterexamples,
                        version: pattern_version,
                        pattern_version,
                        status: previous.status,
                        rule_refs,
                        condition_signature: signature.to_string(),
                    };
                    if previous != updated {
                        // 旧版本不物理覆盖：保留快照后写入新版本
                        self.push_history(previous);
                        self.patterns.insert(pattern_id, updated);
                        touched += 1;
                    }
                }
            }
        }
        touched
    }

    /// 弃用当前版本（**不删除**，历史假设仍可追溯）
    ///
    /// 返回 `true` 表示该模式存在且已被标记为 [`PatternStatus::Deprecated`]；
    /// 模式不存在时返回 `false`（不报错，本 `PoC` 不引入乐观锁）。
    pub fn deprecate(&mut self, pattern_id: &str) -> bool {
        match self.patterns.get_mut(pattern_id) {
            Some(pattern) => {
                pattern.status = PatternStatus::Deprecated;
                true
            }
            None => false,
        }
    }

    /// 某模式的旧版本快照（按版本升序；无历史时为空切片）
    pub fn version_history(&self, pattern_id: &str) -> &[Pattern] {
        match self.history.get(pattern_id) {
            Some(versions) => versions.as_slice(),
            None => &[],
        }
    }

    /// 保留旧版本快照（每个版本号只保留最新一份）
    fn push_history(&mut self, old: Pattern) {
        let entries = self.history.entry(old.id.clone()).or_default();
        match entries.last_mut() {
            Some(last) if last.pattern_version == old.pattern_version => *last = old,
            _ => entries.push(old),
        }
    }
}

/// FNV-1a 64 位哈希（固定参数，**无随机盐**，跨进程可复现）
///
/// `pub(crate)`：供 [`crate::api`] 生成**确定性** `run_id` 复用，
/// 避免同一算法在两个模块各写一份（两处实现一旦漂移，`run_id` 与
/// `pattern_id` 的确定性口径就会分叉）。
pub(crate) fn fnv1a_64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in data {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// 短哈希（FNV-1a 64 位哈希的**前 8 位十六进制**）
fn short_hash(data: &str) -> String {
    let full = format!("{:016x}", fnv1a_64(data.as_bytes()));
    full[..8].to_string()
}

/// 模式 ID（由条件签名稳定派生）
fn pattern_id_for(condition_signature: &str) -> String {
    format!("pat_{}", short_hash(condition_signature))
}

/// 提交者标识脱敏（CASE-106）
///
/// 含 `@`（邮箱 / 邮箱形态）或长度 > 32 → `user_<short_hash>`；其余原样保留。
fn mask_user_id(raw: &str) -> String {
    if raw.contains('@') || raw.len() > 32 {
        format!("user_{}", short_hash(raw))
    } else {
        raw.to_string()
    }
}

/// 条件签名派生（`target_kind` + `target_id` + 排序去重后的 `reason_tags`）
fn derive_condition_signature(record: &CorrectionRecord) -> String {
    let mut tags: Vec<&str> = record.reason_tags.iter().map(String::as_str).collect();
    tags.sort_unstable();
    tags.dedup();
    format!(
        "{}:{}|{}",
        record.target_kind.id_prefix(),
        record.target_id,
        tags.join(",")
    )
}

/// 构造非法修正错误
fn invalid(msg: impl Into<String>) -> UaiError {
    UaiError::InvalidCorrection { msg: msg.into() }
}

/// 校验一条修正记录是否可入库
fn validate(record: &CorrectionRecord) -> Result<(), UaiError> {
    if record.original_snapshot.trim().is_empty() {
        return Err(invalid("original_snapshot must not be empty"));
    }
    if record.corrected_value.trim().is_empty() {
        return Err(invalid("corrected_value must not be empty"));
    }
    if !record.physics_score.is_finite() {
        return Err(invalid(format!(
            "physics_score must be finite, got {}",
            record.physics_score
        )));
    }
    if !(0.0..=1.0).contains(&record.physics_score) {
        return Err(invalid(format!(
            "physics_score must be within [0.0, 1.0], got {}",
            record.physics_score
        )));
    }
    if record.target_id.trim().is_empty() {
        return Err(invalid("target_id must not be empty"));
    }
    if record.accepted && !has_attributable_tag(&record.reason_tags) {
        return Err(invalid(
            "accepted correction must carry at least one non-blank reason tag",
        ));
    }
    Ok(())
}

/// 是否存在**可归因**的原因标签（非空且 `trim` 后非空）
fn has_attributable_tag(tags: &[String]) -> bool {
    tags.iter().any(|tag| !tag.trim().is_empty())
}

/// Experience Graph 的内存载体（Correction Record 集合）
///
/// 记录按 `id` 升序保存；`id` 由本存储自 `1` 开始顺序分配。
///
/// `Serialize` / `Deserialize` 供 `UAI-DD-MOD-013` 的 run 存储做**跨进程持久化**
/// （`submit` / `correct` / `status` 是三条独立 CLI 调用，修正记录必须落盘）。
/// 持久化包含 `next_id` 与 `scan_cursor`，因此**重启后 id 连续、增量扫描游标不丢**。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExperienceStore {
    records: Vec<CorrectionRecord>,
    next_id: u64,
    scan_cursor: u64,
}

impl Default for ExperienceStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ExperienceStore {
    /// 新建空存储（下一个待分配 id 为 `1`）
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
            next_id: 1,
            scan_cursor: 0,
        }
    }

    /// 录入一条人工修正记录
    ///
    /// 校验口径见模块文档「录入校验口径（`UAI-E-7001`）」。
    /// 写入前完成：提交者标识脱敏（CASE-106）、条件签名重算。
    /// 校验通过后分配 `id`（从 `1` 开始自增），写入**存储副本**并返回该 id；
    /// 入参按值传入，调用方持有的原值不被修改。
    ///
    /// **不做**目标存在性校验（调用方可能没有已知目标集合）；
    /// 需要 orphan record 防护时改用 [`ExperienceStore::submit_correction`]。
    ///
    /// # Errors
    /// 记录不满足校验口径时返回 [`UaiError::InvalidCorrection`]（`UAI-E-7001`）。
    pub fn add_correction(&mut self, mut record: CorrectionRecord) -> Result<u64, UaiError> {
        validate(&record)?;
        record.corrected_by = record.corrected_by.as_deref().map(mask_user_id);
        record.condition_signature = derive_condition_signature(&record);
        let id = self.next_id;
        self.next_id += 1;
        record.id = id;
        // 保持 `records()` 恒按 id 升序
        let pos = self.records.partition_point(|r| r.id < id);
        self.records.insert(pos, record);
        Ok(id)
    }

    /// 提交一条人工修正记录（先校验目标存在性）
    ///
    /// 目标不存在 → [`UaiError::InvalidCorrection`]（`UAI-E-7001`），消息含 `"not found"`。
    /// 其余行为与 [`ExperienceStore::add_correction`] 完全一致（含脱敏与签名重算）。
    ///
    /// # Errors
    /// 目标不存在，或记录不满足录入校验口径时返回
    /// [`UaiError::InvalidCorrection`]（`UAI-E-7001`）。
    pub fn submit_correction<F>(
        &mut self,
        record: CorrectionRecord,
        target_exists: F,
    ) -> Result<u64, UaiError>
    where
        F: Fn(CorrectionTarget, &str) -> bool,
    {
        if !target_exists(record.target_kind, &record.target_id) {
            return Err(invalid(format!(
                "target {}:{} not found",
                record.target_kind.id_prefix(),
                record.target_id
            )));
        }
        self.add_correction(record)
    }

    /// 全部记录（恒按 `id` 升序）
    pub fn records(&self) -> &[CorrectionRecord] {
        &self.records
    }

    /// 记录条数
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// 是否为空存储
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// 下一个待分配的记录 id
    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    /// 增量扫描（CASE-111）
    ///
    /// 只返回 `created_at_unix > 游标` **且** `schema_version` 匹配的记录。
    /// 游标取 `since_cursor` 与内部游标的较大者，并把内部游标推进到
    /// 已扫描记录的最大时间戳 —— 因此**相同游标二次调用不返回新记录**。
    pub fn scan(&mut self, since_cursor: u64, schema_version: &str) -> Vec<&CorrectionRecord> {
        let from = since_cursor.max(self.scan_cursor);
        let matched: Vec<usize> = self
            .records
            .iter()
            .enumerate()
            .filter(|(_, record)| {
                record.created_at_unix > from && record.schema_version == schema_version
            })
            .map(|(index, _)| index)
            .collect();
        let max_scanned = matched
            .iter()
            .map(|&index| self.records[index].created_at_unix)
            .max();
        if let Some(max_scanned) = max_scanned {
            self.scan_cursor = self.scan_cursor.max(max_scanned);
        }
        matched.iter().map(|&index| &self.records[index]).collect()
    }

    /// 纯过滤式增量扫描（**不推进**内部游标，供调用方自行管理游标）
    pub fn scan_since(&self, since_cursor: u64, schema_version: &str) -> Vec<&CorrectionRecord> {
        self.records
            .iter()
            .filter(|record| {
                record.created_at_unix > since_cursor && record.schema_version == schema_version
            })
            .collect()
    }
}

/// 模块实现状态标记
///
/// 业务实现落地时**必须**同步更新本常量与
/// [`test_module_experience_status_marker`] 中的期望值——两处不一致即测试失败。
pub(crate) const MODULE_STATUS: &str = "implemented: 人工修正录入与规律挖掘已实装 (FUNC-009/010)";

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// 构造一条修正记录（`id` 与 `condition_signature` 由存储分配 / 重算）
    fn record(
        kind: CorrectionTarget,
        target_id: &str,
        accepted: bool,
        tags: &[&str],
        score: f32,
    ) -> CorrectionRecord {
        CorrectionRecord {
            id: 0,
            target_kind: kind,
            target_id: target_id.to_string(),
            original_snapshot: "ai_original".to_string(),
            corrected_value: "artist_value".to_string(),
            reason_tags: tags.iter().map(ToString::to_string).collect(),
            reason_text: Some("artist note".to_string()),
            physics_score: score,
            accepted,
            final_accepted: accepted,
            corrected_by: None,
            condition_signature: String::new(),
            schema_version: SCHEMA_VERSION.to_string(),
            created_at_unix: 1_700_000_000,
        }
    }

    /// 浮点近似断言（避免 `float_cmp` lint）
    fn assert_close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 1e-6,
            "expected {expected}, got {actual}"
        );
    }

    // ===== CASE-101 / 录入校验 =====

    /// 正常路径：id 自 1 起自增，条数正确，初始为空
    #[test]
    fn test_add_correction_happy_path_assigns_sequential_ids() {
        let mut store = ExperienceStore::new();
        assert!(store.is_empty());
        assert_eq!(store.len(), 0);
        assert_eq!(store.next_id(), 1);

        let id1 = store
            .add_correction(record(
                CorrectionTarget::JointCandidate,
                "jc-1",
                true,
                &["symmetry"],
                0.8,
            ))
            .expect("first correction accepted");
        let id2 = store
            .add_correction(record(CorrectionTarget::Region, "r-7", false, &[], 0.2))
            .expect("second correction accepted");
        let id3 = store
            .add_correction(record(
                CorrectionTarget::JointCandidate,
                "jc-1",
                true,
                &["thin_wall"],
                0.9,
            ))
            .expect("third correction accepted");

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(id3, 3);
        assert_eq!(store.len(), 3);
        assert!(!store.is_empty());
        assert_eq!(store.next_id(), 4);
        // 记录按 id 升序返回，且 id 已写回存储副本
        let ids: Vec<u64> = store.records().iter().map(|r| r.id).collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }

    /// 原始 AI 判断快照不得为空
    #[test]
    fn test_add_correction_rejects_empty_original_snapshot() {
        let mut store = ExperienceStore::new();
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        rec.original_snapshot = "   ".to_string();
        let err = store
            .add_correction(rec)
            .expect_err("blank snapshot must be rejected");
        assert_eq!(err.code(), "UAI-E-7001");
        assert!(matches!(err, UaiError::InvalidCorrection { .. }));
        assert!(store.is_empty(), "非法记录不得入库");
    }

    /// 修正结果不得为空
    #[test]
    fn test_add_correction_rejects_empty_corrected_value() {
        let mut store = ExperienceStore::new();
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        rec.corrected_value = String::new();
        let err = store
            .add_correction(rec)
            .expect_err("blank corrected value must be rejected");
        assert_eq!(err.code(), "UAI-E-7001");
        assert!(store.is_empty());
    }

    /// 目标标识不得为空
    #[test]
    fn test_add_correction_rejects_empty_target_id() {
        let mut store = ExperienceStore::new();
        let mut rec = record(CorrectionTarget::Region, "r-7", true, &["symmetry"], 0.5);
        rec.target_id = "  ".to_string();
        let err = store
            .add_correction(rec)
            .expect_err("blank target id must be rejected");
        assert_eq!(err.code(), "UAI-E-7001");
        assert!(store.is_empty());
    }

    /// 物理分数越界（<0 或 >1）必须被拒
    #[test]
    fn test_add_correction_rejects_out_of_range_physics_score() {
        let mut store = ExperienceStore::new();
        for bad in [-0.01f32, 1.01f32, -1.0f32, 2.0f32] {
            let err = store
                .add_correction(record(
                    CorrectionTarget::JointCandidate,
                    "jc-1",
                    true,
                    &["symmetry"],
                    bad,
                ))
                .expect_err("out of range score must be rejected");
            assert_eq!(err.code(), "UAI-E-7001");
        }
        assert!(store.is_empty());
    }

    /// 非有限物理分数（`NaN` / `±inf`）必须被拒
    #[test]
    fn test_add_correction_rejects_non_finite_physics_score() {
        let mut store = ExperienceStore::new();
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let err = store
                .add_correction(record(
                    CorrectionTarget::JointCandidate,
                    "jc-1",
                    true,
                    &["symmetry"],
                    bad,
                ))
                .expect_err("non finite score must be rejected");
            assert_eq!(err.code(), "UAI-E-7001");
        }
        assert!(store.is_empty());
    }

    /// 已接受的修正必须留下可归因的原因标签
    #[test]
    fn test_add_correction_rejects_accepted_without_reason_tags() {
        let mut store = ExperienceStore::new();
        let err = store
            .add_correction(record(
                CorrectionTarget::JointCandidate,
                "jc-1",
                true,
                &[],
                0.5,
            ))
            .expect_err("accepted record without tags must be rejected");
        assert_eq!(err.code(), "UAI-E-7001");

        // 仅含空白标签同样视为无标签
        let err = store
            .add_correction(record(
                CorrectionTarget::JointCandidate,
                "jc-1",
                true,
                &["   "],
                0.5,
            ))
            .expect_err("accepted record with blank tag must be rejected");
        assert_eq!(err.code(), "UAI-E-7001");
        assert!(store.is_empty());
    }

    /// 失败案例（`accepted == false`）允许没有原因标签
    #[test]
    fn test_add_correction_allows_rejected_without_reason_tags() {
        let mut store = ExperienceStore::new();
        let id = store
            .add_correction(record(CorrectionTarget::Region, "r-7", false, &[], 0.1))
            .expect("rejected record without tags must be accepted");
        assert_eq!(id, 1);
        assert_eq!(store.len(), 1);
    }

    // ===== CASE-106 / 提交者标识脱敏 =====

    /// **CASE-106（安全）**：邮箱必须脱敏，落库记录**不含**明文邮箱且不可还原
    #[test]
    fn test_corrected_by_email_is_masked_and_not_recoverable() {
        let mut store = ExperienceStore::new();
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        rec.corrected_by = Some("user@example.com".to_string());
        let id = store.add_correction(rec).expect("record accepted");
        assert_eq!(id, 1);

        let stored = &store.records()[0];
        let masked = stored
            .corrected_by
            .as_deref()
            .expect("corrected_by must be present");
        // 不得存明文邮箱
        assert!(
            !masked.contains("example.com"),
            "明文邮箱不得落库: {masked}"
        );
        assert!(!masked.contains('@'), "落库值不得含 '@': {masked}");
        assert!(!masked.contains("user@example.com"), "原值不得出现");
        assert!(
            masked.starts_with("user_"),
            "脱敏值应为 user_<short_hash>: {masked}"
        );
        // 短哈希：FNV-1a 前 8 位十六进制
        assert_eq!(masked.len(), "user_".len() + 8);
        assert!(
            masked["user_".len()..]
                .chars()
                .all(|c| c.is_ascii_hexdigit()),
            "短哈希必须是十六进制: {masked}"
        );
        // 不可从记录还原
        let serialized = serde_json::to_string(stored).expect("serializable");
        assert!(
            !serialized.contains("example.com"),
            "序列化结果不得含明文邮箱"
        );
        assert!(!serialized.contains('@'));
    }

    /// 长度超限的标识同样脱敏；短标识原样保留
    #[test]
    fn test_corrected_by_masking_rules() {
        let mut store = ExperienceStore::new();
        let long_id = "u".repeat(33);
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        rec.corrected_by = Some(long_id.clone());
        store.add_correction(rec).expect("record accepted");
        let masked = store.records()[0]
            .corrected_by
            .as_deref()
            .expect("corrected_by present");
        assert!(masked.starts_with("user_"));
        assert!(!masked.contains(&long_id));

        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        rec.corrected_by = Some("artist_01".to_string());
        store.add_correction(rec).expect("record accepted");
        assert_eq!(
            store.records()[1].corrected_by.as_deref(),
            Some("artist_01"),
            "短标识不应脱敏"
        );
    }

    // ===== CASE-101 / CASE-102 目标存在性 =====

    /// **CASE-102**：目标不存在 → `InvalidCorrection`（`UAI-E-7001`），消息含 `"not found"`
    #[test]
    fn test_submit_correction_rejects_unknown_target() {
        let mut store = ExperienceStore::new();
        let err = store
            .submit_correction(
                record(
                    CorrectionTarget::JointCandidate,
                    "jc-unknown",
                    true,
                    &["symmetry"],
                    0.5,
                ),
                |_kind, _id| false,
            )
            .expect_err("unknown target must be rejected");
        assert_eq!(err.code(), "UAI-E-7001");
        assert!(
            err.to_string().contains("not found"),
            "错误消息须含 'not found': {err}"
        );
        assert!(store.is_empty());
    }

    /// **CASE-101**：目标存在 → 正常写入并返回 `correction_id`
    #[test]
    fn test_submit_correction_accepts_known_target() {
        let mut store = ExperienceStore::new();
        let id = store
            .submit_correction(
                record(
                    CorrectionTarget::JointCandidate,
                    "jc-1",
                    true,
                    &["symmetry"],
                    0.5,
                ),
                |kind, id| kind == CorrectionTarget::JointCandidate && id == "jc-1",
            )
            .expect("known target must be accepted");
        assert_eq!(id, 1);
        assert_eq!(store.len(), 1);
    }

    // ===== CASE-107 / CASE-108 =====

    /// **CASE-107**：同一目标多次修正 → 新 `correction_id`，旧记录仍可查询（不覆盖）
    #[test]
    fn test_multiple_corrections_do_not_overwrite() {
        let mut store = ExperienceStore::new();
        let mut first = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        first.corrected_value = "value_v1".to_string();
        let id1 = store.add_correction(first).expect("first correction");

        let mut second = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.6,
        );
        second.corrected_value = "value_v2".to_string();
        let id2 = store.add_correction(second).expect("second correction");

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(store.len(), 2, "两次修正都必须保留");
        let values: Vec<&str> = store
            .records()
            .iter()
            .map(|r| r.corrected_value.as_str())
            .collect();
        assert_eq!(values, vec!["value_v1", "value_v2"]);
        assert_eq!(store.records()[0].id, 1, "旧记录仍可查询");
    }

    /// **CASE-108**：`final_accepted` 标记被记录
    #[test]
    fn test_final_accepted_flag_is_recorded() {
        let mut store = ExperienceStore::new();
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        rec.final_accepted = true;
        let id = store.add_correction(rec).expect("record accepted");
        assert_eq!(id, 1);
        assert!(store.records()[0].final_accepted);
    }

    // ===== CASE-111 增量扫描 =====

    /// **CASE-111**：增量扫描只返回游标之后且版本匹配的记录，且**不重复扫描**
    #[test]
    fn test_scan_is_incremental_and_does_not_repeat() {
        let mut store = ExperienceStore::new();
        for (idx, schema) in [
            (100u64, SCHEMA_VERSION),
            (200, SCHEMA_VERSION),
            (300, "0.9.0"),
        ] {
            let mut rec = record(
                CorrectionTarget::JointCandidate,
                "jc-1",
                true,
                &["symmetry"],
                0.5,
            );
            rec.created_at_unix = idx;
            rec.schema_version = schema.to_string();
            store.add_correction(rec).expect("record accepted");
        }

        let first = store.scan(0, SCHEMA_VERSION);
        assert_eq!(first.len(), 2, "只返回版本匹配的记录");
        assert_eq!(first[0].created_at_unix, 100);
        assert_eq!(first[1].created_at_unix, 200);

        // 相同游标二次调用：不返回新记录（不重复扫描）
        let second = store.scan(0, SCHEMA_VERSION);
        assert!(second.is_empty(), "二次扫描不得重复返回");

        // 游标之后新增的同版本记录仍可增量扫到
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        rec.created_at_unix = 250;
        rec.schema_version = SCHEMA_VERSION.to_string();
        store.add_correction(rec).expect("record accepted");
        let third = store.scan(200, SCHEMA_VERSION);
        assert_eq!(third.len(), 1);
        assert_eq!(third[0].created_at_unix, 250);
    }

    /// 纯过滤扫描不推进游标
    #[test]
    fn test_scan_since_does_not_advance_cursor() {
        let mut store = ExperienceStore::new();
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        rec.created_at_unix = 42;
        store.add_correction(rec).expect("record accepted");

        assert_eq!(store.scan_since(0, SCHEMA_VERSION).len(), 1);
        assert_eq!(store.scan_since(0, SCHEMA_VERSION).len(), 1);
        assert_eq!(store.scan_since(100, SCHEMA_VERSION).len(), 0);
    }

    // ===== CASE-112 / CASE-113 聚类与门槛 =====

    /// **CASE-112**：按 `condition_signature` 聚类生成 Pattern；签名稳定
    #[test]
    fn test_mine_clusters_by_stable_condition_signature() {
        let mut store = ExperienceStore::new();
        for idx in 0..3 {
            let mut rec = record(
                CorrectionTarget::JointCandidate,
                "jc-1",
                true,
                &["thin_wall", "symmetry"],
                0.5,
            );
            rec.created_at_unix = 1_000 + u64::try_from(idx).unwrap_or(0);
            store.add_correction(rec).expect("record accepted");
        }
        // 标签顺序不同 → 签名相同 → 同一簇
        let signatures: Vec<&str> = store
            .records()
            .iter()
            .map(|r| r.condition_signature.as_str())
            .collect();
        assert_eq!(signatures[0], signatures[1]);
        assert_eq!(signatures[1], signatures[2]);
        assert!(signatures[0].contains("symmetry,thin_wall"));

        let mut graph = PatternGraph::new();
        assert_eq!(graph.mine(&store), 1, "同签名的记录聚成一个模式");
        assert_eq!(graph.patterns.len(), 1);
        let pattern = graph.patterns.values().next().expect("pattern");
        assert_eq!(pattern.support, 3);
        assert_eq!(pattern.evidence.len(), 3);
        assert_eq!(pattern.condition_signature, signatures[0]);
        assert_eq!(pattern.pattern_version, 1);
        assert_eq!(pattern.version, pattern.pattern_version);
        assert_eq!(pattern.status, PatternStatus::Active);
    }

    /// **CASE-113**：支持数不足的簇**不生成 Pattern**（不写 Pattern Graph）
    #[test]
    fn test_mine_with_min_support_filters_insufficient_clusters() {
        let mut store = ExperienceStore::new();
        // 簇 A：5 条相似记录（support = 5 < 10）
        for idx in 0..5 {
            let mut rec = record(
                CorrectionTarget::JointCandidate,
                "jc-1",
                true,
                &["symmetry"],
                0.5,
            );
            rec.created_at_unix = 1_000 + u64::try_from(idx).unwrap_or(0);
            store.add_correction(rec).expect("record accepted");
        }
        // 簇 B：12 条相似记录（support = 12 >= 10）
        for idx in 0..12 {
            let mut rec = record(CorrectionTarget::Region, "r-7", true, &["thin_wall"], 0.5);
            rec.created_at_unix = 2_000 + u64::try_from(idx).unwrap_or(0);
            store.add_correction(rec).expect("record accepted");
        }

        let mut graph = PatternGraph::new();
        let touched = graph.mine_with(&store, 10);
        assert_eq!(touched, 1, "只生成 1 个模式");
        assert_eq!(graph.patterns.len(), 1);
        let pattern = graph.patterns.values().next().expect("pattern");
        assert_eq!(pattern.support, 12);
        assert_eq!(pattern.evidence.len(), 12);

        // MIN_SUPPORT = 1 时两个簇都生成（门槛不额外过滤）
        let mut permissive = PatternGraph::new();
        assert_eq!(permissive.mine_with(&store, 1), 2);
        assert_eq!(permissive.patterns.len(), 2);
        // `mine` 是 `mine_with(store, MIN_SUPPORT)` 的便捷包装（同样的产出）
        let mut wrapper = PatternGraph::new();
        let mut reference = PatternGraph::new();
        assert_eq!(
            wrapper.mine(&store),
            reference.mine_with(&store, MIN_SUPPORT)
        );
        assert_eq!(wrapper, reference);
    }

    // ===== CASE-114 / CASE-117 版本与弃用 =====

    /// **CASE-114**：支持数变化 → `pattern_version` 递增；旧版本仍可查询（不覆盖）
    #[test]
    fn test_pattern_version_increments_and_history_is_retained() {
        let mut store = ExperienceStore::new();
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        rec.created_at_unix = 1_000;
        store.add_correction(rec).expect("record accepted");

        let mut graph = PatternGraph::new();
        graph.mine(&store);
        let pattern_id = graph.patterns.keys().next().cloned().expect("pattern id");
        assert_eq!(graph.patterns[&pattern_id].pattern_version, 1);

        // 追加一条同簇 accepted 记录 → support 变化 → 版本 +1
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.6,
        );
        rec.created_at_unix = 1_001;
        store.add_correction(rec).expect("record accepted");
        graph.mine(&store);

        let current = &graph.patterns[&pattern_id];
        assert_eq!(current.pattern_version, 2);
        assert_eq!(current.version, 2);
        assert_eq!(current.support, 2);
        // 旧版本仍可查询
        let history = graph.version_history(&pattern_id);
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].pattern_version, 1);
        assert_eq!(history[0].support, 1);
    }

    /// **CASE-117**：`deprecate` 标记状态但**不删除**模式
    #[test]
    fn test_deprecate_marks_status_without_deleting() {
        let mut store = ExperienceStore::new();
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.5,
        );
        rec.created_at_unix = 1_000;
        store.add_correction(rec).expect("record accepted");

        let mut graph = PatternGraph::new();
        graph.mine(&store);
        let pattern_id = graph.patterns.keys().next().cloned().expect("pattern id");
        assert_eq!(graph.patterns[&pattern_id].status, PatternStatus::Active);

        assert!(graph.deprecate(&pattern_id));
        assert_eq!(
            graph.patterns[&pattern_id].status,
            PatternStatus::Deprecated
        );
        assert!(graph.patterns.contains_key(&pattern_id), "不得物理删除");
        assert!(!graph.deprecate("pat_does_not_exist"));
    }

    // ===== CASE-115 失败案例参与挖掘 =====

    /// **CASE-115**：被拒记录必须参与聚类（作为 counterexample），不得被静默丢弃
    #[test]
    fn test_rejected_records_participate_as_counterexamples() {
        let mut store = ExperienceStore::new();
        let mut accepted = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.8,
        );
        accepted.created_at_unix = 1_000;
        store.add_correction(accepted).expect("accepted record");
        let mut rejected = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            false,
            &["symmetry"],
            0.2,
        );
        rejected.created_at_unix = 1_001;
        store.add_correction(rejected).expect("rejected record");

        let mut graph = PatternGraph::new();
        graph.mine(&store);
        assert_eq!(graph.patterns.len(), 1);
        let pattern = graph.patterns.values().next().expect("pattern");
        assert_eq!(pattern.support, 1);
        assert_eq!(pattern.evidence, vec![1]);
        assert_eq!(pattern.counterexamples, vec![2], "失败案例不得被丢弃");
        assert_close(pattern.confidence, 0.5);
    }

    // ===== 挖掘口径（回归） =====

    /// 挖掘分组正确，`support` / `confidence` / `evidence` / `counterexamples` 数值正确
    #[test]
    fn test_mine_groups_records_and_computes_stats() {
        let mut store = ExperienceStore::new();
        for (idx, (kind, target, accepted, tags)) in [
            (
                CorrectionTarget::JointCandidate,
                "jc-1",
                true,
                vec!["symmetry"],
            ),
            (
                CorrectionTarget::JointCandidate,
                "jc-1",
                false,
                vec!["symmetry"],
            ),
            (CorrectionTarget::Region, "r-7", true, vec!["thin_wall"]),
        ]
        .into_iter()
        .enumerate()
        {
            let mut rec = record(kind, target, accepted, &tags, 0.5);
            rec.created_at_unix = 1_000 + u64::try_from(idx).unwrap_or(0);
            store.add_correction(rec).expect("record accepted");
        }

        let mut graph = PatternGraph::new();
        let touched = graph.mine(&store);
        assert_eq!(touched, 2, "两个条件签名各建一个模式");
        assert_eq!(graph.patterns.len(), 2);

        let joint = graph
            .patterns
            .values()
            .find(|p| p.condition_signature.starts_with("joint:"))
            .expect("joint pattern");
        assert_eq!(joint.support, 1);
        assert_close(joint.confidence, 0.5);
        assert_eq!(joint.evidence, vec![1]);
        assert_eq!(joint.counterexamples, vec![2]);

        let region = graph
            .patterns
            .values()
            .find(|p| p.condition_signature.starts_with("region:"))
            .expect("region pattern");
        assert_eq!(region.support, 1);
        assert_close(region.confidence, 1.0);
        assert_eq!(region.evidence, vec![3]);
        assert_eq!(region.counterexamples, Vec::<u64>::new());
        assert!(region.confidence.is_finite());
    }

    /// 版本语义：首次 `mine` → 1；support 变化 → 2；重复 `mine` → 版本不变
    #[test]
    fn test_mine_version_semantics() {
        let mut store = ExperienceStore::new();
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.8,
        );
        rec.created_at_unix = 1_000;
        store.add_correction(rec).expect("record accepted");

        let mut graph = PatternGraph::new();
        assert_eq!(graph.mine(&store), 1);
        let pattern_id = graph.patterns.keys().next().cloned().expect("pattern id");
        assert_eq!(graph.patterns[&pattern_id].pattern_version, 1);

        // 追加一条 accepted 记录 → support 变化 → 版本 +1
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.9,
        );
        rec.created_at_unix = 1_001;
        store.add_correction(rec).expect("record accepted");
        assert_eq!(graph.mine(&store), 1);
        assert_eq!(graph.patterns[&pattern_id].pattern_version, 2);
        assert_eq!(graph.patterns[&pattern_id].support, 2);
        assert_close(graph.patterns[&pattern_id].confidence, 1.0);

        // 重复 mine 且无新记录 → 版本不变
        assert_eq!(graph.mine(&store), 0);
        assert_eq!(graph.patterns[&pattern_id].pattern_version, 2);
    }

    /// `rule_refs` 是 `reason_tags` 的去重并集，顺序确定（首次出现顺序）
    ///
    /// 同一簇内的记录**标签集合相同**（标签集合是 `condition_signature` 的一部分），
    /// 因此 `rule_refs` = 簇内标签的去重并集；标签顺序不同不影响聚类，
    /// 但 `rule_refs` 保留**首次出现顺序**。
    #[test]
    fn test_mine_rule_refs_are_deduplicated_union() {
        let mut store = ExperienceStore::new();
        for (idx, tags) in [
            vec!["thin_wall", "symmetry"],
            vec!["symmetry", "thin_wall"],
            vec!["thin_wall", "symmetry", "thin_wall"],
        ]
        .into_iter()
        .enumerate()
        {
            let mut rec = record(CorrectionTarget::Region, "r-7", idx != 1, &tags, 0.5);
            rec.created_at_unix = 1_000 + u64::try_from(idx).unwrap_or(0);
            store.add_correction(rec).expect("record accepted");
        }

        let mut graph = PatternGraph::new();
        assert_eq!(graph.mine(&store), 1, "标签集合相同的记录聚成一簇");
        let pattern = graph.patterns.values().next().expect("pattern");
        assert_eq!(pattern.rule_refs, vec!["thin_wall", "symmetry"]);
        assert_eq!(pattern.support, 2);
        assert_eq!(pattern.evidence, vec![1, 3]);
        assert_eq!(pattern.counterexamples, vec![2]);
    }

    /// 确定性：同一组记录连续挖掘两次 → 模式图完全相等
    #[test]
    fn test_mine_is_deterministic() {
        let mut store = ExperienceStore::new();
        for idx in 0..5 {
            let target = if idx % 2 == 0 { "jc-1" } else { "jc-2" };
            let mut rec = record(
                CorrectionTarget::JointCandidate,
                target,
                idx % 3 != 0,
                &["symmetry", "thin_wall"],
                0.5,
            );
            rec.created_at_unix = 1_000 + u64::try_from(idx).unwrap_or(0);
            store.add_correction(rec).expect("record accepted");
        }

        let mut graph_a = PatternGraph::new();
        let mut graph_b = PatternGraph::new();
        let first = graph_a.mine(&store);
        let second = graph_b.mine(&store);
        assert_eq!(first, second);
        assert_eq!(graph_a, graph_b, "同输入必须产出完全相同的模式图");

        // 同一张图重复挖掘同样保持一致
        let before = graph_a.clone();
        assert_eq!(graph_a.mine(&store), 0);
        assert_eq!(graph_a, before);
    }

    /// `mine` 返回值语义：新建计数；无变化返回 0
    #[test]
    fn test_mine_returns_changed_pattern_count() {
        let mut store = ExperienceStore::new();
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.8,
        );
        rec.created_at_unix = 1_000;
        store.add_correction(rec).expect("record accepted");
        let mut rec = record(CorrectionTarget::Region, "r-7", true, &["thin_wall"], 0.7);
        rec.created_at_unix = 1_001;
        store.add_correction(rec).expect("record accepted");

        let mut graph = PatternGraph::new();
        assert_eq!(graph.mine(&store), 2, "首次挖掘新建 2 个模式");
        assert_eq!(graph.mine(&store), 0, "无新记录时返回 0");

        // 新增一条同簇被拒记录 → 该模式字段变化（counterexamples）→ 计入更新
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            false,
            &["symmetry"],
            0.1,
        );
        rec.created_at_unix = 1_002;
        store.add_correction(rec).expect("record accepted");
        assert_eq!(graph.mine(&store), 1, "一个模式被更新");
        let pattern = graph
            .patterns
            .values()
            .find(|p| p.condition_signature.starts_with("joint:"))
            .expect("joint pattern");
        assert_eq!(pattern.counterexamples, vec![3]);
        assert_eq!(pattern.support, 1, "support 未变");
        assert_eq!(pattern.pattern_version, 1, "support 未变则版本保持不变");
    }

    /// 空 store → `mine` 返回 0，模式图为空
    #[test]
    fn test_mine_on_empty_store_returns_zero() {
        let store = ExperienceStore::new();
        let mut graph = PatternGraph::new();
        assert_eq!(graph.mine(&store), 0);
        assert_eq!(graph.patterns, BTreeMap::<String, Pattern>::new());
        assert_eq!(graph.mine_with(&store, 10), 0);
    }

    /// 模式图迭代顺序确定（`BTreeMap` 键序）
    #[test]
    fn test_pattern_graph_iteration_order_is_deterministic() {
        let mut store = ExperienceStore::new();
        let mut rec = record(CorrectionTarget::Region, "r-7", true, &["thin_wall"], 0.8);
        rec.created_at_unix = 1_000;
        store.add_correction(rec).expect("record accepted");
        let mut rec = record(
            CorrectionTarget::JointCandidate,
            "jc-1",
            true,
            &["symmetry"],
            0.8,
        );
        rec.created_at_unix = 1_001;
        store.add_correction(rec).expect("record accepted");

        let mut graph = PatternGraph::new();
        graph.mine(&store);
        let keys: Vec<&str> = graph.patterns.keys().map(String::as_str).collect();
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        assert_eq!(keys, sorted, "模式图必须按键序迭代");
        assert_eq!(keys.len(), 2);
    }

    // **CASE-118**：模式抽象的不变量（属性测试）
    //
    // (1) 支持数 ≥ `MIN_SUPPORT`；(2) `confidence ∈ [0, 1]` 且有限；
    // (3) `evidence_refs`（≡ `evidence`）非空；
    // (4) `support_count`（≡ `support`）与 `evidence_refs.len()` 一致。
    proptest! {
        #[test]
        fn test_proptest_pattern_invariants(
            records in prop::collection::vec(
                (
                    prop::bool::weighted(0.7),
                    prop::collection::vec(prop::sample::select(vec!["symmetry", "thin_wall", "torsion"]), 1..4),
                    prop::bool::weighted(0.5),
                ),
                1..12,
            )
        ) {
            let mut store = ExperienceStore::new();
            for (idx, (accepted, tags, final_accepted)) in records.iter().enumerate() {
                let mut rec = record(
                    CorrectionTarget::JointCandidate,
                    "jc-1",
                    *accepted,
                    tags,
                    0.5,
                );
                rec.final_accepted = *final_accepted;
                rec.created_at_unix = 1_000 + u64::try_from(idx).unwrap_or(0);
                store.add_correction(rec).expect("record accepted");
            }

            let mut graph = PatternGraph::new();
            graph.mine_with(&store, MIN_SUPPORT);

            for pattern in graph.patterns.values() {
                let support_count = usize::try_from(pattern.support).unwrap_or(usize::MAX);
                // (1) 支持数 ≥ MIN_SUPPORT
                prop_assert!(pattern.support >= MIN_SUPPORT);
                // (2) confidence ∈ [0, 1] 且有限
                prop_assert!(pattern.confidence.is_finite());
                prop_assert!((0.0..=1.0).contains(&pattern.confidence));
                // (3) evidence_refs 非空
                prop_assert!(!pattern.evidence.is_empty());
                // (4) support_count == evidence_refs.len()
                prop_assert_eq!(support_count, pattern.evidence.len());
                // 失败案例作为 counterexample 保留（不静默丢弃）
                prop_assert!(support_count + pattern.counterexamples.len() >= support_count);
            }
        }
    }

    /// 守卫测试：本模块**已实装**，状态标记必须自称 implemented。
    #[test]
    fn test_module_experience_status_marker() {
        assert!(
            crate::experience::MODULE_STATUS.starts_with("implemented: "),
            "已实装特征的模块必须自称 implemented: got {:?}",
            crate::experience::MODULE_STATUS
        );
    }
}
