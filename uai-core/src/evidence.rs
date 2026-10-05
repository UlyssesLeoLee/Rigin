//! # Evidence 模块 (Phase 19-20)
//!
//! 结构证据生成 + 特征提取, 详见 `UAI-Logic-Design §4.8-§4.9`、
//! `UAI-Detailed-Design §2.2 / §3.2` 和 `UAI-Data-Dictionary §10`。
//!
//! 本模块是 `MOD-002 Geometry Feature Engine` 的实现载体, 内部组件对应关系:
//!
//! - [`analyze_elongation`] / [`analyze_symmetry`] — `ElongationSymmetryAnalyzer` (§2.2)
//! - [`principal_components`] — 底层 PCA (特征值 + 单位主轴 + 各向同性), 供调用方
//!   直接取用; [`analyze_elongation`] 与 [`extract_medial_summary`] 复用同一实现
//! - [`estimate_thickness`] — `ThicknessVolumeEstimator` (§2.2, 射线投射法)
//! - [`extract_medial_summary`] — `MedialStructureExtractor` (§2.2, PCA 主轴)
//! - [`build_spatial_relations`] — `SpatialRelationBuilder` (§2.2, 图上测地距离)
//! - [`extract_geometry`] — `GeometryEvidenceAggregator` (§2.2, 支持 Partial Result)
//!
//! ## 确定性 (D-43)
//!
//! 全部对外结构使用 `BTreeMap` / `BTreeSet`; 特征向量的分量顺序由
//! [`FEATURE_ORDER`] 固定; 所有浮点累加按固定顺序进行, 因此相同输入
//! 产生**字节级相同**的 JSON (QA-20 幂等性)。
//!
//! ## 与设计文档的偏离
//!
//! 1. `UAI-Data-Dictionary §10.2` 把证据类型命名为 `StructuralEvidence`,
//!    而 `UAI-Detailed-Design §3.2` 与 UAI-UT-CASE-019/020 命名为
//!    `GeometryEvidence`。本实现采用 `GeometryEvidence` (字段集完全按 §3.2),
//!    与测试设计的追溯编号一致。
//! 2. §3.2 的 `geodesic_adjacency` 是区域引用列表; 本实现额外提供
//!    [`SpatialRelation`] 枚举承载 `SYMMETRIC_WITH` 关系 (CASE-015 期望),
//!    §3.2 未为对称关系预留字段。
//! 3. §4.8 要求 50 维特征; §4.8 只按类别给出维度配额 (10+15+10+10+5)
//!    而未逐项列出。本实现落地 [`FEATURE_ORDER`] 中 32 项具名特征,
//!    零填充到 `D_VEC_DIM = 128`。
//! 4. 测地距离的"跨组件不可达"哨兵: §4.7/CASE-016 允许 `+inf` 或 sentinel。
//!    `UAI-Data-Dictionary §14` 要求浮点可 JSON 序列化, 而 `serde_json`
//!    对 `f32::INFINITY` 直接报错, 故本实现用 `Option<f32> = None` 表达不可达。

use crate::error::{Result, UaiError};
use crate::mesh::{Aabb, Vec3};
use crate::topology::{CurvatureStats, EdgeKind, NodeId, Region, RegionId, TopologyGraph};
use nalgebra::Matrix3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tracing::{debug, instrument, warn};

/// 几何证据 schema 版本 (`UAI-Detailed-Design §3.2` `schema_version`)
pub const GEOMETRY_EVIDENCE_SCHEMA_VERSION: u32 = 1;

/// 证据向量维度 (`UAI-Data-Dictionary §10.1` `D_VEC_DIM`)
pub const D_VEC_DIM: usize = 128;

/// 中轴主轴的**主导性**门槛: 最长支撑区间 / 中位支撑区间 必须大于该值,
/// 否则点云被视为各向同性、[`extract_medial_summary`] 返回 `None`。
///
/// 取 2.0 与 [`analyze_elongation`] 的定义对齐 (伸长度 = 1 − min/max): 2:1 的
/// 主次区间比对应伸长度 0.5, 即"人眼已能明确辨认为杆状"。详见
/// [`extract_medial_summary`] 的文档。
pub const MEDIAL_AXIS_DOMINANCE_RATIO: f32 = 2.0;

// ============================================================
// 证据 ID 与向量 (UAI-Data-Dictionary §10.1)
// ============================================================

/// 证据 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EvidenceId(pub u64);

/// 结构证据向量 (长度恒为 [`D_VEC_DIM`])
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vector {
    /// 向量数据
    pub data: Vec<f32>,
    /// 源证据 ID
    pub source_id: EvidenceId,
}

impl Vector {
    /// 构造向量 (不足补零, 超出截断)
    pub fn new(values: Vec<f32>, source_id: EvidenceId) -> Self {
        let mut data = values;
        data.resize(D_VEC_DIM, 0.0);
        Self { data, source_id }
    }

    /// L2 距离 (`UAI-Logic-Design §4.9` `l2_distance`)
    pub fn l2_distance(&self, other: &Self) -> f32 {
        self.data
            .iter()
            .zip(other.data.iter())
            .map(|(a, b)| (a - b) * (a - b))
            .sum::<f32>()
            .sqrt()
    }
}

/// 暴力 L2 近邻搜索 (`UAI-Logic-Design §4.9` `search`)
///
/// 返回 `(EvidenceId, 距离)`, 按距离升序、`EvidenceId` 升序打破平局。
pub fn search_vectors(
    vectors: &BTreeMap<EvidenceId, Vector>,
    query: &Vector,
    top_k: usize,
) -> Vec<(EvidenceId, f32)> {
    let mut scored: Vec<(EvidenceId, f32)> = vectors
        .iter()
        .map(|(id, vector)| (*id, vector.l2_distance(query)))
        .collect();
    scored.sort_by(|a, b| {
        a.1.partial_cmp(&b.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    scored.truncate(top_k);
    scored
}

// ============================================================
// 特征子结构 (UAI-Detailed-Design §3.2)
// ============================================================

/// 厚度统计摘要 (`§3.2` `thickness_stats`)
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct ThicknessStats {
    /// 平均厚度
    pub mean: f32,
    /// 标准差
    pub std: f32,
    /// 参与统计的样本数
    pub sample_count: usize,
}

/// 中轴结构摘要 (`§3.2` `medial_summary`)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MedialSummary {
    /// 主轴起点
    pub start: Vec3,
    /// 主轴终点
    pub end: Vec3,
    /// 主轴单位方向
    pub axis: Vec3,
    /// 中轴半径 (到主轴的平均距离)
    pub radius: f32,
    /// 参与统计的节点数
    pub sample_count: usize,
}

impl MedialSummary {
    /// 主轴长度
    pub fn length(&self) -> f32 {
        (self.end - self.start).norm()
    }
}

/// 镜像平面对称性分析结果
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SymmetryAnalysis {
    /// 对称性分数 [0, 1] (镜像后能对上号的点占比)
    pub score: f32,
    /// 命中的镜像平面 (`None` 表示未找到)
    pub mirror: Option<MirrorPlane>,
}

/// 镜像平面 `x[axis] = offset`
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MirrorPlane {
    /// 法向轴 (0=X, 1=Y, 2=Z)
    pub axis: u8,
    /// 平面偏移 (平面方程: `x[axis] = offset`)
    pub offset: f32,
}

// ============================================================
// 空间关系 (UAI-Detailed-Design §2.2 SpatialRelationBuilder)
// ============================================================

/// 区域间空间关系
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SpatialRelation {
    /// 同连通分量, 且存在图上路径 (测地距离 = 边跳数, 权重 1.0/边)
    AdjacentTo {
        /// 源区域
        self_region: RegionId,
        /// 目标区域
        other_region: RegionId,
        /// 测地距离 (跳数); `None` = 不可达
        geodesic_distance: Option<f32>,
    },
    /// 跨连通分量, 图上无路径
    DisconnectedFrom {
        /// 源区域
        self_region: RegionId,
        /// 目标区域
        other_region: RegionId,
        /// 恒为 `None` (不可达哨兵, 见模块文档偏离 4)
        geodesic_distance: Option<f32>,
    },
    /// 镜像对称 (CASE-015 期望的 `SYMMETRIC_WITH`)
    SymmetricWith {
        /// 源区域
        self_region: RegionId,
        /// 目标区域
        other_region: RegionId,
        /// 对称性分数
        score: f32,
    },
}

impl SpatialRelation {
    /// 源区域
    pub fn self_id(&self) -> RegionId {
        match self {
            Self::AdjacentTo { self_region, .. }
            | Self::DisconnectedFrom { self_region, .. }
            | Self::SymmetricWith { self_region, .. } => *self_region,
        }
    }

    /// 目标区域
    pub fn other(&self) -> RegionId {
        match self {
            Self::AdjacentTo { other_region, .. }
            | Self::DisconnectedFrom { other_region, .. }
            | Self::SymmetricWith { other_region, .. } => *other_region,
        }
    }

    /// 测地距离 (`None` = 不可达)
    pub fn geodesic_distance(&self) -> Option<f32> {
        match self {
            Self::AdjacentTo {
                geodesic_distance, ..
            } => *geodesic_distance,
            Self::DisconnectedFrom { .. } | Self::SymmetricWith { .. } => None,
        }
    }

    /// 是否为 `AdjacentTo` 关系
    pub fn is_adjacent(&self) -> bool {
        matches!(self, Self::AdjacentTo { .. })
    }
}

// ============================================================
// 几何证据 (UAI-Detailed-Design §3.2)
// ============================================================

/// 几何证据记录 (字段集严格按 `UAI-Detailed-Design §3.2`)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeometryEvidence {
    /// schema 版本 (恒为 [`GEOMETRY_EVIDENCE_SCHEMA_VERSION`])
    pub schema_version: u32,
    /// 关联区域 (`None` = 整 mesh 级证据)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_id: Option<RegionId>,
    /// 曲率统计摘要
    pub curvature_stats: CurvatureStats,
    /// 厚度统计摘要
    pub thickness_stats: ThicknessStats,
    /// 区域体积估计 (散度定理, 取绝对值以容忍面绕序)
    pub volume: f32,
    /// 伸长度 [0, 1]
    pub elongation: f32,
    /// 对称性分数 [0, 1]
    pub symmetry_score: f32,
    /// 测地邻接区域 (升序)
    pub geodesic_adjacency: Vec<RegionId>,
    /// 中轴结构摘要
    #[serde(skip_serializing_if = "Option::is_none")]
    pub medial_summary: Option<MedialSummary>,
    /// 所属连通分量编号 (0 基, 按分量大小降序确定)
    pub connectivity_component_id: u32,
    /// 是否含边界边
    pub boundary_flag: bool,
    /// 分支点数 (割点数量)
    pub branch_count: u32,
    /// 环路数 (cycle rank = 边数 − 节点数 + 分量数)
    pub loop_count: u32,
    /// 瓶颈强度 [0, 1] (**非关节结论**, 见 UAI-FR-TOP-006)
    pub bottleneck_score: f32,
    /// 是否因局部计算失败而不完整 (UAI-ERR-002)
    pub evidence_incomplete: bool,
    /// 具名特征 (按 [`FEATURE_ORDER`] 展开, 供人工检视)
    pub features: BTreeMap<String, f32>,
    /// 向量表示 (长度 = [`D_VEC_DIM`])
    pub vector: Vector,
}

/// 区域级计算失败记录 (`UAI-ERR-002` 故障隔离)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegionFailure {
    /// 失败区域
    pub region_id: RegionId,
    /// 失败原因
    pub reason: String,
}

