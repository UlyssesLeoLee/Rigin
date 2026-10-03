//! # Provider 抽象 (Phase 51-58)
//!
//! 本模块定义 UAI 与 4 类外部能力之间的**唯一接缝**: LLM 推理 / 物理验证 /
//! 向量检索 / 图查询。模块内容只有 trait 定义与跨边界的**值类型**, 不含任何
//! 外部依赖的运行时实现 —— 实现见 `uai-mock-providers` (确定性 Mock) 与后续的
//! 真实 Provider crate。
//!
//! ## 设计原则
//!
//! - **对象安全**: 4 个 trait 均可写成 `&dyn T` / `Arc<dyn T>`, 便于 Pipeline 在
//!   运行期替换实现。
//! - **`Send + Sync`**: 供 Pipeline 的并行阶段跨线程共享同一份 Provider。
//! - **同步**: `PoC` 阶段不引入异步运行时; 真实的网络 Provider 由实现侧自行阻塞,
//!   V1+ 再考虑异步 trait。
//! - **值类型自包含**: 边界 IO 类型在此定义, **不依赖** `mesh` / `topology` /
//!   `evidence` / `joint` / `skeleton` / `pipeline` 等领域模块, 避免 Provider 边界与
//!   领域模型互相锁死。领域类型到本模块类型的转换留给集成层。
//! - **确定性契约**: 同一输入必须给出同一输出; 涉及顺序的输出 (检索命中、图邻居)
//!   必须由实现显式定义 tie-break 规则, 以保证跨平台、跨运行可复现。
//!
//! ## 错误面
//!
//! Provider 边界统一返回 [`ProviderResult`], 其错误类型 [`ProviderError`] 与顶层
//! [`crate::error::UaiError`] 分离: 前者描述"外部能力调用失败", 后者描述"领域计算
//! 失败"。两者的错误码段不同 (3xxx 与 1xxx / 2xxx / 4xxx / 5xxx / 9xxx), 是否合并
//! 由集成轮次决定。
//!
//! ## 示例
//!
//! ```
//! use uai_core::providers::{AabbLike, MeshSummary, Pose};
//!
//! let bounds = AabbLike::new([-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]);
//! assert!(bounds.contains(&[0.0, 0.0, 0.0]));
//! assert!(!bounds.contains(&[2.0, 0.0, 0.0]));
//! assert!((bounds.penetration_depth(&[2.0, 0.0, 0.0]) - 1.0).abs() < 1.0e-6);
//!
//! let summary = MeshSummary::new(8, 12, [0.0, 0.0, 0.0], [2.0, 4.0, 6.0]);
//! assert_eq!(summary.extent(), [2.0, 4.0, 6.0]);
//!
//! let pose = Pose::new("joint_hip", [0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]);
//! assert_eq!(pose.joint_id, "joint_hip");
//! ```

use serde::{Deserialize, Serialize};
use thiserror::Error;

// ============================================================
// 错误面
// ============================================================

/// Provider 边界的错误大类。
///
/// 与 [`crate::error::ErrorCategory`] 平行但更细: 顶层 `ErrorCategory::Provider`
/// 只表明"错误来自 Provider 调用", 本枚举进一步区分**调用方能否通过重试恢复**。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProviderErrorCategory {
    /// 依赖不可用: 连接被拒 / 熔断打开 / 内部锁中毒。调用方应退避重试或降级。
    Availability,
    /// 请求非法: 参数越界 / 维度不匹配 / 引用了不存在的节点。重试无意义。
    Request,
    /// 调用超时。可重试。
    Time,
}

