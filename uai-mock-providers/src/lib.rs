//! # UAI Mock Providers
//!
//! `uai-core::providers` 的 4 个 trait 的**确定性 Mock 实现**。Mock 存在的意义是
//! 让 Pipeline 在没有真实外部依赖的情况下可测、可复现, 因此本 crate 的每一个
//! 实现都遵守同一个契约:
//!
//! - **确定性**: 同一输入必然给出逐字节相同的输出。禁止系统时间、`HashMap` 迭代
//!   顺序、未排序的堆遍历等非确定性来源。
//! - **可注入**: 4 个实现都只借用 `std` 与已声明的依赖, 满足 `Send + Sync`,
//!   可直接以 `&dyn LlmProvider` 等 trait 对象注入。
//! - **不撒谎**: 声明的行为就是实现的行为 —— 检索真的做暴力 L2 距离计算, 最短路
//!   真的跑 `petgraph` 的 Dijkstra, 穿模深度是真的由几何算出, 而非查表返回固定值。
//!
//! ## 4 个实现
//!
//! | 实现 | trait | 确定性来源 |
//! |---|---|---|
//! | [`MockLlmProvider`] | [`LlmProvider`] | FNV-1a 请求指纹 + splitmix64 伪随机, 或 YAML 预置响应 |
//! | [`MockPhysicsProvider`] | [`PhysicsProvider`] | 纯几何计算, 无状态 |
//! | [`InMemoryVectorProvider`] | [`VectorProvider`] | `BTreeMap` 迭代序 + `(score, id)` 显式 tie-break |
//! | [`PetgraphGraphProvider`] | [`GraphProvider`] | `petgraph` Dijkstra + 路径重建时按 `id` 字典序择步 |
//!
//! 这 4 个实现**不是**领域能力: 它们不解析真实网格、不做真实嵌入、不连网络。
//! 换成真实 Provider 时 trait 签名不变。
//!
//! [`LlmProvider`]: uai_core::providers::LlmProvider
//! [`PhysicsProvider`]: uai_core::providers::PhysicsProvider
//! [`VectorProvider`]: uai_core::providers::VectorProvider
//! [`GraphProvider`]: uai_core::providers::GraphProvider

#![warn(missing_docs)]
#![deny(rust_2018_idioms)]
#![forbid(unsafe_code)]

use petgraph::algo::dijkstra;
use petgraph::graph::{Graph, NodeIndex};
use petgraph::visit::{EdgeRef, Reversed};
use petgraph::Directed;
use petgraph::Direction::Outgoing;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};
use uai_core::providers::{
    AabbLike, GraphEdge, GraphNode, GraphProvider, InferenceRequest, InferenceResponse,
    JointProposal, LlmProvider, PhysicsProvider, Pose, PoseValidation, ProviderError,
    ProviderResult, VectorHit, VectorProvider,
};

// ============================================================
// 确定性伪随机
// ============================================================

/// FNV-1a 64-bit 偏移基数。
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64-bit 素数。
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
/// splitmix64 的状态增量。
const SPLITMIX_GAMMA: u64 = 0x9e37_79b9_7f4a_7c15;
/// `2^16 - 1`, 把 16 位整数映射到 `[0.0, 1.0]` 的除数。
const UNIT_SCALE: f32 = 65_535.0;

/// 把整数混入 FNV-1a 累积哈希。
fn fnv1a_u64(state: u64, value: u64) -> u64 {
    (state ^ value).wrapping_mul(FNV_PRIME)
}