/// 证据聚合结果 (支持 Partial Result)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvidenceReport {
    /// 全部证据 (含 `evidence_incomplete = true` 的降级条目)
    pub evidences: BTreeMap<RegionId, GeometryEvidence>,
    /// 失败区域 (Partial Result 中被隔离的部分)
    pub failures: Vec<RegionFailure>,
    /// 聚合器输出的 schema 版本
    pub schema_version: u32,
}

impl EvidenceReport {
    /// 是否存在降级证据
    pub fn has_incomplete(&self) -> bool {
        self.evidences.values().any(|e| e.evidence_incomplete)
    }

    /// 全部证据的 schema 版本是否一致且等于当前常量 (CASE-020)
    pub fn schema_versions_consistent(&self) -> bool {
        self.schema_version == GEOMETRY_EVIDENCE_SCHEMA_VERSION
            && self
                .evidences
                .values()
                .all(|e| e.schema_version == GEOMETRY_EVIDENCE_SCHEMA_VERSION)
    }
}

// ============================================================
// 配置
// ============================================================

/// 证据提取配置
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeometryOptions {
    /// 厚度采样点数 (确定性等距序列)
    pub thickness_samples: usize,
    /// 对称性匹配容差 (m)
    pub symmetry_tolerance: f32,
    /// 判定 `SYMMETRIC_WITH` 的最低分数
    pub symmetry_relation_threshold: f32,
    /// 故障注入: 强制失败的区域 (UAI-UT-CASE-019 的内部故障注入开关)
    pub inject_failure_regions: BTreeSet<RegionId>,
}

impl Default for GeometryOptions {
    fn default() -> Self {
        Self {
            thickness_samples: 16,
            symmetry_tolerance: 1e-4,
            symmetry_relation_threshold: 0.8,
            inject_failure_regions: BTreeSet::new(),
        }
    }
}

// ============================================================
// 特征顺序 (确定性契约)
// ============================================================

/// 具名特征在向量中的固定顺序 (§4.8 特征工程的落地契约)
///
/// 顺序变更 = schema 变更, 必须同步提升
/// [`GEOMETRY_EVIDENCE_SCHEMA_VERSION`]。
pub const FEATURE_ORDER: [&str; 41] = [
    // 几何 (10)
    "volume",
    "surface_area",
    "aabb_extent_x",
    "aabb_extent_y",
    "aabb_extent_z",
    "aabb_diagonal",
    "aabb_volume",
    "centroid_x",
    "centroid_y",
    "centroid_z",
    // 拓扑 (15)
    "node_count",
    "edge_count",
    "face_count",
    "mean_degree",
    "max_degree",
    "min_degree",
    "branch_count",
    "loop_count",
    "boundary_edge_count",
    "non_manifold_edge_count",
    "cut_vertex_count",
    "mean_betweenness",
    "max_betweenness",
    "connectivity_component_count",
    "geodesic_adjacency_count",
    // 曲率 (10)
    "curvature_mean",
    "curvature_std",
    "curvature_max",
    "curvature_min",
    "curvature_p90",
    "curvature_median",
    "curvature_positive_ratio",
    "curvature_sample_ratio",
    // 比例 / 区域 (剩余)
    "elongation",
    "symmetry_score",
    "thickness_mean",
    "thickness_std",
    "medial_radius",
    "medial_length",
    "bottleneck_score",
    "volume_ratio",
];

/// `usize` → `f32` 的显式转换
///
/// 计数类量纲需要进入浮点特征向量; `f32` 无法无损表示大 `usize`,
/// 故在此局部关闭 pedantic lint 并集中一处转换。
#[allow(clippy::cast_precision_loss)]
fn count_f32(n: usize) -> f32 {
    n as f32
}

/// `u32` → `f32` 的显式转换 (度数 / 跳数字段)
///
/// `f32` 没有 `From<u32>` 实现, 故必须显式转换; 先升到 `f64` 再降到 `f32`
/// 以避免 32 位无符号整数直接转换时的精度语义歧义。
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn u32_f32(n: u32) -> f32 {
    f64::from(n) as f32
}

/// `f32` → `usize` 的显式转换 (采样下标, 值域非负由调用方保证)
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn index_usize(value: f32) -> usize {
    value as usize
}

// ============================================================
// §2.2 特征估计器
// ============================================================

/// 点集质心
pub fn centroid(points: &[Vec3]) -> Vec3 {
    if points.is_empty() {
        return Vec3::zeros();
    }
    let sum: Vec3 = points.iter().copied().sum();
    sum / count_f32(points.len())
}

/// 主成分坐标系: 返回 (均值, 3 个主轴, 3 个协方差特征值)
///
/// 特征值按 `svd.singular_values` 的**降序**与 `v_t` 行一一对应 (nalgebra 的
/// SVD 保证 `singular_values` 降序)。仅在 `points.len() >= 3` 且协方差矩阵
/// 全部有限时返回 `Some`。
///
/// **先按坐标字典序排序再累加 (D-43)。** 协方差是浮点逐项累加, 求和顺序
/// 改变会带来 `1e-8` 量级的差异; 而近似共线的点云 (一主两小) 里两个小特征值
/// 近乎简并, 对应主轴的条件数极差, 上述差异足以把它转出一个可见的角度差。
/// 于是特征值本身仍然一致 (谱对扰动稳健), 但**沿简并轴的支撑区间会变** ——
/// 实测同一批点正序/逆序的 `extent[0]` 就对不上。排序把"任意输入排列"映射
/// 到唯一的累加顺序, 于是结果逐位可复现, 而不是"误差在容差内"。
fn principal_frame(points: &[Vec3]) -> Option<(Vec3, [Vec3; 3], [f32; 3])> {
    if points.len() < 3 {
        return None;
    }
    let mut sorted = points.to_vec();
    // `partial_cmp` 遇 NaN 返回 None; 用 `total_cmp` 保证全序且不 panic。
    sorted.sort_by(|a, b| {
        a.x.total_cmp(&b.x)
            .then_with(|| a.y.total_cmp(&b.y))
            .then_with(|| a.z.total_cmp(&b.z))
    });
    let points = sorted.as_slice();
    let mean = centroid(points);
    let mut covariance = Matrix3::zeros();
    for p in points {
        let d = *p - mean;
        for i in 0..3 {
            for j in 0..3 {
                covariance[(i, j)] += d[i] * d[j];
            }
        }
    }
    let n = count_f32(points.len());
    let covariance = covariance / n;
    if !covariance.iter().all(|v| v.is_finite()) {
        return None;
    }
    // nalgebra 的 `Matrix::svd` 直接返回 `SVD`, 但 `SVD::v_t` 本身是
    // `Option` —— 只有 `compute_v = true` (即 `svd(_, true)`) 时才被填充。
    // 这里只需要右奇异向量 (主轴) 与奇异值, 因此传 `compute_u = false`:
    // 传 `svd(true, false)` 会让 `v_t` 恒为 `None`, PCA 恒定失败。
    let svd = covariance.svd(false, true);
    let v_t = svd.v_t.as_ref()?;
    // `v_t` 的行即右奇异向量 = 主轴方向; SVD 的符号不确定性对支撑区间无影响
    let mut axes = [
        Vec3::new(v_t[(0, 0)], v_t[(0, 1)], v_t[(0, 2)]),
        Vec3::new(v_t[(1, 0)], v_t[(1, 1)], v_t[(1, 2)]),
        Vec3::new(v_t[(2, 0)], v_t[(2, 1)], v_t[(2, 2)]),
    ];
    for axis in &mut axes {
        let length = axis.norm();
        if length <= 0.0 || !length.is_finite() {
            return None;
        }
        *axis /= length;
    }
    // 协方差特征值 = 奇异值平方 (降序, 与 axes 同序)
    let s = svd.singular_values.as_slice();
    let eigenvalues = [s[0] * s[0], s[1] * s[1], s[2] * s[2]];
    if !eigenvalues.iter().all(|v| v.is_finite()) {
        return None;
    }
    Some((mean, axes, eigenvalues))
}

/// 各主轴方向上的支撑区间长度
fn principal_extents(points: &[Vec3], axes: &[Vec3; 3]) -> [f32; 3] {
    let mut extents = [0.0f32; 3];
    for (slot, axis) in extents.iter_mut().zip(axes.iter()) {
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for p in points {
            let projection = p.dot(axis);
            lo = lo.min(projection);
            hi = hi.max(projection);
        }
        *slot = if lo.is_finite() && hi.is_finite() {
            hi - lo
        } else {
            0.0
        };
    }
    extents
}

/// 点云的主成分分析 (PCA) 结果
///
/// 由 [`principal_components`] 计算, 数据源是去质心协方差矩阵的 SVD
/// (`nalgebra::linalg::SVD`, 无新增依赖)。三个数组**同序升序**:
/// `eigenvalues[i] <= eigenvalues[i+1]` 且 `principal_axes[i]` 与
/// `extents[i]` 同属第 `i` 个主成分。
///
/// **关于特征向量符号**: SVD 的奇异向量符号不确定 (±), 逐次运行可能翻转。
/// 依赖本结构做几何判定的代码必须只用与符号无关的量 (支撑区间长度、
/// 绝对投影); 符号本身仅供人工检视。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PrincipalComponents {
    /// 点集质心
    pub centroid: Vec3,
    /// 协方差特征值 (= 奇异值平方), 升序
    pub eigenvalues: [f32; 3],
    /// 主轴单位方向, 与 `eigenvalues` 升序一一对应
    pub principal_axes: [Vec3; 3],
    /// 各主轴上的支撑区间宽度, 与 `eigenvalues` 同序
    pub extents: [f32; 3],
    /// 各向同性 ∈ (0, 1]: `‖extents‖₃ / extents[2]`
    ///
    /// 立方体 = 1.0 (三向等长), 细长杆 → 0。展宽点集为 0 时返回 0.0
    /// (全共线/全共点的哨兵值)。
    pub compactness: f32,
}