/// Provider 边界统一错误类型。
///
/// 错误码落在 `UAI-ERR-001` 的 3xxx "Provider 调用" 段。顶层
/// [`crate::error::UaiError`] 刻意**不**登记这三个变体: Provider 边界错误由本类型
/// 独立承载, 是否并入顶层错误枚举留待集成轮次决定。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProviderError {
    /// [UAI-E-3001] 外部依赖不可用
    #[error("[UAI-E-3001] provider unavailable: {provider}: {reason}")]
    Unavailable {
        /// 报告错误的 Provider 名称。
        provider: &'static str,
        /// 人类可读的失败原因。
        reason: String,
    },

    /// [UAI-E-3002] 请求本身不合法
    #[error("[UAI-E-3002] invalid request: {provider}: {reason}")]
    InvalidRequest {
        /// 报告错误的 Provider 名称。
        provider: &'static str,
        /// 人类可读的失败原因。
        reason: String,
    },

    /// [UAI-E-3003] 调用超时
    #[error("[UAI-E-3003] provider timeout: {provider} after {elapsed_ms}ms")]
    Timeout {
        /// 报告错误的 Provider 名称。
        provider: &'static str,
        /// 已等待的毫秒数。
        elapsed_ms: u64,
    },
}

impl ProviderError {
    /// 错误大类 —— 决定调用方是否值得重试。
    pub fn category(&self) -> ProviderErrorCategory {
        match self {
            Self::Unavailable { .. } => ProviderErrorCategory::Availability,
            Self::InvalidRequest { .. } => ProviderErrorCategory::Request,
            Self::Timeout { .. } => ProviderErrorCategory::Time,
        }
    }

    /// 稳定错误码字符串 (如 `"UAI-E-3001"`)。
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unavailable { .. } => "UAI-E-3001",
            Self::InvalidRequest { .. } => "UAI-E-3002",
            Self::Timeout { .. } => "UAI-E-3003",
        }
    }

    /// 报告错误的 Provider 名称。
    pub fn provider(&self) -> &'static str {
        match self {
            Self::Unavailable { provider, .. }
            | Self::InvalidRequest { provider, .. }
            | Self::Timeout { provider, .. } => provider,
        }
    }
}

/// Provider 边界的 [`Result`] 便利类型。
pub type ProviderResult<T> = std::result::Result<T, ProviderError>;

// ============================================================
// 值类型
// ============================================================

/// 网格轻量摘要 —— Provider 边界不需要完整网格, 只需规模与包围盒。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MeshSummary {
    /// 顶点数。
    pub vertex_count: usize,
    /// 三角面数。
    pub triangle_count: usize,
    /// 包围盒最小角 `(x, y, z)`。
    pub bounds_min: [f32; 3],
    /// 包围盒最大角 `(x, y, z)`。
    pub bounds_max: [f32; 3],
}

impl MeshSummary {
    /// 由顶点数、三角面数与包围盒构造摘要。
    pub fn new(
        vertex_count: usize,
        triangle_count: usize,
        bounds_min: [f32; 3],
        bounds_max: [f32; 3],
    ) -> Self {
        Self {
            vertex_count,
            triangle_count,
            bounds_min,
            bounds_max,
        }
    }

    /// 是否不含任何几何 (顶点与三角面同时为 0)。
    pub fn is_empty(&self) -> bool {
        self.vertex_count == 0 && self.triangle_count == 0
    }

    /// 包围盒在各轴上的跨度。
    pub fn extent(&self) -> [f32; 3] {
        let mut span = [0.0_f32; 3];
        for (slot, (&lo, &hi)) in span
            .iter_mut()
            .zip(self.bounds_min.iter().zip(self.bounds_max.iter()))
        {
            *slot = hi - lo;
        }
        span
    }

    /// 转成 Provider 边界的 [`AabbLike`]。
    pub fn aabb(&self) -> AabbLike {
        AabbLike::new(self.bounds_min, self.bounds_max)
    }
}

/// 轴对齐包围盒 —— Provider 边界的通用 AABB 表达。
///
/// 字段语义与 `crate::mesh::Aabb` 一致, 但**独立定义**以保持本模块自包含。
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct AabbLike {
    /// 最小角 `(x, y, z)`。
    pub min: [f32; 3],
    /// 最大角 `(x, y, z)`。
    pub max: [f32; 3],
}

impl AabbLike {
    /// 由最小角与最大角构造包围盒。
    pub fn new(min: [f32; 3], max: [f32; 3]) -> Self {
        Self { min, max }
    }