/// splitmix64 的输出置换函数。
fn splitmix64(state: u64) -> u64 {
    let mut z = state.wrapping_add(SPLITMIX_GAMMA);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// 把 64 位状态的低 16 位映射到 `[0.0, 1.0]`。
fn unit_f32(bits: u64) -> f32 {
    f32::from(u16::try_from(bits >> 48).unwrap_or(u16::MAX)) / UNIT_SCALE
}

/// 线性插值。
fn lerp(min: f32, max: f32, t: f32) -> f32 {
    min + (max - min) * t
}

/// `usize` 的无损 `u64` 视图 (避免平台相关的截断转换)。
fn usize_key(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

// ============================================================
// MockLlmProvider
// ============================================================

/// 程序化生成模式使用的模型标识。
const PROCEDURAL_MODEL_ID: &str = "mock-llm-procedural-v1";
/// 程序化生成模式固定产出的关节假设数量。
const PROCEDURAL_PROPOSAL_COUNT: usize = 3;

/// 预置的 LLM 响应模板 —— [`MockLlmProvider::from_yaml`] 的 YAML 元素类型。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LlmFixture {
    /// 模板名, 仅用于诊断与测试断言。
    pub name: String,
    /// 产出该响应的模型标识。
    pub model_id: String,
    /// 关节假设列表。
    pub proposals: Vec<JointProposal>,
}

/// 确定性 LLM 关节推理 Mock。
///
/// 两种模式, 由是否加载了 fixture 决定:
///
/// - **程序化模式** ([`MockLlmProvider::new`], 不需要任何文件): 从
///   `(seed, mesh_summary)` 的 FNV-1a 指纹派生 splitmix64 序列, 产出
///   `PROCEDURAL_PROPOSAL_COUNT` 个落在网格包围盒内的关节假设。
/// - **预置模式** ([`MockLlmProvider::from_yaml`]): 按请求指纹在 YAML 模板中确定性
///   选一个返回。
///
/// 两种模式都无内部可变状态, 因此同一请求重复调用必然得到同一响应。
#[derive(Debug, Clone)]
pub struct MockLlmProvider {
    seed: u64,
    fixtures: Vec<LlmFixture>,
}

impl MockLlmProvider {
    /// Provider 名称。
    pub const NAME: &'static str = "mock-llm";

    /// 内联默认构造 —— 不需要任何外部文件, 进入程序化模式。
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            fixtures: Vec::new(),
        }
    }

    /// 从 YAML 文档加载预置响应模板并进入预置模式。
    ///
    /// 文档顶层是一个模板数组:
    ///
    /// ```yaml
    /// - name: hips
    ///   model_id: mock-llm-yaml-v1
    ///   proposals:
    ///     - label: joint_hip
    ///       position: [0.0, 1.0, 0.0]
    ///       confidence: 0.9
    ///       rationale: canned
    /// ```
    ///
    /// YAML 解析失败或模板数组为空时返回 [`ProviderError::InvalidRequest`]。
    pub fn from_yaml(yaml: &str) -> ProviderResult<Self> {
        let fixtures: Vec<LlmFixture> =
            serde_yaml::from_str(yaml).map_err(|error| ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: format!("cannot parse LLM fixture YAML: {error}"),
            })?;
        if fixtures.is_empty() {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: "LLM fixture YAML contains no entries".to_string(),
            });
        }
        Ok(Self { seed: 0, fixtures })
    }

    /// 已加载的预置模板数量; 0 表示处于程序化模式。
    pub fn fixture_count(&self) -> usize {
        self.fixtures.len()
    }

    /// 是否处于程序化模式 (无预置模板)。
    pub fn is_procedural(&self) -> bool {
        self.fixtures.is_empty()
    }

    /// 请求指纹 —— 相同请求得到相同指纹, 不同请求几乎必然不同。
    fn request_key(req: &InferenceRequest) -> u64 {
        let summary = &req.mesh_summary;
        let mut hash = FNV_OFFSET_BASIS;
        hash = fnv1a_u64(hash, req.seed);
        hash = fnv1a_u64(hash, usize_key(summary.vertex_count));
        hash = fnv1a_u64(hash, usize_key(summary.triangle_count));
        for (&lo, &hi) in summary.bounds_min.iter().zip(summary.bounds_max.iter()) {
            hash = fnv1a_u64(hash, u64::from(lo.to_bits()));
            hash = fnv1a_u64(hash, u64::from(hi.to_bits()));
        }
        hash
    }

    /// 按请求指纹确定性地选择一个预置模板。
    fn select_fixture(&self, req: &InferenceRequest) -> &LlmFixture {
        let key = splitmix64(Self::request_key(req) ^ self.seed);
        let index = usize::try_from(key).unwrap_or(0) % self.fixtures.len();
        &self.fixtures[index]
    }

    /// 按请求指纹程序化地产出关节假设。
    fn generate(&self, req: &InferenceRequest) -> InferenceResponse {
        let summary = &req.mesh_summary;
        let mut stream = splitmix64(Self::request_key(req) ^ self.seed);
        let mut proposals = Vec::with_capacity(PROCEDURAL_PROPOSAL_COUNT);
        for index in 0..PROCEDURAL_PROPOSAL_COUNT {
            let mut unit = [0.0_f32; 3];
            for slot in &mut unit {
                stream = splitmix64(stream);
                *slot = unit_f32(stream);
            }
            stream = splitmix64(stream);
            let confidence = 0.5 + 0.5 * unit_f32(stream);

            let mut position = [0.0_f32; 3];
            for axis in 0..3 {
                position[axis] = lerp(
                    summary.bounds_min[axis],
                    summary.bounds_max[axis],
                    unit[axis],
                );
            }
            proposals.push(JointProposal::new(
                format!("joint_{index}"),
                position,
                confidence,
                format!("procedural mock proposal {index}, seed {}", self.seed),
            ));
        }
        InferenceResponse::new(proposals, PROCEDURAL_MODEL_ID)
    }

    /// 请求校验 —— 无三角面的摘要 (含完全空的摘要) 与含非有限包围盒的摘要都是非法请求。
    ///
    /// 判据是 `triangle_count == 0` 而非 [`MeshSummary::is_empty`]: 只有顶点、没有
    /// 三角面意味着**没有表面**, 无法据此推断任何关节, 因此即使顶点非 0 也必须拒绝。
    fn validate(req: &InferenceRequest) -> ProviderResult<()> {
        let summary = &req.mesh_summary;
        if summary.triangle_count == 0 {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: format!(
                    "mesh summary has no triangles (vertices={}, triangles={})",
                    summary.vertex_count, summary.triangle_count
                ),
            });
        }
        if !summary
            .bounds_min
            .iter()
            .chain(summary.bounds_max.iter())
            .all(|value| value.is_finite())
        {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: "mesh summary bounds contain non-finite components".to_string(),
            });
        }
        Ok(())
    }
}

impl LlmProvider for MockLlmProvider {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn infer_joints(&self, req: &InferenceRequest) -> ProviderResult<InferenceResponse> {
        Self::validate(req)?;
        let response = if self.fixtures.is_empty() {
            self.generate(req)
        } else {
            let fixture = self.select_fixture(req);
            InferenceResponse::new(fixture.proposals.clone(), fixture.model_id.clone())
        };
        tracing::debug!(
            provider = Self::NAME,
            model_id = %response.model_id,
            proposals = response.proposals.len(),
            "mock llm inference"
        );
        Ok(response)
    }
}

// ============================================================
// MockPhysicsProvider
// ============================================================

/// 物理验证的数值阈值。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MockPhysicsConfig {
    /// 四元数模长偏离 1 的允许量。
    pub rotation_norm_tolerance: f32,
    /// 低于该值的穿模深度视为 0, 用于吸收浮点噪声。
    pub penetration_epsilon: f32,
}

impl Default for MockPhysicsConfig {
    fn default() -> Self {
        Self {
            rotation_norm_tolerance: 1.0e-3,
            penetration_epsilon: 1.0e-6,
        }
    }
}

/// 确定性姿态验证 Mock —— 纯几何计算, 无状态。
#[derive(Debug, Clone, Copy, Default)]
pub struct MockPhysicsProvider {
    config: MockPhysicsConfig,
}

impl MockPhysicsProvider {
    /// Provider 名称。
    pub const NAME: &'static str = "mock-physics";

    /// 使用默认阈值构造。
    pub fn new() -> Self {
        Self {
            config: MockPhysicsConfig::default(),
        }
    }

    /// 使用自定义阈值构造。
    pub fn with_config(config: MockPhysicsConfig) -> Self {
        Self { config }
    }

    /// 当前阈值配置。
    pub fn config(&self) -> &MockPhysicsConfig {
        &self.config
    }
}