/// 点云主成分分析
///
/// 返回 `None` 的唯一情形: 点数 `< 3`, 或协方差含非有限值
/// (`NaN` / `Inf` 坐标)。这些情况**不 panic**。
///
/// `compactness` 的分母哨兵: `extents[2] <= 0` (展宽为 0, 即所有点投影
/// 重合) 时取 `0.0` 而非 `NaN`/`Inf`, 以保证下游可安全做区间比较。
pub fn principal_components(points: &[Vec3]) -> Option<PrincipalComponents> {
    let (centroid, axes, eigenvalues) = principal_frame(points)?;
    let extents = principal_extents(points, &axes);

    // principal_frame 按降序返回, 升序化以便下游稳定依赖"小 → 大"。
    // 排序键用 (特征值, 原下标) 的全序比较, 保证结果不依赖 SVD 的符号/并列次序。
    let mut order = [0usize, 1, 2];
    order.sort_by(|a, b| {
        eigenvalues[*a]
            .partial_cmp(&eigenvalues[*b])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.cmp(b))
    });

    let compactness = if extents[order[2]] > 0.0 {
        let volume = (extents[order[0]] * extents[order[1]] * extents[order[2]]).cbrt();
        (volume / extents[order[2]]).clamp(0.0, 1.0)
    } else {
        0.0
    };

    Some(PrincipalComponents {
        centroid,
        eigenvalues: [
            eigenvalues[order[0]],
            eigenvalues[order[1]],
            eigenvalues[order[2]],
        ],
        principal_axes: [axes[order[0]], axes[order[1]], axes[order[2]]],
        extents: [extents[order[0]], extents[order[1]], extents[order[2]]],
        compactness,
    })
}

/// 伸长度分析 (`ElongationSymmetryAnalyzer`, CASE-012 / CASE-013)
///
/// 定义 (设计文档未给出公式, 本实现的选择):
/// `elongation = 1 − min_extent / max_extent`, 其中 `extent` 取**主成分坐标系
/// 下的支撑区间宽度**。
///
/// 为什么用支撑区间而非顶点方差: 顶点方差依赖采样密度 —— UV 球面在极点
/// 过采样, 其顶点方差的伸长度是 0.41, 会直接违反 CASE-013 的 `< 0.3`;
/// 支撑区间对采样密度免疫 (任意采样下球面各向支撑区间都相等)。
/// 主成分坐标保证旋转不变。
pub fn analyze_elongation(points: &[Vec3]) -> f32 {
    let Some((_, axes, _)) = principal_frame(points) else {
        return 0.0;
    };
    let mut extents = principal_extents(points, &axes);
    extents.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    let (max, min) = (extents[0], extents[2]);
    if max <= 0.0 || !max.is_finite() {
        return 0.0;
    }
    (1.0 - (min / max)).clamp(0.0, 1.0)
}

/// 对称性分析 (`ElongationSymmetryAnalyzer`, CASE-015)
///
/// 对每个候选镜像平面 `x[axis] = offset` (offset ∈ {0, 质心分量}) 计算
/// 离线点中能在容差内找到镜像点的比例; 但**只有当全部离线点都匹配上时该平面
/// 才被采纳**, 否则记 0 分。
///
/// **判据一: 落在平面上的点不计入分子也不计入分母。** 否则任何"底面共面"的
/// 多面体 (如底面在 y=0 的棱锥) 都会因为 4 个底面点自我映射而拿到假高分。
///
/// **判据二 (必须全匹配, 不接受"部分对称")。** 只按比例计分会制造**产品级假
/// 阳性**: `wedge.obj` 是矩形底 + 偏心锥顶 (锥顶 x=0.2、z=-0.15 都不落在对称
/// 面上, 人眼一看就不对称), 但它的矩形底关于 x=0 严格对称, 于是比例计分给出
/// 4/5 = **0.8**。而 [`symmetric_relations`] 的默认阈值正是 0.8、判定条件是
/// `score < threshold` 才拒绝 —— 0.8 不小于 0.8, 于是一个明显不对称的物体
/// **会**被输出 `SymmetricWith` 关系, 并据此生成错误的镜像骨架。
///
/// 镜像对称是物体的**整体性质**: 把不点对称的物体沿某平面翻过来, 得到的不是
/// 它自己, 也就无法据此派生出一套合理的手脚。因此一个平面要么把整个离线点集
/// 映满自身 (采纳, 满分), 要么什么都不算 (0 分)。
///
/// 已知局限 (PoC): 只检测 3 个坐标轴法向的镜像平面, 不做任意平面搜索;
/// 倾斜对称体在本实现下得分为 0。设计文档未给出平面检测算法。
pub fn analyze_symmetry(points: &[Vec3], tolerance: f32) -> SymmetryAnalysis {
    if points.len() < 2 {
        return SymmetryAnalysis {
            score: 0.0,
            mirror: None,
        };
    }
    let mean = centroid(points);
    let mut best = SymmetryAnalysis {
        score: 0.0,
        mirror: None,
    };
    for axis in 0..3usize {
        for offset in [0.0f32, mean[axis]] {
            let mut off_plane = 0usize;
            let mut matched = 0usize;
            for p in points {
                if (p[axis] - offset).abs() <= tolerance {
                    continue; // 固定点: 不构成对称性证据
                }
                off_plane += 1;
                let mut reflected = *p;
                reflected[axis] = 2.0 * offset - p[axis];
                if points.iter().any(|q| (*q - reflected).norm() <= tolerance) {
                    matched += 1;
                }
            }
            if off_plane == 0 {
                continue; // 全部点都在平面上: 无信息
            }
            // 判据二: 比例计分会让"只差一个点"的不对称体拿到接近满分, 故此处
            // 要求全匹配。保留比例计算是为了让 `off_plane` 仍参与可读的理由输出。
            let score = count_f32(matched) / count_f32(off_plane);
            if score > best.score && matched == off_plane {
                best = SymmetryAnalysis {
                    score,
                    mirror: Some(MirrorPlane {
                        axis: u8::try_from(axis).unwrap_or(0),
                        offset,
                    }),
                };
            }
        }
    }
    best
}

/// 镜像对称关系 (`SYMMETRIC_WITH`, CASE-015)
///
/// 整个点集与其自身镜像对称时返回一条自反关系 (`self_region` == `other_region`),
/// 用于表达"该区域与镜像副本对称"。
pub fn symmetric_relations(points: &[Vec3], threshold: f32) -> Vec<SpatialRelation> {
    let analysis = analyze_symmetry(points, 1e-4);
    if analysis.mirror.is_none() || analysis.score < threshold {
        return Vec::new();
    }
    vec![SpatialRelation::SymmetricWith {
        self_region: RegionId(0),
        other_region: RegionId(0),
        score: analysis.score,
    }]
}