    /// 是否为退化盒 (存在 `min > max` 的轴)。
    pub fn is_degenerate(&self) -> bool {
        self.min
            .iter()
            .zip(self.max.iter())
            .any(|(&lo, &hi)| lo > hi)
    }

    /// 各分量是否均为有限值。
    pub fn is_finite(&self) -> bool {
        self.min
            .iter()
            .chain(self.max.iter())
            .all(|v| v.is_finite())
    }

    /// 点是否落在盒内 (边界视为在内)。
    pub fn contains(&self, point: &[f32; 3]) -> bool {
        self.penetration_depth(point) <= 0.0
    }

    /// 点穿透盒的深度; 完全在盒内时为 `0.0`。
    ///
    /// 取各轴溢出量的最大值, 因此返回值恒 `>= 0.0`。
    pub fn penetration_depth(&self, point: &[f32; 3]) -> f32 {
        let mut worst = 0.0_f32;
        for ((&lo, &hi), &p) in self.min.iter().zip(self.max.iter()).zip(point.iter()) {
            let overflow = (lo - p).max(p - hi);
            if overflow > worst {
                worst = overflow;
            }
        }
        worst
    }
}

/// LLM 关节推理请求。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InferenceRequest {
    /// 待分析网格的摘要。
    pub mesh_summary: MeshSummary,
    /// 采样种子 —— 实现必须将其纳入输出, 以保证同一请求可复现。
    pub seed: u64,
}

impl InferenceRequest {
    /// 由网格摘要与采样种子构造请求。
    pub fn new(mesh_summary: MeshSummary, seed: u64) -> Self {
        Self { mesh_summary, seed }
    }
}

/// 单个关节假设。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct JointProposal {
    /// 关节标签 (如 `"joint_hip_center"`)。
    pub label: String,
    /// 世界坐标位置。
    pub position: [f32; 3],
    /// 置信度, 约定落在 `[0.0, 1.0]`。
    pub confidence: f32,
    /// 可读的推断依据, 供人工审计。
    pub rationale: String,
}

impl JointProposal {
    /// 由标签、位置、置信度与依据构造一个关节假设。
    pub fn new(
        label: impl Into<String>,
        position: [f32; 3],
        confidence: f32,
        rationale: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            position,
            confidence,
            rationale: rationale.into(),
        }
    }
}

/// LLM 关节推理响应。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InferenceResponse {
    /// 关节假设列表; 实现必须给出确定的顺序。
    pub proposals: Vec<JointProposal>,
    /// 产出该结果的模型标识, 供日志与复现定位。
    pub model_id: String,
}

impl InferenceResponse {
    /// 由假设列表与模型标识构造响应。
    pub fn new(proposals: Vec<JointProposal>, model_id: impl Into<String>) -> Self {
        Self {
            proposals,
            model_id: model_id.into(),
        }
    }
}

/// 单个关节的世界姿态。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    /// 关节标识。
    pub joint_id: String,
    /// 世界坐标位置。
    pub position: [f32; 3],
    /// 四元数旋转 `(x, y, z, w)`, 约定为单位四元数。
    pub rotation: [f32; 4],
}

impl Pose {
    /// 由关节标识、位置与四元数旋转构造姿态。
    pub fn new(joint_id: impl Into<String>, position: [f32; 3], rotation: [f32; 4]) -> Self {
        Self {
            joint_id: joint_id.into(),
            position,
            rotation,
        }
    }

    /// 四元数模长。零四元数返回 `0.0`, 因此可据此判退化。
    pub fn rotation_norm(&self) -> f32 {
        let [x, y, z, w] = self.rotation;
        x.mul_add(x, y.mul_add(y, z.mul_add(z, w * w))).sqrt()
    }
}

/// 物理验证结论。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PoseValidation {
    /// 姿态是否通过全部约束。
    pub is_valid: bool,
    /// 最大穿模深度; 位置完全合法时为 `0.0`。
    pub penetration_depth: f32,
    /// 被违反的约束描述, 合法时为空。
    pub violations: Vec<String>,
}