impl PhysicsProvider for MockPhysicsProvider {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn validate_pose(
        &self,
        pose: &Pose,
        world_bounds: &AabbLike,
    ) -> ProviderResult<PoseValidation> {
        if pose.joint_id.trim().is_empty() {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: "joint_id must not be empty".to_string(),
            });
        }
        if !world_bounds.is_finite() {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: "world_bounds contain non-finite components".to_string(),
            });
        }
        if world_bounds.is_degenerate() {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: "world_bounds are degenerate (min exceeds max on some axis)".to_string(),
            });
        }
        if !pose
            .position
            .iter()
            .chain(pose.rotation.iter())
            .all(|v| v.is_finite())
        {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: "pose contains non-finite components".to_string(),
            });
        }

        let mut violations = Vec::new();
        let raw_depth = world_bounds.penetration_depth(&pose.position);
        let penetration_depth = if raw_depth > self.config.penetration_epsilon {
            raw_depth
        } else {
            0.0
        };
        if penetration_depth > 0.0 {
            violations.push(format!(
                "position {:?} escapes world bounds (depth={penetration_depth:.6})",
                pose.position
            ));
        }

        let norm = pose.rotation_norm();
        if norm <= self.config.rotation_norm_tolerance {
            violations.push(format!(
                "rotation quaternion is degenerate (norm={norm:.6})"
            ));
        } else if (norm - 1.0).abs() > self.config.rotation_norm_tolerance {
            violations.push(format!(
                "rotation quaternion is not unit length (norm={norm:.6})"
            ));
        }

        let is_valid = violations.is_empty();
        tracing::debug!(
            provider = Self::NAME,
            joint_id = %pose.joint_id,
            is_valid,
            violations = violations.len(),
            "mock pose validation"
        );
        Ok(PoseValidation::new(is_valid, penetration_depth, violations))
    }
}

// ============================================================
// InMemoryVectorProvider
// ============================================================

/// 向量库存。
#[derive(Debug, Default)]
struct VectorStore {
    dimension: Option<usize>,
    entries: BTreeMap<String, Vec<f32>>,
}

/// 暴力 L2 最近邻检索 Mock。
///
/// - 距离分数约定**越小越近** ([`VectorHit::score`] 是 L2 距离)。
/// - 命中按 `(score, id)` 升序排列: 分数相同时按 `id` 字典序, 因此同分结果的顺序
///   与插入顺序无关, 稳定可测。
/// - 维度由第一次 [`VectorProvider::upsert`] 锁定, 之后维度不一致的写入或查询返回
///   [`ProviderError::InvalidRequest`]。
#[derive(Debug, Default)]
pub struct InMemoryVectorProvider {
    store: RwLock<VectorStore>,
}

/// 两个等长向量的 L2 距离。
fn l2_distance(a: &[f32], b: &[f32]) -> f32 {
    let sum: f32 = a
        .iter()
        .zip(b.iter())
        .map(|(&x, &y)| (x - y) * (x - y))
        .sum();
    sum.sqrt()
}

impl InMemoryVectorProvider {
    /// Provider 名称。
    pub const NAME: &'static str = "mock-vector";

    /// 构造空库存。
    pub fn new() -> Self {
        Self {
            store: RwLock::new(VectorStore::default()),
        }
    }

    /// 库存中是否已有该 `id`。
    pub fn contains(&self, id: &str) -> bool {
        self.read_store()
            .is_ok_and(|store| store.entries.contains_key(id))
    }

    /// 库存当前锁定的向量维度; 尚无写入时为 `None`。
    pub fn dimension(&self) -> Option<usize> {
        self.read_store().ok().and_then(|store| store.dimension)
    }

    /// 只读锁; 锁中毒视为 Provider 不可用。
    fn read_store(&self) -> ProviderResult<RwLockReadGuard<'_, VectorStore>> {
        self.store.read().map_err(|_| ProviderError::Unavailable {
            provider: Self::NAME,
            reason: "vector store lock is poisoned".to_string(),
        })
    }

    /// 只写锁; 锁中毒视为 Provider 不可用。
    fn write_store(&self) -> ProviderResult<RwLockWriteGuard<'_, VectorStore>> {
        self.store.write().map_err(|_| ProviderError::Unavailable {
            provider: Self::NAME,
            reason: "vector store lock is poisoned".to_string(),
        })
    }

    /// 校验 id 与向量的公共前置条件。
    fn validate_vector(kind: &str, id: &str, vector: &[f32]) -> ProviderResult<()> {
        if id.trim().is_empty() {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: format!("{kind} id must not be empty"),
            });
        }
        if vector.is_empty() {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: format!("{kind} vector must not be empty"),
            });
        }
        if !vector.iter().all(|value| value.is_finite()) {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: format!("{kind} vector contains non-finite components"),
            });
        }
        Ok(())
    }
}

impl VectorProvider for InMemoryVectorProvider {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn upsert(&self, id: &str, embedding: &[f32]) -> ProviderResult<()> {
        Self::validate_vector("embedding", id, embedding)?;
        let mut store = self.write_store()?;
        match store.dimension {
            None => store.dimension = Some(embedding.len()),
            Some(expected) if expected != embedding.len() => {
                return Err(ProviderError::InvalidRequest {
                    provider: Self::NAME,
                    reason: format!(
                        "embedding dimension mismatch: expected {expected}, got {}",
                        embedding.len()
                    ),
                });
            }
            Some(_) => {}
        }
        store.entries.insert(id.to_string(), embedding.to_vec());
        tracing::debug!(provider = Self::NAME, id, "mock vector upsert");
        Ok(())
    }

    fn search(&self, query: &[f32], k: usize) -> ProviderResult<Vec<VectorHit>> {
        Self::validate_vector("query", "query", query)?;
        // `k == 0` 短路: 不需要维度一致即可确定结果为空。
        if k == 0 {
            return Ok(Vec::new());
        }
        let store = self.read_store()?;
        // 空库存尚无维度约束, 直接返回空命中。
        let Some(dimension) = store.dimension else {
            return Ok(Vec::new());
        };
        if query.len() != dimension {
            return Err(ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: format!(
                    "query dimension mismatch: expected {dimension}, got {}",
                    query.len()
                ),
            });
        }

        let mut hits: Vec<VectorHit> = store
            .entries
            .iter()
            .map(|(id, embedding)| VectorHit::new(id.clone(), l2_distance(query, embedding)))
            .collect();
        hits.sort_by(|a, b| {
            a.score
                .partial_cmp(&b.score)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.id.cmp(&b.id))
        });
        hits.truncate(k);
        Ok(hits)
    }

    fn len(&self) -> usize {
        self.read_store().map_or(0, |store| store.entries.len())
    }
}

// ============================================================
// PetgraphGraphProvider
// ============================================================