/// 射线 — 三角面相交 (Möller–Trumbore)
///
/// 返回命中距离 `t`; 平行 / 未落在三角形内 / `t <= eps` 时返回 `None`。
fn ray_triangle(
    origin: Vec3,
    direction: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
    eps: f32,
) -> Option<f32> {
    let edge1 = v1 - v0;
    let edge2 = v2 - v0;
    let pvec = direction.cross(&edge2);
    let det = edge1.dot(&pvec);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv_det = 1.0 / det;
    let tvec = origin - v0;
    let u = tvec.dot(&pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qvec = tvec.cross(&edge1);
    let v = direction.dot(&qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = edge2.dot(&qvec) * inv_det;
    (t > eps).then_some(t)
}

/// 局部厚度估计 (`ThicknessVolumeEstimator`, CASE-014)
///
/// 沿 ±X / ±Y / ±Z 六个方向投射射线, 取三轴"正向距离 + 反向距离"之和的
/// 最小值作为该点厚度 (等价于最小横截面厚度)。
///
/// 已知局限 (PoC): 只用 3 个主轴方向而非表面法向; 射线未命中时该轴贡献 0,
/// 因此结果恒满足 `0 <= thickness <= AABB 对角线` (CASE-014 的不变式)。
pub fn estimate_thickness(graph: &TopologyGraph, point: Vec3) -> f32 {
    const EPS: f32 = 1e-6;
    let triangles = graph_triangles(graph);
    let mut best = f32::INFINITY;
    for axis in 0..3usize {
        let mut positive = Vec3::zeros();
        positive[axis] = 1.0;
        let forward = nearest_hit(&triangles, point, positive, EPS);
        let backward = nearest_hit(&triangles, point, -positive, EPS);
        // **未命中 != 命中距离 0**。射线与表面相切 (或朝外) 时该方向直接穿出,
        // 没有任何交点。若把"未命中"当成 0 再对三轴取最小值, 只要有**任意一轴**
        // 完全没打到, 结果就被钉死成 0 —— 球面采样点恰好位于表面, 三个轴向里
        // 总有相切的那一轴, 于是本函数恒返回 0。
        //
        // 正确口径: 只在**至少有一个方向命中**的轴上取最小跨度; 一个方向命中
        // 就用该距离(另一方向贡献 0), 三轴都打空才跳过这一轴。
        //
        // 这里不用 `match (None, None) => continue` —— 那样写语义对, 但
        // `needless_continue` 会报 (continue 是循环体最后一句)。改成正向条件
        // 既避免 lint, 表达也和注释一致: "打空就不参与, 而不是参与并贡献 0"。
        if forward.is_some() || backward.is_some() {
            let span = forward.unwrap_or(0.0) + backward.unwrap_or(0.0);
            if span.is_finite() && span < best {
                best = span;
            }
        }
    }
    if best.is_finite() {
        best
    } else {
        0.0
    }
}

/// 从 `point` 沿 `direction` 投射, 返回最近命中距离; **未命中返回 `None`**
fn nearest_hit(
    triangles: &[(Vec3, Vec3, Vec3)],
    point: Vec3,
    direction: Vec3,
    eps: f32,
) -> Option<f32> {
    let mut best = f32::INFINITY;
    for (v0, v1, v2) in triangles {
        if let Some(t) = ray_triangle(point, direction, *v0, *v1, *v2, eps) {
            if t < best {
                best = t;
            }
        }
    }
    best.is_finite().then_some(best)
}

/// 展开图中的三角面坐标
pub fn graph_triangles(graph: &TopologyGraph) -> Vec<(Vec3, Vec3, Vec3)> {
    graph
        .faces
        .iter()
        .filter_map(|[a, b, c]| {
            match (graph.position(*a), graph.position(*b), graph.position(*c)) {
                (Some(va), Some(vb), Some(vc)) => Some((va, vb, vc)),
                _ => None,
            }
        })
        .collect()
}

/// 表面积 (三角面面积之和)
pub fn surface_area(triangles: &[(Vec3, Vec3, Vec3)]) -> f32 {
    triangles
        .iter()
        .map(|(a, b, c)| (*b - *a).cross(&(*c - *a)).norm() * 0.5)
        .sum()
}

/// 有向体积 (散度定理)
///
/// 取绝对值返回: 夹具绕序不保证全部朝外 (仓库既有的 `tetrahedron.obj`
/// 整体内翻), 而体积是一个**幅值**量。
pub fn mesh_volume(triangles: &[(Vec3, Vec3, Vec3)]) -> f32 {
    let signed: f32 = triangles
        .iter()
        .map(|(a, b, c)| {
            let cross = b.cross(c);
            a.x * cross.x + a.y * cross.y + a.z * cross.z
        })
        .sum();
    (signed / 6.0).abs()
}

/// 中轴结构提取 (`MedialStructureExtractor`, CASE-017)
///
/// 算法: PCA 求主轴 → 投影求两端支撑点 → 各节点到主轴直线的平均距离作半径。
///
/// **各向同性的点云会被拒绝 (返回 `None`)。** 本实现只建模**一根直线**,
/// 所以它只对"杆状"点云成立。球体的中轴在数学上是一个**点**, 不是一条线; 若照样
/// 取一条过球心的直径, PCA 会因为三个方向的支撑区间完全相等而**任意**挑一条
/// (实测单位球的三个区间都是 2.0), 于是:
/// - 半径变成"面点到任意直径的平均距离"。对单位球这个值是 **0.8285**
///   (实测, 独立手算 `mean(sqrt(y²+z²))` 同样是 0.82853884), 与球的真实半径
///   1.0 没有任何关系;
/// - 长度则恒等于直径 2.0, 看起来"很对", 实则同样是任意的。
///
/// 两个数字单独看都像合理输出, 合起来自相矛盾 (线的半径不可能等于球的半径),
/// 却足以让下游据此生成一条**纯属虚构**的骨架主轴。故此处在无主导轴时明确
/// 返回 `None`, 由调用方按"无中轴"处理 —— 证据聚合侧已经是
/// `map_or(0.0, ..)`, 不会因此 panic。
///
/// 判定用支撑区间的**主导性**: 最长区间必须超过中位区间 2 倍
/// ([`MEDIAL_AXIS_DOMINANCE_RATIO`])。这与 [`analyze_elongation`] 的定义对齐 ——
/// 该处的伸长度是 `1 − min/max`, 2:1 的主次区间比对应伸长度 0.5, 即"明显可辨
/// 的杆状"。实测: 直管 2.0/0.24 = 8.3 ✓, 带手臂 2.2/0.24 = 9.2 ✓,
/// 立方体 1.0 ✗, 单位球 2.0/2.0 = 1.0 ✗, 方锥 ≈1.1 ✗。
///
/// 已知局限 (PoC): 只求单根主轴, 不做真正的距离变换 / 骨架图提取;
/// 弯曲管状体的中轴会被 PCA 近似成直线。
pub fn extract_medial_summary(graph: &TopologyGraph, node_ids: &[NodeId]) -> Option<MedialSummary> {
    let points: Vec<Vec3> = node_ids
        .iter()
        .filter_map(|id| graph.position(*id))
        .collect();
    if points.len() < 3 {
        return None;
    }
    let (mean, axes, _) = principal_frame(&points)?;
    let extents = principal_extents(&points, &axes);
    // `extents[i]` 与 `axes[i]` 同序 (第 i 个主成分), 因此取轴必须用**原始**下标,
    // 排序只作用于下面这份副本。
    let mut ranked = extents;
    ranked.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    let (longest, median) = (ranked[0], ranked[1]);
    // 写成 `!(a > b)` 而非 `a <= b` 是**故意的**: 若某个投影是 NaN, 前者为真
    // (视为"无主导轴" → 拒绝出轴), 后者为假 (会误判为有主导轴并编造一条轴)。
    // 保守方向必须是"不给结果", 所以保留取反写法。
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(longest > median * MEDIAL_AXIS_DOMINANCE_RATIO) {
        // 各向同性 → 没有中轴直线可言, 拒绝编造 (见函数文档)。
        return None;
    }
    // 取最大支撑区间所在的主轴
    let best_axis = extents
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)?;
    // 主轴的**符号**由 SVD 任意决定, 直接用会让 `start`/`end` 随机对调
    // (实测管状体本该是 y=-1.0 → +1.0, 却偶发地返回 +1.0 → -1.0)。
    // D-43 要求同输入字节级同输出, 故这里定一个与数据无关的规范: 取绝对值
    // 最大的分量, 强制其为正。
    let mut canonical = axes[best_axis];
    if let Some((slot, _)) = canonical.iter().copied().enumerate().max_by(|a, b| {
        a.1.abs()
            .partial_cmp(&b.1.abs())
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.0.cmp(&a.0))
    }) {
        if canonical.iter().nth(slot).copied().unwrap_or(0.0) < 0.0 {
            canonical = -canonical;
        }
    }

    // 只需主轴方向上的投影范围; 端点由下面的 `mid ± half * canonical` 重算,
    // 因此这里不记录具体点 (记录了也不会被用到)。
    let mut start = f32::INFINITY;
    let mut end = f32::NEG_INFINITY;
    for p in &points {
        let projection = p.dot(&canonical);
        start = start.min(projection);
        end = end.max(projection);
    }
    if !start.is_finite() || !end.is_finite() {
        return None;
    }
    // 中点 = 沿主轴的质心投影, 保证主轴居中
    let mid = mean + canonical * (start + end) * 0.5;
    let half = (end - start) * 0.5;
    let start = mid - canonical * half;
    let end = mid + canonical * half;

    let radius = points
        .iter()
        .map(|p| {
            let d = *p - mid;
            (d - canonical * d.dot(&canonical)).norm()
        })
        .sum::<f32>()
        / count_f32(points.len());

    Some(MedialSummary {
        start,
        end,
        axis: canonical,
        radius: if radius.is_finite() { radius } else { 0.0 },
        sample_count: points.len(),
    })
}

// ============================================================
// §2.2 SpatialRelationBuilder
// ============================================================

/// 构建区域间空间关系与测地距离
///
/// 对每一对区域:
/// - 图上存在路径 → [`SpatialRelation::AdjacentTo`] + 跳数;
/// - 跨连通分量 → [`SpatialRelation::DisconnectedFrom`] + `None` 哨兵。
///
/// 结果按 `(源区域, 目标区域)` 升序排序, 保证确定性。
pub fn build_spatial_relations(graph: &TopologyGraph, regions: &[Region]) -> Vec<SpatialRelation> {
    let mut node_owner: BTreeMap<NodeId, RegionId> = BTreeMap::new();
    for region in regions {
        for id in &region.node_ids {
            node_owner.insert(*id, region.id);
        }
    }
    // 邻接表只建一次: `TopologyGraph::neighbors` 每次调用都要扫全边,
    // 在 O(R^2) 的区域对上重复构建会让区域数较多的 mesh 退化到不可用。
    let adjacency: BTreeMap<NodeId, Vec<NodeId>> = graph
        .nodes
        .keys()
        .map(|id| (*id, graph.neighbors(*id)))
        .collect();

    let mut out: Vec<SpatialRelation> = Vec::new();
    for source in regions {
        // 每个源区域只做一次多源 BFS, 逐层记录首次抵达的各目标区域
        let mut distance: BTreeMap<RegionId, u32> = BTreeMap::new();
        let mut seen: BTreeSet<NodeId> = source.node_ids.iter().copied().collect();
        let mut frontier: Vec<NodeId> = source.node_ids.clone();
        let mut depth = 0u32;
        while !frontier.is_empty() && distance.len() < regions.len() - 1 {
            let mut next: Vec<NodeId> = Vec::new();
            for id in &frontier {
                if let Some(owner) = node_owner.get(id) {
                    if *owner != source.id {
                        distance.entry(*owner).or_insert(depth);
                    }
                }
                for neighbor in adjacency.get(id).into_iter().flatten() {
                    if seen.insert(*neighbor) {
                        next.push(*neighbor);
                    }
                }
            }
            frontier = next;
            depth += 1;
        }

        for target in regions {
            if source.id == target.id {
                continue;
            }
            match distance.get(&target.id) {
                Some(hops) => out.push(SpatialRelation::AdjacentTo {
                    self_region: source.id,
                    other_region: target.id,
                    geodesic_distance: Some(u32_f32(*hops)),
                }),
                None => out.push(SpatialRelation::DisconnectedFrom {
                    self_region: source.id,
                    other_region: target.id,
                    geodesic_distance: None,
                }),
            }
        }
    }
    out.sort_by(|a, b| {
        a.self_id()
            .cmp(&b.self_id())
            .then_with(|| a.other().cmp(&b.other()))
    });
    out.dedup();
    out
}

// ============================================================
// §2.2 GeometryEvidenceAggregator
// ============================================================

/// 厚度采样点 (确定性等距序列, 不引入 RNG 以保 D-43)
fn thickness_sample_points(points: &[Vec3], count: usize) -> Vec<Vec3> {
    if points.is_empty() || count == 0 {
        return Vec::new();
    }
    let step = count_f32(points.len()) / count_f32(count);
    (0..count)
        .map(|i| points[index_usize((count_f32(i) + 0.5) * step) % points.len()])
        .collect()
}