impl PoseValidation {
    /// 由合法性、穿模深度与违反项构造验证结论。
    pub fn new(is_valid: bool, penetration_depth: f32, violations: Vec<String>) -> Self {
        Self {
            is_valid,
            penetration_depth,
            violations,
        }
    }
}

/// 向量检索命中项。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VectorHit {
    /// 命中的向量 `id`。
    pub id: String,
    /// 距离分数, 约定**越小越近** (L2 距离)。
    pub score: f32,
}

impl VectorHit {
    /// 由 `id` 与距离分数构造命中项。
    pub fn new(id: impl Into<String>, score: f32) -> Self {
        Self {
            id: id.into(),
            score,
        }
    }
}

/// 图节点。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GraphNode {
    /// 节点唯一 `id`。
    pub id: String,
    /// 人类可读标签。
    pub label: String,
}

impl GraphNode {
    /// 由 `id` 与标签构造节点。
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// 图的有向边。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GraphEdge {
    /// 起点节点 `id`。
    pub from: String,
    /// 终点节点 `id`。
    pub to: String,
    /// 边权重, 约定有限且非负。
    pub weight: f32,
}

impl GraphEdge {
    /// 由起点、终点与权重构造边。
    pub fn new(from: impl Into<String>, to: impl Into<String>, weight: f32) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            weight,
        }
    }
}

// ============================================================
// Provider trait
// ============================================================

/// LLM 关节推理 Provider。
///
/// **确定性契约**: 同一 [`InferenceRequest`] 必须给出逐字节相同的
/// [`InferenceResponse`]。实现不得引入系统时间、随机数或未排序的哈希迭代。
pub trait LlmProvider: Send + Sync {
    /// Provider 名称, 用于日志与错误归属。
    fn name(&self) -> &str;

    /// 依据网格摘要生成关节假设。
    fn infer_joints(&self, req: &InferenceRequest) -> ProviderResult<InferenceResponse>;
}

/// 物理姿态验证 Provider。
///
/// **确定性契约**: 同一 `(Pose, AabbLike)` 必须给出逐字节相同的 [`PoseValidation`]。
pub trait PhysicsProvider: Send + Sync {
    /// Provider 名称, 用于日志与错误归属。
    fn name(&self) -> &str;

    /// 校验姿态是否落在世界包围盒内且旋转四元数合法。
    fn validate_pose(&self, pose: &Pose, world_bounds: &AabbLike)
        -> ProviderResult<PoseValidation>;
}

/// 向量检索 Provider。
///
/// **确定性契约**: `search` 的结果按 `(score, id)` 升序排列 —— 先按距离分数,
/// 分数相同时按 `id` 字典序, 以保证同分命中项的顺序稳定。
pub trait VectorProvider: Send + Sync {
    /// Provider 名称, 用于日志与错误归属。
    fn name(&self) -> &str;

    /// 写入或覆盖一条向量。
    ///
    /// 首次写入确定向量维度; 之后维度不一致的写入返回
    /// [`ProviderError::InvalidRequest`]。
    fn upsert(&self, id: &str, embedding: &[f32]) -> ProviderResult<()>;

    /// 检索距离 `query` 最近的至多 `k` 条向量。
    ///
    /// `k` 超过库存量时按库存量截断; `k == 0` 时返回空列表。
    fn search(&self, query: &[f32], k: usize) -> ProviderResult<Vec<VectorHit>>;

    /// 库存条目数。
    fn len(&self) -> usize;

    /// 库存是否为空。
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// 图查询 Provider。
///
/// **确定性契约**: [`GraphProvider::neighbors`] 的结果按 `(to, weight)` 排序;
/// [`GraphProvider::shortest_path`] 在存在多条等长最短路时, 返回节点 `id` 字典序
/// 最小的那条。
pub trait GraphProvider: Send + Sync {
    /// Provider 名称, 用于日志与错误归属。
    fn name(&self) -> &str;