/// 最短路重建时判定"仍在最优路径上"的浮点容差。
const SHORTEST_PATH_TOLERANCE: f32 = 1.0e-5;

/// 基于 `petgraph` 的图查询 Mock。
///
/// - [`GraphProvider::neighbors`] 返回出边, 按 `(to, weight)` 升序。
/// - [`GraphProvider::shortest_path`] 用 `petgraph::algo::dijkstra` 求最短距离, 再
///   **自行重建路径**: 每一步在所有"仍位于最短路上"的候选后继中取 `id` 字典序最小
///   的一个。`petgraph` 自身的堆遍历顺序不保证稳定, 因此不直接采用其返回的路径,
///   以免同图多次查询得到不同结果。
/// - 构造后图不可变, 因此实现天然满足 `Send + Sync` 且完全确定。
#[derive(Debug)]
pub struct PetgraphGraphProvider {
    graph: Graph<String, f32, Directed>,
    index: BTreeMap<String, NodeIndex>,
}

impl PetgraphGraphProvider {
    /// Provider 名称。
    pub const NAME: &'static str = "mock-graph";

    /// 由节点与边列表构造图。
    ///
    /// 拒绝: 空 `id`、重复节点 `id`、引用未知节点的边、非有限或负的边权重
    /// (Dijkstra 要求非负权重)。自环与平行边是允许的。
    pub fn new(nodes: &[GraphNode], edges: &[GraphEdge]) -> ProviderResult<Self> {
        let mut graph: Graph<String, f32, Directed> = Graph::new();
        let mut index: BTreeMap<String, NodeIndex> = BTreeMap::new();

        for node in nodes {
            if node.id.trim().is_empty() {
                return Err(ProviderError::InvalidRequest {
                    provider: Self::NAME,
                    reason: "node id must not be empty".to_string(),
                });
            }
            if index.contains_key(&node.id) {
                return Err(ProviderError::InvalidRequest {
                    provider: Self::NAME,
                    reason: format!("duplicate node id: {}", node.id),
                });
            }
            let handle = graph.add_node(node.id.clone());
            index.insert(node.id.clone(), handle);
        }

        for edge in edges {
            let from = Self::resolve(&index, &edge.from)?;
            let to = Self::resolve(&index, &edge.to)?;
            if !edge.weight.is_finite() {
                return Err(ProviderError::InvalidRequest {
                    provider: Self::NAME,
                    reason: format!("edge {}->{} has non-finite weight", edge.from, edge.to),
                });
            }
            if edge.weight < 0.0 {
                return Err(ProviderError::InvalidRequest {
                    provider: Self::NAME,
                    reason: format!("edge {}->{} has negative weight", edge.from, edge.to),
                });
            }
            graph.add_edge(from, to, edge.weight);
        }

        Ok(Self { graph, index })
    }

    /// 节点数。
    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    /// 边数。
    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }

    /// 把 `id` 解析为内部句柄; 未知节点返回 [`ProviderError::InvalidRequest`]。
    fn resolve(index: &BTreeMap<String, NodeIndex>, id: &str) -> ProviderResult<NodeIndex> {
        index
            .get(id)
            .copied()
            .ok_or_else(|| ProviderError::InvalidRequest {
                provider: Self::NAME,
                reason: format!("unknown node: {id}"),
            })
    }

    /// 在 `current` 的出边中挑出字典序最小的最优后继。
    ///
    /// **紧边 (tight edge) 判据**: 边 `current -> next` (权重 `w`) 当且仅当同时满足
    ///
    /// - `dist_from[next] == dist_from[current] + w` —— 该步**不偏离**从 `start` 出发的
    ///   最短距离前缀;
    /// - `dist_to[current] == w + dist_to[next]` —— 该步**仍能**按最短距离抵达 `goal`。
    ///
    /// 两者合起来恰好刻画"`next` 位于某条 `start -> goal` 最短路上", 因此沿紧边贪心
    /// 前行一定能走完一条最短路; 由于 `dist_to[next] == dist_to[current] - w` 且权重
    /// 非负, 每步 `dist_to` 不增。
    ///
    /// **tie-break 规则 (全序, 保证确定性)**: 在所有满足紧边判据的后继中取节点 `id`
    /// 字典序最小者, 因此等长最短路里返回字典序最小的那条, 且与 `petgraph` 的堆遍历
    /// 顺序无关。
    ///
    /// 自环被跳过: 自环从不属于**简单**最短路, 跳过它既避免自环导致原地打转, 也
    /// 符合最短路的通常定义。
    fn best_step(
        &self,
        current: NodeIndex,
        dist_from: &HashMap<NodeIndex, f32>,
        dist_to: &HashMap<NodeIndex, f32>,
    ) -> Option<(NodeIndex, f32)> {
        let mut best: Option<(NodeIndex, f32)> = None;
        for edge in self.graph.edges_directed(current, Outgoing) {
            let next = edge.target();
            if next == current {
                continue;
            }
            let weight = *edge.weight();
            let (Some(&from_current), Some(&from_next)) =
                (dist_from.get(&current), dist_from.get(&next))
            else {
                continue;
            };
            let (Some(&to_current), Some(&to_next)) = (dist_to.get(&current), dist_to.get(&next))
            else {
                continue;
            };
            if (from_next - (from_current + weight)).abs() > SHORTEST_PATH_TOLERANCE {
                continue;
            }
            if (to_current - (weight + to_next)).abs() > SHORTEST_PATH_TOLERANCE {
                continue;
            }
            let better = match &best {
                None => true,
                Some((chosen, _)) => self.graph[next] < self.graph[*chosen],
            };
            if better {
                best = Some((next, weight));
            }
        }
        best
    }
}

impl GraphProvider for PetgraphGraphProvider {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn neighbors(&self, node: &str) -> ProviderResult<Vec<GraphEdge>> {
        let handle = Self::resolve(&self.index, node)?;
        let mut edges: Vec<GraphEdge> = self
            .graph
            .edges_directed(handle, Outgoing)
            .map(|edge| {
                GraphEdge::new(
                    self.graph[edge.source()].clone(),
                    self.graph[edge.target()].clone(),
                    *edge.weight(),
                )
            })
            .collect();
        edges.sort_by(|a, b| {
            a.to.cmp(&b.to)
                .then_with(|| a.weight.partial_cmp(&b.weight).unwrap_or(Ordering::Equal))
        });
        Ok(edges)
    }