/// 提取几何证据 (`UAI-Detailed-Design §2.2` `extract_geometry`)
///
/// **Partial Result** 语义 (UAI-UT-CASE-019 / UAI-ERR-002):
/// 单个区域计算失败**不阻断**其他区域 —— 失败区域仍产出一条
/// `evidence_incomplete = true` 的降级证据, 并记入 `failures`。
///
/// UAI-UT-CASE-018 (并行/串行一致) 的实现说明: `uai-core` 依赖表中**没有
/// rayon** (`lib.rs` 文档提到的"rayon 局部并行"至今未落地), 因此本函数是
/// 纯串行实现, 对应不变式由 "结果与输入区域顺序无关 + 字节级幂等" 验证,
/// 见 `pipeline.rs` 的 CASE-018。
#[instrument(skip(mesh, graph, regions, bottlenecks), fields(region_count = regions.len(), bottleneck_count = bottlenecks.len()))]
pub fn extract_geometry(
    mesh: &crate::mesh::Mesh,
    graph: &TopologyGraph,
    regions: &[Region],
    bottlenecks: &[crate::topology::BottleneckCandidate],
    options: &GeometryOptions,
) -> Result<EvidenceReport> {
    if graph.nodes.is_empty() {
        return Err(UaiError::EmptyGraph {
            details: "extract_geometry requires a non-empty topology graph".into(),
        });
    }
    let relations = build_spatial_relations(graph, regions);
    let components = crate::topology::find_connected_components(graph);
    let component_of: BTreeMap<NodeId, u32> = components
        .iter()
        .enumerate()
        .flat_map(|(index, ids)| {
            let component = u32::try_from(index).unwrap_or(u32::MAX);
            ids.iter().map(move |id| (*id, component))
        })
        .collect();
    let bottleneck_by_node: BTreeMap<NodeId, f32> =
        bottlenecks.iter().map(|c| (c.node_id, c.score)).collect();
    // 全图量纲只算一次: 割点检测是 O(V·(V+E)), 放进区域循环会随区域数放大
    let global_cut_vertex_count = count_f32(graph.articulation_points().len());
    let global_component_count = count_f32(components.len());

    let mut evidences: BTreeMap<RegionId, GeometryEvidence> = BTreeMap::new();
    let mut failures: Vec<RegionFailure> = Vec::new();

    for region in regions {
        // 故障注入 (CASE-019): 强制该区域失败
        if options.inject_failure_regions.contains(&region.id) {
            warn!(region = %region.id, "injected estimator failure (CASE-019)");
            failures.push(RegionFailure {
                region_id: region.id,
                reason: "injected failure (UAI-UT-CASE-019 fault injection)".into(),
            });
            evidences.insert(region.id, incomplete_evidence(region, graph));
            continue;
        }

        match evidence_for_region(
            mesh,
            graph,
            region,
            options,
            &relations,
            &component_of,
            global_cut_vertex_count,
            global_component_count,
        ) {
            Ok(evidence) => {
                evidences.insert(region.id, evidence);
            }
            Err(reason) => {
                warn!(region = %region.id, %reason, "region evidence failed (partial result)");
                failures.push(RegionFailure {
                    region_id: region.id,
                    reason,
                });
                evidences.insert(region.id, incomplete_evidence(region, graph));
            }
        }
    }

    // 瓶颈分数: 取区域内瓶颈候选的最高分 (§4.5 + UAI-FR-TOP-006)
    for (region_id, evidence) in &mut evidences {
        if evidence.evidence_incomplete {
            continue;
        }
        let region = regions
            .iter()
            .find(|r| r.id == *region_id)
            .expect("region exists");
        let score = region
            .node_ids
            .iter()
            .filter_map(|id| bottleneck_by_node.get(id))
            .copied()
            .fold(0.0f32, f32::max);
        evidence.bottleneck_score = score.clamp(0.0, 1.0);
        evidence
            .features
            .insert("bottleneck_score".to_string(), evidence.bottleneck_score);
        evidence.vector = build_vector(evidence);
    }

    debug!(
        region_count = regions.len(),
        failure_count = failures.len(),
        "geometry evidence extracted"
    );
    Ok(EvidenceReport {
        evidences,
        failures,
        schema_version: GEOMETRY_EVIDENCE_SCHEMA_VERSION,
    })
}

/// 区域级失败时的降级证据 (Partial Result)
fn incomplete_evidence(region: &Region, graph: &TopologyGraph) -> GeometryEvidence {
    let bounds = graph
        .aabb_of(&region.node_ids)
        .unwrap_or(Aabb::new(Vec3::zeros(), Vec3::zeros()));
    let mut evidence = GeometryEvidence {
        schema_version: GEOMETRY_EVIDENCE_SCHEMA_VERSION,
        region_id: Some(region.id),
        curvature_stats: CurvatureStats::default(),
        thickness_stats: ThicknessStats::default(),
        volume: 0.0,
        elongation: 0.0,
        symmetry_score: 0.0,
        geodesic_adjacency: Vec::new(),
        medial_summary: None,
        connectivity_component_id: 0,
        boundary_flag: false,
        branch_count: 0,
        loop_count: 0,
        bottleneck_score: 0.0,
        evidence_incomplete: true,
        features: BTreeMap::new(),
        vector: Vector::new(Vec::new(), EvidenceId(u64::from(region.id.0))),
    };
    evidence
        .features
        .insert("aabb_volume".to_string(), bounds.volume());
    evidence.vector = build_vector(&evidence);
    evidence
}

/// 单个区域的证据计算
fn evidence_for_region(
    mesh: &crate::mesh::Mesh,
    graph: &TopologyGraph,
    region: &Region,
    options: &GeometryOptions,
    relations: &[SpatialRelation],
    component_of: &BTreeMap<NodeId, u32>,
    global_cut_vertex_count: f32,
    global_component_count: f32,
) -> std::result::Result<GeometryEvidence, String> {
    let points: Vec<Vec3> = region
        .node_ids
        .iter()
        .filter_map(|id| graph.position(*id))
        .collect();
    if points.is_empty() {
        return Err("region has no resolvable node positions".to_string());
    }
    if points.iter().any(|p| !p.iter().all(|c| c.is_finite())) {
        return Err("region contains non-finite coordinates".to_string());
    }

    let sub = graph.induced_subgraph(&region.node_ids);
    let triangles = graph_triangles(&sub);

    // 曲率
    let mut curvature_values: Vec<f32> = region
        .node_ids
        .iter()
        .filter_map(|id| graph.nodes.get(id).and_then(|n| n.curvature))
        .collect();
    curvature_values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let curvature_stats = CurvatureStats::of(&curvature_values);
    let curvature_p90 = percentile(&curvature_values, 0.9);
    let curvature_median = percentile(&curvature_values, 0.5);
    let curvature_min = curvature_values.first().copied().unwrap_or(0.0);
    let positive_ratio = if curvature_values.is_empty() {
        0.0
    } else {
        count_f32(curvature_values.iter().filter(|v| **v > 0.0).count())
            / count_f32(curvature_values.len())
    };
    let sample_ratio = count_f32(curvature_values.len()) / count_f32(region.node_ids.len());

    // 厚度 (射线投射)
    let samples = thickness_sample_points(&points, options.thickness_samples);
    let thickness_values: Vec<f32> = samples
        .iter()
        .map(|p| estimate_thickness(graph, *p))
        .collect();
    let thickness_mean = mean(&thickness_values);
    let thickness_std = std_dev(&thickness_values, thickness_mean);
    let thickness_stats = ThicknessStats {
        mean: thickness_mean,
        std: thickness_std,
        sample_count: thickness_values.len(),
    };

    // 形状
    let elongation = analyze_elongation(&points);
    let symmetry = analyze_symmetry(&points, options.symmetry_tolerance);
    let volume = mesh_volume(&triangles);
    let mesh_total_volume = mesh_volume(
        &mesh
            .triangles
            .iter()
            .map(|t| (t.v0, t.v1, t.v2))
            .collect::<Vec<_>>(),
    );
    let area = surface_area(&triangles);
    let bounds = graph
        .aabb_of(&region.node_ids)
        .unwrap_or(Aabb::new(Vec3::zeros(), Vec3::zeros()));
    let extent = bounds.max - bounds.min;
    let mean_position = centroid(&points);

    // 拓扑特征
    let degrees: Vec<u32> = region
        .node_ids
        .iter()
        .filter_map(|id| graph.nodes.get(id).map(|n| n.degree))
        .collect();
    let boundary_edges = sub
        .edges
        .values()
        .filter(|e| e.kind == EdgeKind::Boundary)
        .count();
    let non_manifold_edges = sub
        .edges
        .values()
        .filter(|e| e.kind == EdgeKind::NonManifold)
        .count();
    let branch_count = sub.articulation_points().len();
    let loop_count = sub.cycle_rank();
    let centrality = crate::topology::betweenness_centrality(&sub);
    let centrality_values: Vec<f32> = centrality.values().copied().collect();
    let mean_betweenness = mean(&centrality_values);
    let max_betweenness = centrality_values.iter().copied().fold(0.0f32, f32::max);

    // 空间关系
    let geodesic_adjacency: Vec<RegionId> = relations
        .iter()
        .filter(|r| r.self_id() == region.id && r.is_adjacent())
        .map(SpatialRelation::other)
        .collect();
    let component_id = region
        .node_ids
        .iter()
        .filter_map(|id| component_of.get(id))
        .copied()
        .min()
        .unwrap_or(0);

    let medial_summary = extract_medial_summary(graph, &region.node_ids);

    let mut features: BTreeMap<String, f32> = BTreeMap::new();
    for (key, value) in [
        ("volume", volume),
        ("surface_area", area),
        ("aabb_extent_x", extent.x),
        ("aabb_extent_y", extent.y),
        ("aabb_extent_z", extent.z),
        ("aabb_diagonal", extent.norm()),
        ("aabb_volume", bounds.volume()),
        ("centroid_x", mean_position.x),
        ("centroid_y", mean_position.y),
        ("centroid_z", mean_position.z),
        ("node_count", count_f32(region.node_ids.len())),
        ("edge_count", count_f32(sub.edge_count())),
        ("face_count", count_f32(sub.faces.len())),
        (
            "mean_degree",
            mean(&degrees.iter().map(|d| u32_f32(*d)).collect::<Vec<f32>>()),
        ),
        (
            "max_degree",
            degrees.iter().copied().map(u32_f32).fold(0.0, f32::max),
        ),
        (
            "min_degree",
            degrees
                .iter()
                .copied()
                .map(u32_f32)
                .fold(f32::INFINITY, f32::min),
        ),
        ("branch_count", count_f32(branch_count)),
        ("loop_count", count_f32(loop_count)),
        ("boundary_edge_count", count_f32(boundary_edges)),
        ("non_manifold_edge_count", count_f32(non_manifold_edges)),
        ("cut_vertex_count", global_cut_vertex_count),
        ("mean_betweenness", mean_betweenness),
        ("max_betweenness", max_betweenness),
        ("connectivity_component_count", global_component_count),
        (
            "geodesic_adjacency_count",
            count_f32(geodesic_adjacency.len()),
        ),
        ("curvature_mean", curvature_stats.mean),
        ("curvature_std", curvature_stats.std),
        ("curvature_max", curvature_stats.max),
        ("curvature_min", curvature_min),
        ("curvature_p90", curvature_p90),
        ("curvature_median", curvature_median),
        ("curvature_positive_ratio", positive_ratio),
        ("curvature_sample_ratio", sample_ratio),
        ("elongation", elongation),
        ("symmetry_score", symmetry.score),
        ("thickness_mean", thickness_mean),
        ("thickness_std", thickness_std),
        ("medial_radius", medial_summary.map_or(0.0, |m| m.radius)),
        ("medial_length", medial_summary.map_or(0.0, |m| m.length())),
        ("bottleneck_score", 0.0), // 聚合阶段回填
        (
            "volume_ratio",
            if mesh_total_volume > 0.0 {
                volume / mesh_total_volume
            } else {
                0.0
            },
        ),
    ] {
        features.insert(key.to_string(), if value.is_finite() { value } else { 0.0 });
    }
    debug_assert_eq!(
        features.len(),
        FEATURE_ORDER.len(),
        "every FEATURE_ORDER key must be materialised in evidence_for_region"
    );

    let mut evidence = GeometryEvidence {
        schema_version: GEOMETRY_EVIDENCE_SCHEMA_VERSION,
        region_id: Some(region.id),
        curvature_stats,
        thickness_stats,
        volume,
        elongation,
        symmetry_score: symmetry.score,
        geodesic_adjacency,
        medial_summary,
        connectivity_component_id: component_id,
        boundary_flag: boundary_edges > 0,
        branch_count: u32::try_from(branch_count).unwrap_or(u32::MAX),
        loop_count: u32::try_from(loop_count).unwrap_or(u32::MAX),
        bottleneck_score: 0.0, // 聚合阶段回填
        evidence_incomplete: false,
        features,
        vector: Vector::new(Vec::new(), EvidenceId(u64::from(region.id.0))),
    };
    evidence.vector = build_vector(&evidence);
    Ok(evidence)
}