    /// 查询节点的出边邻居。未知节点返回 [`ProviderError::InvalidRequest`]。
    fn neighbors(&self, node: &str) -> ProviderResult<Vec<GraphEdge>>;

    /// 查询从 `from` 到 `to` 的最短路径节点序列。
    ///
    /// 未知节点返回 [`ProviderError::InvalidRequest`]; 两点均已知但不可达时返回
    /// `Ok(None)`; `from == to` 时返回仅含该节点的单元素路径。
    fn shortest_path(&self, from: &str, to: &str) -> ProviderResult<Option<Vec<String>>>;
}

// ============================================================
// 单元测试
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    fn assert_std_error<E: std::error::Error + 'static>(_: &E) {}

    #[test]
    fn provider_error_display_format_is_stable() {
        let unavailable = ProviderError::Unavailable {
            provider: "mock-llm",
            reason: "connection refused".to_string(),
        };
        assert_eq!(
            unavailable.to_string(),
            "[UAI-E-3001] provider unavailable: mock-llm: connection refused"
        );

        let invalid = ProviderError::InvalidRequest {
            provider: "mock-vector",
            reason: "dimension mismatch".to_string(),
        };
        assert_eq!(
            invalid.to_string(),
            "[UAI-E-3002] invalid request: mock-vector: dimension mismatch"
        );

        let timeout = ProviderError::Timeout {
            provider: "mock-graph",
            elapsed_ms: 250,
        };
        assert_eq!(
            timeout.to_string(),
            "[UAI-E-3003] provider timeout: mock-graph after 250ms"
        );
    }

    #[rstest]
    #[case::unavailable(ProviderError::Unavailable { provider: "p", reason: "r".to_string() }, ProviderErrorCategory::Availability, "UAI-E-3001")]
    #[case::invalid(ProviderError::InvalidRequest { provider: "p", reason: "r".to_string() }, ProviderErrorCategory::Request, "UAI-E-3002")]
    #[case::timeout(ProviderError::Timeout { provider: "p", elapsed_ms: 7 }, ProviderErrorCategory::Time, "UAI-E-3003")]
    fn provider_error_categorisation_is_exhaustive(
        #[case] error: ProviderError,
        #[case] expected_category: ProviderErrorCategory,
        #[case] expected_code: &'static str,
    ) {
        assert_eq!(error.category(), expected_category);
        assert_eq!(error.code(), expected_code);
        assert_eq!(error.provider(), "p");
        assert_std_error(&error);
    }

    #[test]
    fn provider_error_equality_distinguishes_variants() {
        let base = ProviderError::Timeout {
            provider: "p",
            elapsed_ms: 1,
        };
        let longer = ProviderError::Timeout {
            provider: "p",
            elapsed_ms: 2,
        };
        assert_ne!(base, longer);
        assert_ne!(base.category(), ProviderErrorCategory::Request);
    }

    #[test]
    fn mesh_summary_reports_extent_and_aabb() {
        let summary = MeshSummary::new(8, 12, [-1.0, 0.0, 2.0], [1.0, 4.0, 5.0]);
        // 跨度用近似比较 (与本文件其余几何断言一致): `1.0 - (-1.0)` 之类的整值跨度
        // 恰好可表示, 但 `clippy::float_cmp` 在 CI 下被 `-D warnings` 提升为错误。
        for (actual, expected) in summary.extent().iter().zip([2.0_f32, 4.0, 3.0].iter()) {
            assert!((actual - expected).abs() < 1.0e-6, "axis span mismatch");
        }
        assert_eq!(
            summary.aabb(),
            AabbLike::new([-1.0, 0.0, 2.0], [1.0, 4.0, 5.0])
        );
        assert!(!summary.is_empty());
        assert!(MeshSummary::default().is_empty());
    }

    #[test]
    fn mesh_summary_default_has_zero_span() {
        for actual in MeshSummary::default().extent() {
            assert!(actual.abs() < 1.0e-6, "default span must be zero");
        }
    }