    fn shortest_path(&self, from: &str, to: &str) -> ProviderResult<Option<Vec<String>>> {
        let start = Self::resolve(&self.index, from)?;
        let goal = Self::resolve(&self.index, to)?;
        if start == goal {
            return Ok(Some(vec![self.graph[start].clone()]));
        }

        // 在 `Reversed` 上从 `goal` 出发, 得到每个节点**到 goal** 的最短距离表。
        let dist_to = dijkstra(Reversed(&self.graph), goal, None, |edge| *edge.weight());
        if !dist_to.contains_key(&start) {
            return Ok(None);
        }
        let dist_from = dijkstra(&self.graph, start, None, |edge| *edge.weight());

        let mut path = vec![self.graph[start].clone()];
        let mut current = start;
        while current != goal {
            // 防御: 简单最短路不会重复访问节点, 超过节点数说明图数据异常。
            if path.len() > self.graph.node_count() {
                return Ok(None);
            }
            let Some((next, _)) = self.best_step(current, &dist_from, &dist_to) else {
                return Ok(None);
            };
            path.push(self.graph[next].clone());
            current = next;
        }
        Ok(Some(path))
    }
}

// ============================================================
// 单元测试
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use uai_core::providers::MeshSummary;

    // 第三方替身实现 —— 用来证明 `LlmProvider` 对象安全, 且第三方实现可即插即用。
    // 手写而非 `mockall::mock!`: 该替身只有一个固定行为, 手写更直白, 也不依赖宏展开。
    struct StubLlm {
        model_id: &'static str,
    }

    impl StubLlm {
        fn new() -> Self {
            Self {
                model_id: "stub-model-v1",
            }
        }
    }

    // `LlmProvider::name` 声明为 `fn name(&self) -> &str` (生命周期绑定 `self`),
    // trait 实现的签名不能收窄为 `&'static str`, 因此这里必须豁免该 lint。
    #[allow(clippy::unnecessary_literal_bound)]
    impl LlmProvider for StubLlm {
        fn name(&self) -> &str {
            "stub-llm"
        }

        fn infer_joints(&self, req: &InferenceRequest) -> ProviderResult<InferenceResponse> {
            Ok(InferenceResponse::new(
                vec![JointProposal::new(
                    "stub_joint",
                    req.mesh_summary.bounds_min,
                    1.0,
                    "produced by the test double",
                )],
                self.model_id,
            ))
        }
    }

    fn sample_request() -> InferenceRequest {
        InferenceRequest::new(
            MeshSummary::new(8, 12, [-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]),
            7,
        )
    }

    fn unit_cube() -> AabbLike {
        AabbLike::new([-1.0, -1.0, -1.0], [1.0, 1.0, 1.0])
    }

    fn assert_invalid_request<T>(result: &ProviderResult<T>) {
        let Err(error) = result else {
            panic!("expected ProviderError::InvalidRequest, got Ok")
        };
        assert_eq!(error.code(), "UAI-E-3002");
        assert_eq!(
            error.category(),
            uai_core::providers::ProviderErrorCategory::Request
        );
    }

    // ---------------- MockLlmProvider ----------------

    #[test]
    fn llm_is_deterministic_across_repeated_calls() {
        let provider = MockLlmProvider::new(7);
        let request = sample_request();
        let first = provider
            .infer_joints(&request)
            .expect("first inference succeeds");
        let second = provider
            .infer_joints(&request)
            .expect("second inference succeeds");
        assert_eq!(first, second);
    }

    #[test]
    fn llm_is_deterministic_across_instances() {
        let request = sample_request();
        let a = MockLlmProvider::new(7)
            .infer_joints(&request)
            .expect("instance a succeeds");
        let b = MockLlmProvider::new(7)
            .infer_joints(&request)
            .expect("instance b succeeds");
        assert_eq!(a, b);
    }

    #[test]
    fn llm_output_changes_with_seed_and_with_mesh() {
        let request = sample_request();
        let base = MockLlmProvider::new(7)
            .infer_joints(&request)
            .expect("base inference succeeds");
        let other_seed = MockLlmProvider::new(8)
            .infer_joints(&request)
            .expect("seed 8 inference succeeds");
        assert_ne!(base, other_seed, "seed must influence the output");

        let bigger_mesh = InferenceRequest::new(
            MeshSummary::new(80, 120, [-2.0, -2.0, -2.0], [2.0, 2.0, 2.0]),
            7,
        );
        let other_mesh = MockLlmProvider::new(7)
            .infer_joints(&bigger_mesh)
            .expect("bigger mesh inference succeeds");
        assert_ne!(base, other_mesh, "mesh summary must influence the output");
    }

    #[test]
    fn llm_proposals_are_well_formed_and_inside_bounds() {
        let response = MockLlmProvider::new(3)
            .infer_joints(&sample_request())
            .expect("inference succeeds");
        assert_eq!(response.model_id, PROCEDURAL_MODEL_ID);
        assert_eq!(response.proposals.len(), PROCEDURAL_PROPOSAL_COUNT);

        let bounds = sample_request().mesh_summary;
        let mut labels: Vec<&str> = Vec::new();
        for proposal in &response.proposals {
            assert!(
                (0.5..=1.0).contains(&proposal.confidence),
                "confidence out of range: {}",
                proposal.confidence
            );
            assert!(
                !proposal.rationale.is_empty(),
                "rationale must not be empty"
            );
            for axis in 0..3 {
                assert!(
                    proposal.position[axis] >= bounds.bounds_min[axis]
                        && proposal.position[axis] <= bounds.bounds_max[axis],
                    "proposal {} escaped bounds on axis {axis}",
                    proposal.label
                );
            }
            labels.push(&proposal.label);
        }
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(
            labels.len(),
            PROCEDURAL_PROPOSAL_COUNT,
            "labels must be unique"
        );
    }

    #[rstest]
    #[case::no_vertices_no_triangles(0, 0)]
    #[case::vertices_but_no_triangles(8, 0)]
    fn llm_rejects_mesh_without_triangles(
        #[case] vertex_count: usize,
        #[case] triangle_count: usize,
    ) {
        let request = InferenceRequest::new(
            MeshSummary::new(
                vertex_count,
                triangle_count,
                [0.0, 0.0, 0.0],
                [1.0, 1.0, 1.0],
            ),
            1,
        );
        assert_invalid_request(&MockLlmProvider::new(1).infer_joints(&request));
    }

    #[test]
    fn llm_rejects_non_finite_bounds() {
        let request = InferenceRequest::new(
            MeshSummary::new(4, 4, [0.0, 0.0, f32::NAN], [1.0, 1.0, 1.0]),
            1,
        );
        assert_invalid_request(&MockLlmProvider::new(1).infer_joints(&request));
    }

    const FIXTURE_YAML: &str = r"