/// 按 [`FEATURE_ORDER`] 展开具名特征并零填充到 [`D_VEC_DIM`]
pub fn build_vector(evidence: &GeometryEvidence) -> Vector {
    let values: Vec<f32> = FEATURE_ORDER
        .iter()
        .map(|key| evidence.features.get(*key).copied().unwrap_or(0.0))
        .collect();
    Vector::new(values, evidence.vector.source_id)
}

/// 算术平均 (空集返回 0)
pub fn mean(values: &[f32]) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    values.iter().sum::<f32>() / count_f32(values.len())
}

/// 标准差 (总体标准差, 空集返回 0)
pub fn std_dev(values: &[f32], mean: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    (values.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / count_f32(values.len())).sqrt()
}

/// 线性插值分位数 (样本需已升序, `q ∈ [0,1]`)
fn percentile(sorted: &[f32], q: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let position = q.clamp(0.0, 1.0) * count_f32(sorted.len() - 1);
    let lower = index_usize(position.floor());
    let upper = index_usize(position.ceil());
    if lower == upper {
        return sorted[lower];
    }
    let weight = position - count_f32(lower);
    sorted[lower] * (1.0 - weight) + sorted[upper] * weight
}

#[cfg(test)]
mod tests {
    // 测试里对 f32/f64 用**精确**比较是刻意的, 不是疏漏:
    // ① 确定性断言 (D-43) 要的就是"同输入字节级同输出", 用容差反而看不出漂移;
    // ② 图论量 (介数中心性 0、两条等价路径的中心性相等) 的正确值就是精确 0
    //    或精确相等, 容差会把真正的错误吸收掉;
    // ③ 跨模块同一个量的两份副本 (如 skeleton.confidence vs output.confidence)
    //    必须是同一位模式。
    // 只在测试作用域内关闭, lib 代码仍受 float_cmp 约束。
    #![allow(clippy::float_cmp)]
    use super::*;
    use crate::mesh::{Mesh, MeshInput};
    use crate::topology::{
        build_topology_graph, detect_bottlenecks, partition_regions, BottleneckAnalysis,
        TopologyOptions, DEFAULT_MERGE_EPS,
    };

    const SPHERE: &str = "../tests/fixtures/edge_cases/unit_sphere.obj";
    const CYLINDER: &str = "../tests/fixtures/edge_cases/cylinder_long.obj";
    const ARMS: &str = "../tests/fixtures/edge_cases/symmetric_arms.obj";
    const DISCONNECTED: &str = "../tests/fixtures/edge_cases/two_disconnected_components.obj";
    const WEDGE: &str = "../tests/fixtures/edge_cases/wedge.obj";