    #[rstest]
    #[case::inside([0.0, 0.0, 0.0], true, 0.0)]
    #[case::on_min_face([-1.0, -1.0, -1.0], true, 0.0)]
    #[case::on_max_face([1.0, 1.0, 1.0], true, 0.0)]
    #[case::outside_x([2.0, 0.0, 0.0], false, 1.0)]
    #[case::outside_y([0.0, -3.0, 0.0], false, 2.0)]
    #[case::outside_z([0.0, 0.0, 1.25], false, 0.25)]
    fn aabb_penetration_depth_is_max_axis_overflow(
        #[case] point: [f32; 3],
        #[case] expected_inside: bool,
        #[case] expected_depth: f32,
    ) {
        let aabb = AabbLike::new([-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]);
        assert_eq!(aabb.contains(&point), expected_inside);
        assert!((aabb.penetration_depth(&point) - expected_depth).abs() < 1.0e-6);
    }

    #[test]
    fn aabb_flags_degenerate_and_non_finite_bounds() {
        let inverted = AabbLike::new([1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]);
        assert!(inverted.is_degenerate());
        // 退化但分量仍全部有限, 因此 `is_finite` 与 `is_degenerate` 互不蕴含。
        assert!(inverted.is_finite());
        assert!(!AabbLike::new([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]).is_degenerate());
        assert!(!AabbLike::new([0.0, 0.0, 0.0], [1.0, 1.0, f32::NAN]).is_finite());
    }

    #[test]
    fn pose_rotation_norm_matches_definition() {
        let identity = Pose::new("j", [0.0; 3], [0.0, 0.0, 0.0, 1.0]);
        assert!((identity.rotation_norm() - 1.0).abs() < 1.0e-6);

        let zero = Pose::new("j", [0.0; 3], [0.0, 0.0, 0.0, 0.0]);
        assert!((zero.rotation_norm()).abs() < 1.0e-6);

        let doubled = Pose::new("j", [0.0; 3], [0.0, 0.0, 0.0, 2.0]);
        assert!((doubled.rotation_norm() - 2.0).abs() < 1.0e-6);
    }

    #[test]
    fn value_types_round_trip_through_json() {
        let request = InferenceRequest::new(
            MeshSummary::new(4, 2, [-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]),
            42,
        );
        let encoded = serde_json::to_string(&request).expect("serialize request");
        let decoded: InferenceRequest =
            serde_json::from_str(&encoded).expect("deserialize request");
        assert_eq!(decoded, request);

        let response = InferenceResponse::new(
            vec![JointProposal::new(
                "joint_hip",
                [0.0, 1.0, 0.0],
                0.75,
                "peak density",
            )],
            "model-v1",
        );
        let encoded = serde_json::to_string(&response).expect("serialize response");
        let decoded: InferenceResponse =
            serde_json::from_str(&encoded).expect("deserialize response");
        assert_eq!(decoded, response);

        let edge = GraphEdge::new("a", "b", 2.5);
        let encoded = serde_json::to_string(&edge).expect("serialize edge");
        let decoded: GraphEdge = serde_json::from_str(&encoded).expect("deserialize edge");
        assert_eq!(decoded, edge);
    }

    #[test]
    fn default_vector_provider_is_empty_by_contract() {
        // `is_empty` 由 `len` 派生, 默认实现必须与 `len == 0` 一致。
        struct FixedLen(usize);
        // `VectorProvider::name` 声明为 `fn name(&self) -> &str` (生命周期绑定 `self`),
        // trait 实现的签名不能收窄为 `&'static str`, 因此这里必须豁免该 lint。
        #[allow(clippy::unnecessary_literal_bound)]
        impl VectorProvider for FixedLen {
            fn name(&self) -> &str {
                "fixed-len"
            }
            fn upsert(&self, _: &str, _: &[f32]) -> ProviderResult<()> {
                Ok(())
            }
            fn search(&self, _: &[f32], _: usize) -> ProviderResult<Vec<VectorHit>> {
                Ok(Vec::new())
            }
            fn len(&self) -> usize {
                self.0
            }
        }

        assert!(FixedLen(0).is_empty());
        assert!(!FixedLen(1).is_empty());
    }
}