- name: hips
  model_id: mock-llm-yaml-v1
  proposals:
    - label: joint_hip
      position: [0.0, 1.0, 0.0]
      confidence: 0.9
      rationale: canned hip fixture
- name: knees
  model_id: mock-llm-yaml-v2
  proposals:
    - label: joint_knee_left
      position: [-0.2, 0.5, 0.0]
      confidence: 0.8
      rationale: canned knee fixture
    - label: joint_knee_right
      position: [0.2, 0.5, 0.0]
      confidence: 0.8
      rationale: canned knee fixture
";

    #[test]
    fn llm_yaml_fixture_mode_is_used_and_stable() {
        let provider = MockLlmProvider::from_yaml(FIXTURE_YAML).expect("YAML parses");
        assert!(!provider.is_procedural());
        assert_eq!(provider.fixture_count(), 2);
        assert_eq!(provider.name(), MockLlmProvider::NAME);

        let request = sample_request();
        let first = provider
            .infer_joints(&request)
            .expect("fixture inference succeeds");
        let second = provider
            .infer_joints(&request)
            .expect("fixture inference succeeds");
        assert_eq!(first, second, "fixture selection must be stable");
        assert!(
            first.model_id == "mock-llm-yaml-v1" || first.model_id == "mock-llm-yaml-v2",
            "unexpected model_id: {}",
            first.model_id
        );
        assert!(!first.proposals.is_empty());
        assert!(first
            .proposals
            .iter()
            .all(|p| p.rationale.starts_with("canned")));
    }

    #[test]
    fn llm_yaml_parse_error_is_reported_as_invalid_request() {
        assert_invalid_request(&MockLlmProvider::from_yaml("this: is: not: a: list"));
    }

    #[test]
    fn llm_yaml_empty_list_is_rejected() {
        assert_invalid_request(&MockLlmProvider::from_yaml("[]"));
    }

    #[test]
    fn llm_trait_is_object_safe_and_swappable() {
        fn run(provider: &dyn LlmProvider, request: &InferenceRequest) -> ProviderResult<String> {
            provider.infer_joints(request).map(|r| r.model_id)
        }

        let request = sample_request();
        let real = MockLlmProvider::new(7);
        let stub = StubLlm::new();

        assert_eq!(
            run(&real, &request).expect("real mock"),
            PROCEDURAL_MODEL_ID
        );
        assert_eq!(run(&stub, &request).expect("stub"), "stub-model-v1");
        assert_eq!(stub.name(), "stub-llm");
        assert_eq!(
            LlmProvider::name(&real),
            MockLlmProvider::NAME,
            "provider reports its own name"
        );
    }

    // ---------------- MockPhysicsProvider ----------------

    fn unit_quaternion() -> [f32; 4] {
        [0.0, 0.0, 0.0, 1.0]
    }

    #[test]
    fn physics_accepts_pose_inside_bounds() {
        let provider = MockPhysicsProvider::new();
        let pose = Pose::new("joint_hip", [0.5, -0.25, 0.75], unit_quaternion());
        let report = provider
            .validate_pose(&pose, &unit_cube())
            .expect("validation succeeds");
        assert!(report.is_valid);
        assert_eq!(report.violations.len(), 0);
        assert!(report.penetration_depth.abs() < 1.0e-6);
    }

    #[rstest]
    #[case::beyond_positive_x([2.0, 0.0, 0.0], 1.0)]
    #[case::beyond_negative_y([0.0, -2.5, 0.0], 1.5)]
    #[case::beyond_positive_z([0.0, 0.0, 1.875], 0.875)]
    fn physics_flags_out_of_bounds_with_penetration_depth(
        #[case] position: [f32; 3],
        #[case] expected_depth: f32,
    ) {
        let provider = MockPhysicsProvider::new();
        let pose = Pose::new("joint_hip", position, unit_quaternion());
        let report = provider
            .validate_pose(&pose, &unit_cube())
            .expect("validation succeeds");
        assert!(!report.is_valid, "out of bounds pose must be invalid");
        assert_eq!(report.violations.len(), 1);
        assert!(report.violations[0].contains("escapes world bounds"));
        assert!((report.penetration_depth - expected_depth).abs() < 1.0e-6);
    }

    #[test]
    fn physics_flags_degenerate_rotation() {
        let provider = MockPhysicsProvider::new();
        let pose = Pose::new("joint_hip", [0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0]);
        let report = provider
            .validate_pose(&pose, &unit_cube())
            .expect("validation succeeds");
        assert!(!report.is_valid);
        assert!(report.violations[0].contains("degenerate"));
        assert!(report.penetration_depth.abs() < 1.0e-6, "depth stays 0");
    }

    #[test]
    fn physics_flags_non_unit_rotation() {
        let provider = MockPhysicsProvider::new();
        let pose = Pose::new("joint_hip", [0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 2.0]);
        let report = provider
            .validate_pose(&pose, &unit_cube())
            .expect("validation succeeds");
        assert!(!report.is_valid);
        assert!(report.violations[0].contains("not unit length"));
    }

    #[test]
    fn physics_reports_both_violations_together() {
        let provider = MockPhysicsProvider::new();
        let pose = Pose::new("joint_hip", [5.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0]);
        let report = provider
            .validate_pose(&pose, &unit_cube())
            .expect("validation succeeds");
        assert!(!report.is_valid);
        assert_eq!(report.violations.len(), 2, "bounds and rotation both fail");
        assert!((report.penetration_depth - 4.0).abs() < 1.0e-6);
    }

    #[test]
    fn physics_is_deterministic() {
        let provider = MockPhysicsProvider::new();
        let pose = Pose::new("joint_knee", [1.4, 0.0, 0.0], [0.0, 0.0, 0.0, 1.01]);
        let first = provider
            .validate_pose(&pose, &unit_cube())
            .expect("first validation succeeds");
        let second = provider
            .validate_pose(&pose, &unit_cube())
            .expect("second validation succeeds");
        assert_eq!(first, second);
    }

    #[test]
    fn physics_config_widens_rotation_tolerance() {
        let strict = MockPhysicsProvider::new();
        let lenient = MockPhysicsProvider::with_config(MockPhysicsConfig {
            rotation_norm_tolerance: 0.1,
            penetration_epsilon: 1.0e-6,
        });
        let pose = Pose::new("joint_hip", [0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.05]);
        assert!(
            !strict
                .validate_pose(&pose, &unit_cube())
                .expect("strict validation succeeds")
                .is_valid
        );
        assert!(
            lenient
                .validate_pose(&pose, &unit_cube())
                .expect("lenient validation succeeds")
                .is_valid
        );
        assert!((lenient.config().rotation_norm_tolerance - 0.1).abs() < 1.0e-6);
    }

    #[test]
    fn physics_rejects_malformed_input() {
        let provider = MockPhysicsProvider::new();
        let blank_id = Pose::new("   ", [0.0; 3], unit_quaternion());
        assert_invalid_request(&provider.validate_pose(&blank_id, &unit_cube()));

        let degenerate_bounds = AabbLike::new([1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
        let pose = Pose::new("joint_hip", [0.0; 3], unit_quaternion());
        assert_invalid_request(&provider.validate_pose(&pose, &degenerate_bounds));

        let nan_pose = Pose::new("joint_hip", [f32::NAN, 0.0, 0.0], unit_quaternion());
        assert_invalid_request(&provider.validate_pose(&nan_pose, &unit_cube()));
    }

    // ---------------- InMemoryVectorProvider ----------------

    fn seeded_vector() -> InMemoryVectorProvider {
        let provider = InMemoryVectorProvider::new();
        provider
            .upsert("near", &[0.0, 0.0, 0.0])
            .expect("upsert near");
        provider
            .upsert("mid", &[1.0, 0.0, 0.0])
            .expect("upsert mid");
        provider
            .upsert("far", &[5.0, 0.0, 0.0])
            .expect("upsert far");
        provider
    }

    #[test]
    fn vector_search_orders_by_distance_then_id() {
        let provider = seeded_vector();
        let hits = provider
            .search(&[0.0, 0.0, 0.0], 3)
            .expect("search succeeds");
        let ids: Vec<&str> = hits.iter().map(|hit| hit.id.as_str()).collect();
        assert_eq!(ids, vec!["near", "mid", "far"]);
        assert!(hits[0].score.abs() < 1.0e-6);
        assert!((hits[1].score - 1.0).abs() < 1.0e-6);
        assert!((hits[2].score - 5.0).abs() < 1.0e-6);
    }

    #[test]
    fn vector_search_breaks_ties_by_id_not_insertion_order() {
        let provider = InMemoryVectorProvider::new();
        // 先插 "b" 再插 "a", 两者到查询的距离完全相同。
        provider.upsert("b", &[1.0]).expect("upsert b");
        provider.upsert("a", &[-1.0]).expect("upsert a");
        let hits = provider.search(&[0.0], 2).expect("search succeeds");
        let ids: Vec<&str> = hits.iter().map(|hit| hit.id.as_str()).collect();
        assert_eq!(ids, vec!["a", "b"], "ties must resolve by id");
        assert!((hits[0].score - 1.0).abs() < 1.0e-6);
        assert!((hits[0].score - hits[1].score).abs() < 1.0e-6);
    }

    #[rstest]
    #[case::k_zero(0, 0)]
    #[case::k_equals_len(3, 3)]
    #[case::k_beyond_len(99, 3)]
    fn vector_search_clamps_k(#[case] k: usize, #[case] expected_hits: usize) {
        let provider = seeded_vector();
        let hits = provider
            .search(&[0.0, 0.0, 0.0], k)
            .expect("search succeeds");
        assert_eq!(hits.len(), expected_hits);
    }

    #[test]
    fn vector_search_on_empty_store_returns_empty() {
        let provider = InMemoryVectorProvider::new();
        assert!(provider.is_empty());
        assert_eq!(provider.dimension(), None);
        let hits = provider.search(&[1.0, 2.0], 5).expect("search succeeds");
        assert!(
            hits.is_empty(),
            "no dimension is locked yet, so no mismatch"
        );
    }

    #[test]
    fn vector_rejects_dimension_mismatch() {
        let provider = InMemoryVectorProvider::new();
        provider.upsert("a", &[1.0, 2.0]).expect("upsert a");
        assert_eq!(provider.dimension(), Some(2));
        assert_invalid_request(&provider.upsert("b", &[1.0, 2.0, 3.0]));
        assert_invalid_request(&provider.search(&[1.0], 1));
        assert!(!provider.contains("b"), "rejected upsert must not land");
    }

    #[test]
    fn vector_rejects_empty_and_non_finite_input() {
        let provider = InMemoryVectorProvider::new();
        assert_invalid_request(&provider.upsert("", &[1.0]));
        assert_invalid_request(&provider.upsert("a", &[]));
        assert_invalid_request(&provider.upsert("a", &[f32::INFINITY]));
        assert_invalid_request(&provider.search(&[], 1));
        assert_invalid_request(&provider.search(&[f32::NAN], 1));
    }

    #[test]
    fn vector_len_tracks_upserts_and_replacement() {
        let provider = InMemoryVectorProvider::new();
        assert_eq!(provider.len(), 0);
        assert!(provider.is_empty());
        provider.upsert("a", &[1.0, 0.0]).expect("upsert a");
        provider.upsert("b", &[0.0, 1.0]).expect("upsert b");
        assert_eq!(provider.len(), 2);
        assert!(!provider.is_empty());
        provider.upsert("a", &[2.0, 2.0]).expect("replace a");
        assert_eq!(provider.len(), 2, "upsert replaces, never appends");
        assert!(provider.contains("a"));
        assert!(!provider.contains("zzz"));
        let hits = provider.search(&[2.0, 2.0], 1).expect("search succeeds");
        assert_eq!(hits[0].id, "a");
        assert!(hits[0].score.abs() < 1.0e-6);
    }

    #[test]
    fn vector_search_is_deterministic_across_calls() {
        let provider = seeded_vector();
        let first = provider.search(&[0.2, 0.0, 0.0], 3).expect("first search");
        let second = provider.search(&[0.2, 0.0, 0.0], 3).expect("second search");
        assert_eq!(first, second);
    }

    // ---------------- PetgraphGraphProvider ----------------

    fn node(id: &str) -> GraphNode {
        GraphNode::new(id, format!("label-{id}"))
    }

    fn chain() -> PetgraphGraphProvider {
        PetgraphGraphProvider::new(
            &[node("a"), node("b"), node("c")],
            &[GraphEdge::new("a", "b", 1.0), GraphEdge::new("b", "c", 2.0)],
        )
        .expect("chain graph builds")
    }

    #[test]
    fn graph_neighbors_are_sorted_and_exclude_incoming() {
        let provider = chain();
        assert_eq!(provider.node_count(), 3);
        assert_eq!(provider.edge_count(), 2);
        let neighbors = provider.neighbors("b").expect("neighbors of b");
        assert_eq!(neighbors.len(), 1);
        assert_eq!(neighbors[0].from, "b");
        assert_eq!(neighbors[0].to, "c");
        assert!((neighbors[0].weight - 2.0).abs() < 1.0e-6);
        assert!(provider
            .neighbors("c")
            .expect("c has no outgoing edges")
            .is_empty());
    }

    #[test]
    fn graph_neighbors_sort_by_target_then_weight() {
        let provider = PetgraphGraphProvider::new(
            &[node("a"), node("b"), node("c")],
            &[
                GraphEdge::new("a", "c", 5.0),
                GraphEdge::new("a", "b", 1.0),
                GraphEdge::new("a", "b", 0.5),
            ],
        )
        .expect("graph builds");
        let neighbors = provider.neighbors("a").expect("neighbors of a");
        let targets: Vec<&str> = neighbors.iter().map(|e| e.to.as_str()).collect();
        assert_eq!(targets, vec!["b", "b", "c"]);
        assert!((neighbors[0].weight - 0.5).abs() < 1.0e-6);
        assert!((neighbors[1].weight - 1.0).abs() < 1.0e-6);
    }

    #[test]
    fn graph_rejects_unknown_nodes() {
        let provider = chain();
        assert_invalid_request(&provider.neighbors("zzz"));
        assert_invalid_request(&provider.shortest_path("zzz", "a"));
        assert_invalid_request(&provider.shortest_path("a", "zzz"));
    }

    #[test]
    fn graph_empty_rejects_every_query() {
        let provider = PetgraphGraphProvider::new(&[], &[]).expect("empty graph builds");
        assert_eq!(provider.node_count(), 0);
        assert_invalid_request(&provider.neighbors("a"));
        assert_invalid_request(&provider.shortest_path("a", "a"));
    }

    #[test]
    fn graph_shortest_path_finds_multi_hop_route() {
        let provider = chain();
        let path = provider
            .shortest_path("a", "c")
            .expect("path lookup succeeds")
            .expect("a and c are connected");
        assert_eq!(path, vec!["a", "b", "c"]);
    }

    #[test]
    fn graph_shortest_path_from_node_to_itself_is_single_element() {
        let provider = chain();
        let path = provider
            .shortest_path("b", "b")
            .expect("path lookup succeeds")
            .expect("b reaches itself");
        assert_eq!(path, vec!["b"]);
    }

    #[test]
    fn graph_disconnected_pair_returns_none() {
        let provider =
            PetgraphGraphProvider::new(&[node("a"), node("b")], &[GraphEdge::new("a", "a", 1.0)])
                .expect("graph builds");
        assert!(provider
            .shortest_path("a", "b")
            .expect("path lookup succeeds")
            .is_none());
    }

    #[test]
    fn graph_self_loop_appears_in_neighbors_and_does_not_block_paths() {
        let provider = PetgraphGraphProvider::new(
            &[node("a"), node("b")],
            &[GraphEdge::new("a", "a", 0.0), GraphEdge::new("a", "b", 1.0)],
        )
        .expect("graph builds");
        let neighbors = provider.neighbors("a").expect("neighbors of a");
        assert_eq!(neighbors.len(), 2, "self-loop is reported as a neighbor");
        assert!(neighbors
            .iter()
            .any(|edge| edge.from == "a" && edge.to == "a"));
        let path = provider
            .shortest_path("a", "b")
            .expect("path lookup succeeds")
            .expect("a reaches b");
        assert_eq!(
            path,
            vec!["a", "b"],
            "self-loop must not appear in the path"
        );
    }

    #[test]
    fn graph_equal_cost_paths_pick_lexicographically_smallest() {
        let provider = PetgraphGraphProvider::new(
            &[node("a"), node("b"), node("c"), node("d")],
            &[
                GraphEdge::new("a", "b", 1.0),
                GraphEdge::new("b", "d", 1.0),
                GraphEdge::new("a", "c", 1.0),
                GraphEdge::new("c", "d", 1.0),
            ],
        )
        .expect("graph builds");
        let expected = vec!["a", "b", "d"];
        for _ in 0..5 {
            let path = provider
                .shortest_path("a", "d")
                .expect("path lookup succeeds")
                .expect("a reaches d");
            assert_eq!(path, expected, "tie-break must be stable across calls");
        }
    }

    #[test]
    fn graph_rejects_malformed_construction() {
        assert_invalid_request(&PetgraphGraphProvider::new(&[node("a"), node("a")], &[]));
        assert_invalid_request(&PetgraphGraphProvider::new(&[node("  ")], &[]));
        assert_invalid_request(&PetgraphGraphProvider::new(
            &[node("a")],
            &[GraphEdge::new("a", "ghost", 1.0)],
        ));
        assert_invalid_request(&PetgraphGraphProvider::new(
            &[node("a"), node("b")],
            &[GraphEdge::new("a", "b", -1.0)],
        ));
        assert_invalid_request(&PetgraphGraphProvider::new(
            &[node("a"), node("b")],
            &[GraphEdge::new("a", "b", f32::NAN)],
        ));
    }

    #[test]
    fn graph_all_providers_are_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<MockLlmProvider>();
        assert_send_sync::<MockPhysicsProvider>();
        assert_send_sync::<InMemoryVectorProvider>();
        assert_send_sync::<PetgraphGraphProvider>();
        assert_send_sync::<MockPhysicsConfig>();
        assert_send_sync::<LlmFixture>();
    }
}