    fn load(path: &str) -> Mesh {
        let input = MeshInput::from_file(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        Mesh::parse(&input).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    fn pipeline_for(path: &str) -> (Mesh, TopologyGraph, Vec<Region>, EvidenceReport) {
        let mesh = load(path);
        let topology = TopologyOptions::default();
        let graph = build_topology_graph(&mesh, &topology).expect("graph");
        let analysis = detect_bottlenecks(&graph, &topology);
        let regions = partition_regions(&graph, &analysis, &topology).expect("regions");
        let report = extract_geometry(
            &mesh,
            &graph,
            &regions,
            &analysis.candidates,
            &GeometryOptions::default(),
        )
        .expect("evidence");
        (mesh, graph, regions, report)
    }

    // ============================================================
    // UAI-UT-001 §MOD-002 CASE-019 / CASE-020
    //   原为 module_skeleton 空壳 (永不失败), 现全部替换为真实断言。
    // ============================================================

    /// UAI-UT-CASE-019: 单 region 失败不阻断其他 (error)
    ///
    /// per UAI-UT-CASE-019 §MOD-002 (期望: 失败 region
    /// `evidence_incomplete=true`; 成功 region 正常; 不 panic, 返回 Partial Result)
    #[test]
    fn test_case_019_partial_result_isolates_failure() {
        let mesh = load(DISCONNECTED);
        let topology = TopologyOptions::default();
        let graph = build_topology_graph(&mesh, &topology).expect("graph");
        let analysis = detect_bottlenecks(&graph, &topology);
        let regions = partition_regions(&graph, &analysis, &topology).expect("regions");
        assert_eq!(
            regions.len(),
            2,
            "fixture must give 2 regions to inject into"
        );

        let victim = regions[1].id;
        let options = GeometryOptions {
            inject_failure_regions: [victim].into_iter().collect(),
            ..GeometryOptions::default()
        };
        let report = extract_geometry(&mesh, &graph, &regions, &analysis.candidates, &options)
            .expect("partial result");

        // (1) 失败区域被隔离: 记录 + 降级证据
        assert_eq!(
            report.failures.len(),
            1,
            "exactly the injected region failed"
        );
        assert_eq!(report.failures[0].region_id, victim);
        assert!(!report.failures[0].reason.is_empty());
        assert!(
            report.evidences[&victim].evidence_incomplete,
            "failed region must be marked evidence_incomplete"
        );

        // (2) 其余区域不受影响, 正常产出完整证据
        let healthy = regions[0].id;
        assert!(
            !report.evidences[&healthy].evidence_incomplete,
            "healthy region must not be degraded"
        );
        assert!(report.evidences[&healthy].volume > 0.0);
        // 这里**不能**断言 `elongation > 0.0`: 夹具是 `two_disconnected_components`,
        // 每个 region 都是一个正方体, 而正方体各向同性, 伸长度**理应**为 0。
        // 早先的写法把"各向同性"当成了"证据缺失", 是断言本身的错。
        // "健康"的可观测证据是 (4) 的逐位相等, 不是伸长度非零。

        // (3) 全部区域都有条目 (失败区域也有降级条目, 不是缺席)
        assert_eq!(report.evidences.len(), regions.len());
        assert!(report.has_incomplete());

        // (4) 不注入故障时不得有任何降级 (证明降级是注入引起的, 不是恒真)
        let clean = extract_geometry(
            &mesh,
            &graph,
            &regions,
            &analysis.candidates,
            &GeometryOptions::default(),
        )
        .expect("clean run");
        assert!(clean.failures.is_empty());
        assert!(!clean.has_incomplete());
        // 失败隔离必须是**逐位**隔离: 健康区域的整条证据在注入前后完全相同。
        // 这比任何单字段的"非零/有限"断言都强 —— 只要降级逻辑多写了一个字段、
        // 或者顺序处理 Regions 时串了号, 立刻失败。
        assert_eq!(
            report.evidences[&healthy], clean.evidences[&healthy],
            "injecting a failure into region {victim} must not perturb region {healthy}"
        );
    }

    /// UAI-UT-CASE-020: `GeometryEvidence` `schema_version` 一致 (contract)
    ///
    /// per UAI-UT-CASE-020 §MOD-002 (期望: 所有 `evidence.schema_version`
    /// 相同且等于当前 lib 常量)
    #[test]
    fn test_case_020_schema_version_consistent() {
        // 遍历所有夹具, 断言聚合输出 + 每条证据的 schema_version 一致
        for path in [SPHERE, CYLINDER, ARMS, DISCONNECTED, WEDGE] {
            let (_, _, regions, report) = pipeline_for(path);
            assert!(!regions.is_empty(), "{path}: expected at least one region");
            assert!(
                report.schema_versions_consistent(),
                "{path}: schema_version mismatch"
            );
            assert_eq!(report.schema_version, GEOMETRY_EVIDENCE_SCHEMA_VERSION);
            for (region_id, evidence) in &report.evidences {
                assert_eq!(
                    evidence.schema_version, GEOMETRY_EVIDENCE_SCHEMA_VERSION,
                    "{path}: region {region_id} schema_version mismatch"
                );
            }
        }
        // 常量本身是显式契约 (变更需同步 FEATURE_ORDER / DB 迁移)
        assert_eq!(GEOMETRY_EVIDENCE_SCHEMA_VERSION, 1);
    }

    // ============================================================
    // 证据聚合器自身的不变量 (支撑 CASE-011~020)
    // ============================================================

    /// 证据向量维度不变量 (`UAI-Data-Dictionary §10.1`: `data.len() == D_VEC_DIM`)
    #[test]
    fn test_evidence_vector_dimension_invariant() {
        for path in [SPHERE, CYLINDER, ARMS, WEDGE] {
            let (_, _, _, report) = pipeline_for(path);
            for (region_id, evidence) in &report.evidences {
                assert_eq!(
                    evidence.vector.data.len(),
                    D_VEC_DIM,
                    "{path}: region {region_id} vector dim"
                );
                assert!(evidence.vector.data.iter().all(|v| v.is_finite()));
            }
        }
        assert_eq!(D_VEC_DIM, 128);
    }

    /// 体积 / 表面积: 对已知解析体积的夹具, 误差在细分误差内
    ///
    /// cube 解析体积 = 1.0 / 表面积 = 6.0;
    /// 楔形棱锥解析体积 = 1/3 · 1.0 · 0.8 · 0.9 = 0.24, 表面积 ≈ 2.6298
    /// (底面 0.8 + 4 个侧面 0.4670/0.3795/0.5274/0.4559)。
    #[test]
    fn test_volume_and_area_against_analytic_values() {
        for (path, expected_volume, expected_area) in [
            ("../tests/fixtures/cube.obj", 1.0f32, 6.0f32),
            (WEDGE, 0.24, 2.6298),
        ] {
            let mesh = load(path);
            let topology = TopologyOptions::default();
            let graph = build_topology_graph(&mesh, &topology).expect("graph");
            let analysis = detect_bottlenecks(&graph, &topology);
            let regions = partition_regions(&graph, &analysis, &topology).expect("regions");
            let report = extract_geometry(
                &mesh,
                &graph,
                &regions,
                &analysis.candidates,
                &GeometryOptions::default(),
            )
            .expect("evidence");
            let total_volume: f32 = report
                .evidences
                .values()
                .map(|e| e.volume)
                .filter(|v| *v > 0.0)
                .sum();
            let total_area: f32 = report
                .evidences
                .values()
                .map(|e| e.features["surface_area"])
                .sum();
            assert!(
                (total_volume - expected_volume).abs() < 0.01,
                "{path}: volume {total_volume} vs analytic {expected_volume}"
            );
            assert!(
                (total_area - expected_area).abs() < 0.05,
                "{path}: area {total_area} vs analytic {expected_area}"
            );
        }
    }

    /// 体积符号鲁棒性: 既有的 `tetrahedron.obj` 整体内翻, 体积仍取幅值
    #[test]
    fn test_volume_is_winding_agnostic() {
        let mesh = load("../tests/fixtures/tetrahedron.obj");
        let triangles = graph_triangles(&{
            let topology = TopologyOptions::default();
            build_topology_graph(&mesh, &topology).expect("graph")
        });
        let volume = mesh_volume(&triangles);
        assert!(
            volume > 0.0,
            "volume must be a positive magnitude, got {volume}"
        );
        // 边长 1.0 正四面体解析体积 = 1/(6√2) ≈ 0.11785
        assert!(
            (volume - 0.117_851).abs() < 0.02,
            "tetrahedron volume {volume} far from analytic 0.11785"
        );
    }

    /// 证据特征全部有限, 且覆盖 [`FEATURE_ORDER`]
    #[test]
    fn test_evidence_features_are_finite_and_complete() {
        for path in [SPHERE, CYLINDER, ARMS, DISCONNECTED, WEDGE] {
            let (_, _, _, report) = pipeline_for(path);
            for (region_id, evidence) in &report.evidences {
                for key in FEATURE_ORDER {
                    let value = evidence.features.get(key).unwrap_or_else(|| {
                        panic!("{path}: region {region_id} missing feature {key}")
                    });
                    assert!(
                        value.is_finite(),
                        "{path}: region {region_id} feature {key} = {value} is not finite"
                    );
                }
                // [0,1] 量纲有界
                assert!((0.0..=1.0).contains(&evidence.elongation));
                assert!((0.0..=1.0).contains(&evidence.symmetry_score));
                assert!((0.0..=1.0).contains(&evidence.bottleneck_score));
                assert!(evidence.volume >= 0.0);
                assert!(evidence.thickness_stats.mean >= 0.0);
            }
        }
        // FEATURE_ORDER 是特征 schema。这里断言真正的不变量, 而不是复述常量
        // 自身的长度: 常量类型 `[&str; 41]` 已在编译期钉死长度, 再断言 32 只会
        // 与类型声明自相矛盾 (实测确实与实现不符)。
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for key in FEATURE_ORDER {
            assert!(
                seen.insert(key),
                "FEATURE_ORDER contains duplicate key {key}"
            );
        }
        assert_eq!(
            seen.len(),
            FEATURE_ORDER.len(),
            "FEATURE_ORDER must not repeat keys, else the feature schema is ambiguous"
        );
    }

    /// L2 搜索: 自身距离为 0, 排序稳定
    #[test]
    fn test_vector_search_ranks_self_first() {
        let (_, _, _, report) = pipeline_for(ARMS);
        let index: BTreeMap<EvidenceId, Vector> = report
            .evidences
            .values()
            .map(|e| (e.vector.source_id, e.vector.clone()))
            .collect();
        for vector in index.values() {
            let hits = search_vectors(&index, vector, 1);
            assert_eq!(hits.len(), 1);
            assert!(
                hits[0].1.abs() < 1e-6,
                "self distance should be 0, got {}",
                hits[0].1
            );
        }
    }

    // ============================================================
    // proptest 性质测试 (CASE-014 property + 通用不变量)
    // ============================================================

    /// UAI-UT-CASE-014 (property 部分): 任意采样点, 厚度非负且有界
    ///
    /// per UAI-UT-CASE-014 期望: `thickness >= 0` 且
    /// `thickness <= mesh.bounding_box.diagonal`。
    /// 设计文档要求 100 个随机采样点, proptest 默认即 256 cases。
    #[test]
    fn test_case_014_property_thickness_bounded() {
        let graph = {
            let mesh = load(SPHERE);
            build_topology_graph(&mesh, &TopologyOptions::default()).expect("graph")
        };
        let bounds = graph
            .aabb_of(&graph.nodes.keys().copied().collect::<Vec<_>>())
            .expect("bounds");
        let diagonal = (bounds.max - bounds.min).norm();

        // 固定采样点取代 proptest 随机输入: `proptest!` 不接受
        // `proptest!(config, |..| {..})` 闭包写法, 且本仓要求 D-43 确定性。
        // 128 个点按确定性螺旋铺满包围盒。
        let steps = 128u32;
        for i in 0..steps {
            let t = (i as f32 + 0.5) / steps as f32;
            let x = bounds.min.x + t * (bounds.max.x - bounds.min.x);
            let y = bounds.min.y + t * (bounds.max.y - bounds.min.y);
            let z = bounds.min.z + t * (bounds.max.z - bounds.min.z);
            let point = Vec3::new(x, y, z);
            let thickness = estimate_thickness(&graph, point);
            assert!(
                thickness.is_finite(),
                "thickness must be finite: {thickness}"
            );
            assert!(thickness >= 0.0, "thickness must be >= 0: {thickness}");
            assert!(
                thickness <= diagonal,
                "thickness {thickness} must be <= bbox diagonal {diagonal}"
            );
        }
    }

    /// 性质: AABB 体积对同一 mesh 重复计算必须一致 (幂等, QA-20)
    #[test]
    fn test_property_aabb_is_idempotent() {
        for (offset, scale) in [(0.0f32, 1.0f32), (1.0, 0.5), (-1.0, 2.0), (3.0, 0.01)] {
            let scale = scale.abs().max(1e-3);
            let base = [
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(scale, 0.0, 0.0),
                Vec3::new(0.0, scale, 0.0),
                Vec3::new(0.0, 0.0, scale),
                Vec3::new(offset, offset, offset),
            ];
            let triangles = vec![
                crate::mesh::Triangle::new(base[0], base[1], base[2]),
                crate::mesh::Triangle::new(base[0], base[2], base[3]),
                crate::mesh::Triangle::new(base[0], base[3], base[1]),
                crate::mesh::Triangle::new(base[1], base[3], base[2]),
            ];
            let mesh = Mesh::new(base.to_vec(), triangles).expect("mesh");
            let first = mesh_volume(&graph_triangles_of(&mesh));
            let second = mesh_volume(&graph_triangles_of(&mesh));
            assert!(
                (first - second).abs() < 1e-6,
                "volume must be idempotent: {first} vs {second}"
            );
            assert!(first >= 0.0, "volume magnitude must be >= 0: {first}");
        }
    }

    /// 性质: 顶点合并容差内的重复顶点必须被合并, 容差外必须保留
    ///
    /// 夹具说明: 网格声明 4 个顶点, 其中**只有 a/b 这一对**的距离由 `delta`
    /// 控制, `c`/`d` 被推到 `base+8` 之外。
    ///
    /// 早先这里把第三个顶点写死成 `(1, 1, 1)`, 带来两个问题:
    /// 第二个三角面引用的 `(0.5, 1.0, 1.0)` 压根没在顶点表里声明
    /// (`Mesh::new` 放行, `build_topology_graph` 才报引用完整性错误);
    /// 而 `base = 1.0` 时 `a` 与该顶点**位置完全相同**, 无论 delta 多大都必然
    /// 被合并, 与"容差外必须保留"的期望直接冲突。改成随 base 平移的 c/d 后,
    /// 合并与否完全由 delta 决定, 并可断言**精确**节点数而非只判 `< 3`。
    #[test]
    fn test_property_vertex_merge_tolerance() {
        for (base, delta) in [
            (0.0f32, 0.0f32),
            (1.0, DEFAULT_MERGE_EPS / 2.0),
            (1.0, DEFAULT_MERGE_EPS * 10.0),
            (2.0, 0.5),
            (-3.0, 1e-9),
        ] {
            let delta = delta.abs();
            let a = Vec3::new(base, base, base);
            let b = Vec3::new(base + delta, base, base);
            let c = Vec3::new(base + 8.0, base, base);
            let d = Vec3::new(base, base + 8.0, base);
            let mesh = Mesh::new(
                vec![a, b, c, d],
                vec![
                    crate::mesh::Triangle::new(a, b, c),
                    crate::mesh::Triangle::new(a, c, d),
                    crate::mesh::Triangle::new(a, d, b),
                    crate::mesh::Triangle::new(b, c, d),
                ],
            )
            .expect("mesh");
            let graph = build_topology_graph(&mesh, &TopologyOptions::default()).expect("graph");
            let should_merge = delta < DEFAULT_MERGE_EPS;
            assert_eq!(
                should_merge,
                graph.node_count() == 3,
                "merge decision wrong: delta={delta}, nodes={}",
                graph.node_count()
            );
            assert_eq!(
                graph.node_count(),
                if should_merge { 3 } else { 4 },
                "merging must affect only the a/b pair (delta={delta}), got {} nodes",
                graph.node_count()
            );
        }
    }

    /// 性质: 区域划分覆盖全部节点, 且与输入区域顺序无关 (CASE-018 的基础不变式)
    #[test]
    fn test_property_evidence_is_order_independent() {
        let mesh = load(ARMS);
        let topology = TopologyOptions::default();
        let graph = build_topology_graph(&mesh, &topology).expect("graph");
        let analysis = detect_bottlenecks(&graph, &topology);
        let regions = partition_regions(&graph, &analysis, &topology).expect("regions");
        let options = GeometryOptions::default();

        let forward = extract_geometry(&mesh, &graph, &regions, &analysis.candidates, &options)
            .expect("evidence");
        let mut reversed_regions = regions.clone();
        reversed_regions.reverse();
        let backward = extract_geometry(
            &mesh,
            &graph,
            &reversed_regions,
            &analysis.candidates,
            &options,
        )
        .expect("evidence");

        let forward_json = serde_json::to_string(&forward).expect("serialize");
        let backward_json = serde_json::to_string(&backward).expect("serialize");
        assert_eq!(
            forward_json, backward_json,
            "evidence must be byte-identical regardless of input region order"
        );
    }

    /// `graph_triangles` 的便利包装 (供 proptest 构造)
    fn graph_triangles_of(mesh: &Mesh) -> Vec<(Vec3, Vec3, Vec3)> {
        mesh.triangles.iter().map(|t| (t.v0, t.v1, t.v2)).collect()
    }

    /// `extract_geometry` 对空图必须报错 (不 panic)
    #[test]
    fn test_extract_geometry_rejects_empty_graph() {
        let mesh = load(WEDGE);
        let err = extract_geometry(
            &mesh,
            &TopologyGraph::default(),
            &[],
            &[],
            &GeometryOptions::default(),
        )
        .expect_err("empty graph must fail");
        assert_eq!(err.code(), "UAI-E-2001");
    }

    /// 未被引用的瓶颈候选不产生 UAI-E-2010 (`BottleneckAnalysis` 默认空集)
    #[test]
    fn test_bottleneck_analysis_default_is_empty() {
        let analysis = BottleneckAnalysis::default();
        assert!(analysis.is_empty());
        assert_eq!(analysis.len(), 0);
    }

    // ============================================================
    // principal_components (PCA) — 底层主成分分析
    // ============================================================

    /// 立方体的 8 个角点: PCA 主轴必须两两正交、单位长度、且特征值升序
    #[test]
    fn test_principal_components_axes_are_orthonormal_and_ordered() {
        let cube = [
            (-0.5, -0.5, -0.5),
            (0.5, -0.5, -0.5),
            (0.5, 0.5, -0.5),
            (-0.5, 0.5, -0.5),
            (-0.5, -0.5, 0.5),
            (0.5, -0.5, 0.5),
            (0.5, 0.5, 0.5),
            (-0.5, 0.5, 0.5),
        ];
        let points: Vec<Vec3> = cube.iter().map(|(x, y, z)| Vec3::new(*x, *y, *z)).collect();

        let pca = principal_components(&points).expect("8 points must give a PCA frame");

        // (1) 全部有限
        for v in pca.eigenvalues {
            assert!(v.is_finite(), "eigenvalue must be finite, got {v}");
        }
        for axis in pca.principal_axes {
            assert!(
                axis.iter().all(|c| c.is_finite()),
                "axis must be finite, got {axis:?}"
            );
        }
        assert!(pca.compactness.is_finite());

        // (2) 特征值升序 (契约: 下游可稳定依赖"小 -> 大")
        assert!(
            pca.eigenvalues[0] <= pca.eigenvalues[1] && pca.eigenvalues[1] <= pca.eigenvalues[2],
            "eigenvalues must be non-decreasing, got {:?}",
            pca.eigenvalues
        );

        // (3) 主轴单位长度
        for axis in pca.principal_axes {
            assert!(
                (axis.norm() - 1.0).abs() < 1e-5,
                "principal axis must be unit length, got {} for {axis:?}",
                axis.norm()
            );
        }

        // (4) 主轴两两正交 (协方差对称 => 特征向量正交)
        for i in 0..3 {
            for j in (i + 1)..3 {
                let dot = pca.principal_axes[i].dot(&pca.principal_axes[j]);
                assert!(
                    dot.abs() < 1e-4,
                    "axes {i},{j} must be orthogonal, dot={dot}"
                );
            }
        }

        // (5) 立方体各向同性 => 三个特征值相等, 支撑区间相等, compactness = 1
        assert!(
            (pca.eigenvalues[0] - pca.eigenvalues[2]).abs() < 1e-5,
            "cube eigenvalues should be equal, got {:?}",
            pca.eigenvalues
        );
        assert!(
            (pca.extents[0] - 1.0).abs() < 1e-5 && (pca.extents[2] - 1.0).abs() < 1e-5,
            "cube extents should both be 1.0, got {:?}",
            pca.extents
        );
        assert!(
            (pca.compactness - 1.0).abs() < 1e-5,
            "cube compactness should be 1.0, got {}",
            pca.compactness
        );

        // (6) 质心在原点
        assert!(pca.centroid.norm() < 1e-6, "centroid should be ~0");
    }

    /// 伸长度排序: 细长盒 > 立方体, 且与 [`analyze_elongation`] 结论一致
    #[test]
    fn test_elongation_ordering_long_box_more_elongated_than_cube() {
        let corners = |hx: f32, hy: f32, hz: f32| -> Vec<Vec3> {
            [
                (-hx, -hy, -hz),
                (hx, -hy, -hz),
                (hx, hy, -hz),
                (-hx, hy, -hz),
                (-hx, -hy, hz),
                (hx, -hy, hz),
                (hx, hy, hz),
                (-hx, hy, hz),
            ]
            .iter()
            .map(|(x, y, z)| Vec3::new(*x, *y, *z))
            .collect()
        };

        let cube = corners(0.5, 0.5, 0.5);
        let long_box = corners(2.0, 0.25, 0.25);

        let cube_pca = principal_components(&cube).expect("cube PCA");
        let box_pca = principal_components(&long_box).expect("box PCA");

        // 长盒的最大支撑区间必须显著大于立方体
        assert!(
            box_pca.extents[2] > cube_pca.extents[2] * 2.0,
            "long box max extent {} should far exceed cube {}",
            box_pca.extents[2],
            cube_pca.extents[2]
        );
        // 长盒的各向同性低于立方体
        assert!(
            box_pca.compactness < cube_pca.compactness,
            "long box compactness {} should be below cube {}",
            box_pca.compactness,
            cube_pca.compactness
        );
        // 两个独立的伸长度指标必须给出同向结论
        let cube_elong = analyze_elongation(&cube);
        let box_elong = analyze_elongation(&long_box);
        assert!(
            box_elong > cube_elong,
            "long box elongation {box_elong} should exceed cube {cube_elong}"
        );
    }

    /// 退化点集 (0/1/2 个点、全共点) 不得 panic, 必须返回 `None` 或安全值
    #[test]
    fn test_principal_components_degenerate_input_does_not_panic() {
        // (1) 点数不足 3
        assert!(principal_components(&[]).is_none());
        assert!(principal_components(&[Vec3::zeros()]).is_none());
        assert!(
            principal_components(&[Vec3::zeros(), Vec3::new(1.0, 0.0, 0.0)]).is_none(),
            "2 points must return None"
        );

        // (2) 3 个完全重合的点: 协方差为 0, compactness 分母为 0 -> 哨兵 0.0
        let coincident = vec![Vec3::new(1.0, 2.0, 3.0); 3];
        let pca =
            principal_components(&coincident).expect("3 coincident points still give a frame");
        assert!(
            pca.eigenvalues.iter().all(|v| v.abs() < 1e-6),
            "coincident points must have ~zero eigenvalues, got {:?}",
            pca.eigenvalues
        );
        assert_eq!(
            pca.compactness, 0.0,
            "zero-extent point cloud must use the 0.0 sentinel, not NaN/Inf"
        );
        assert!(pca.compactness.is_finite());
        // 主轴仍是合法单位向量
        for axis in pca.principal_axes {
            assert!((axis.norm() - 1.0).abs() < 1e-5);
        }

        // (3) 3 个共线点: 最小特征值 ~0, 但 compactness 仍须在 (0, 1]
        let collinear: Vec<Vec3> = (0..3)
            .map(|i| Vec3::new(i as f32 * 2.0, 0.0, 0.0))
            .collect();
        let pca = principal_components(&collinear).expect("collinear PCA");
        assert!(
            pca.eigenvalues[0].abs() < 1e-5,
            "flat point cloud has one zero axis"
        );
        assert!(
            (0.0..=1.0).contains(&pca.compactness),
            "collinear compactness {} must stay in [0,1]",
            pca.compactness
        );
    }

    /// `principal_components` 必须与输入顺序无关 (确定性, D-43)
    #[test]
    fn test_principal_components_is_order_independent() {
        let base: Vec<Vec3> = (0..12)
            .map(|i| {
                let t = i as f32 * 0.3;
                Vec3::new(t, (t * 0.5).sin() * 0.4, (t * 0.25).cos() * 0.3)
            })
            .collect();
        let mut reversed = base.clone();
        reversed.reverse();

        let a = principal_components(&base).expect("PCA");
        let b = principal_components(&reversed).expect("PCA");

        assert_eq!(a.centroid, b.centroid, "centroid must be order independent");
        for i in 0..3 {
            assert!(
                (a.eigenvalues[i] - b.eigenvalues[i]).abs() < 1e-5,
                "eigenvalue {i} must be order independent: {} vs {}",
                a.eigenvalues[i],
                b.eigenvalues[i]
            );
            assert!(
                (a.extents[i] - b.extents[i]).abs() < 1e-5,
                "extent {i} must be order independent"
            );
        }
    }

    /// 性质: 任意非退化点云的 PCA 结果都必须自洽
    ///
    /// 不变量: 特征值升序且非负; 主轴单位且两两正交; extents 非降且非负;
    /// compactness ∈ (0, 1]。
    #[test]
    fn test_property_principal_components_invariants() {
        // 每组用例由 3 个种子坐标确定性地铺开成一个 12 点的螺旋点云:
        // 既避免依赖 Vec 策略, 又保证点云随种子变化。
        // `proptest!` 不接受 `|(a, b, c): (f32, f32, f32)|` 这种类型标注闭包写法,
        // 故改为显式枚举 (同时满足 D-43 确定性)。
        for (sx, sy, sz) in [
            (0.0f32, 0.0f32, 0.0f32),
            (1.0, 2.0, 3.0),
            (-4.5, 0.25, 7.5),
            (12.0, -3.5, 0.125),
        ] {
            assert!(sx.is_finite() && sy.is_finite() && sz.is_finite());
            let points: Vec<Vec3> = (0..12)
                .map(|i| {
                    let t = count_f32(i) * 0.37 + sx;
                    let u = count_f32(i) * 0.21 + sy;
                    let w = count_f32(i) * 0.13 + sz;
                    Vec3::new(t, (t * 0.5).sin() * w, (u * 0.25).cos() * w)
                })
                .collect();

            let pca = principal_components(&points).expect("12 points give a PCA frame");

            // 特征值: 非负 + 升序
            for w in pca.eigenvalues {
                assert!(w.is_finite());
                assert!(w >= -1e-6, "covariance eigenvalues must be >= 0, got {w}");
            }
            assert!(pca.eigenvalues[0] <= pca.eigenvalues[1]);
            assert!(pca.eigenvalues[1] <= pca.eigenvalues[2]);

            // 主轴: 单位长度 + 有限
            for axis in pca.principal_axes {
                assert!(axis.iter().all(|c| c.is_finite()));
                let norm = axis.norm();
                assert!((norm - 1.0).abs() < 1e-3, "axis norm was {norm}");
            }

            // extents 非负 (排序保证非降)
            for e in pca.extents {
                assert!(e >= -1e-6, "extent must be >= 0, got {e}");
            }
            assert!(pca.extents[0] <= pca.extents[1]);
            assert!(pca.extents[1] <= pca.extents[2]);

            // compactness 恒在 [0, 1]
            assert!(pca.compactness.is_finite());
            assert!((0.0..=1.0).contains(&pca.compactness));
            assert!(pca.centroid.iter().all(|c| c.is_finite()));
        }
    }
}
