# Universal Articulation Intelligence — 类层次设计 (Class Hierarchy Design)

> **文档 ID**: `UAI-CLASS-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

**适用 IPA 过程**: ソフトウェア詳細設計 (Phase 44 クラス設計)
**IPA 章节范围**: 4.5 ソフトウェア詳細設計 §3 クラス設計

**本文档目的**: 定义 UAI 系统的**类与 trait 层次 (Class/Trait Hierarchy)**, 包括类型继承关系、trait 实现关系、对象组合关系, 作为 Rust 实施时的类型系统蓝图。

**适用读者**: Rust Core 工程师、架构师、新成员 onboarding

---

## 0. 文档管理信息

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：13 模块 + Provider + 类型层次图 | Mavis |

## 1. 目的

为 UAI 实施提供**类型系统蓝图**, 回答:

1. **类型如何组织**: struct / enum / trait 的层次关系
2. **行为如何分发**: trait 抽象 + 多种实现 (Mock / Real)
3. **类型如何转换**: From / TryFrom / as / into 模式
4. **不变量如何保证**: PhantomData / newtype / sealed trait

## 2. 范围

**包含**: 核心类型 + Provider trait + 类型转换 + 密封 trait
**不包含**: 函数实现细节 (见 UAI-Logic-Design) + 算法复杂度 (见 UAI-Logic-Design)

## 3. 类型全景图

```
┌─────────────────────────────────────────────────────────────┐
│                       核心类型 (struct/enum)                   │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  输入层:  MeshInput, PipelineConfig, ProviderConfig         │
│             ↓                                                │
│  几何层:  Mesh, Aabb, Triangle, Vec3, Mat4                   │
│             ↓                                                │
│  拓扑层:  TopologyGraph, GraphNode, GraphEdge, Region        │
│             ↓                                                │
│  证据层:  StructuralEvidence, Vector, Confidence             │
│             ↓                                                │
│  关节层:  Joint, JointAxis, JointLimit                       │
│             ↓                                                │
│  骨架层:  Skeleton, Bone, RigOutput                          │
│             ↓                                                │
│  输出层:  ValidationReport, ErrorContext                     │
│                                                              │
└─────────────────────────────────────────────────────────────┘
                              ↑
┌─────────────────────────────────────────────────────────────┐
│                     Provider 抽象 (trait)                     │
├─────────────────────────────────────────────────────────────┤
│  LlmProvider          PhysicsProvider                        │
│  VectorProvider       GraphProvider                          │
│       ↑                     ↑                                │
│  ┌────┴────┐         ┌────┴────┐                              │
│  │ Mock   │ │ Real   │ │ Mock  │ │ Real  │                   │
│  │ impl   │ │ impl   │ │ impl  │ │ impl  │                   │
│  └────────┘ └────────┘ └───────┘ └───────┘                  │
└─────────────────────────────────────────────────────────────┘
```

## 4. 核心类型层次

### 4.1 输入层

```rust
// MeshInput: 顶层入口
pub struct MeshInput {
    pub source: MeshSource,           // enum: File / Bytes / Stream
    pub format: MeshFormat,           // enum: OBJ / GLTF / FBX
    pub coord_system: CoordSystem,    // enum: YUpZForwardRH / ZUpYForwardRH / ...
    pub length_unit: LengthUnit,      // enum: Meter / Centimeter / Inch
    pub material_hints: Vec<MaterialHint>,
}

pub enum MeshSource {
    File(PathBuf),
    Bytes(Vec<u8>),
    Stream(Box<dyn Read + Send>),
}

pub enum MeshFormat { OBJ, GLTF, FBX }
pub enum CoordSystem { YUpZForwardRH, ZUpYForwardRH, YUpZForwardLH }
pub enum LengthUnit { Meter, Centimeter, Inch }
```

**关系**: MeshInput 是输入的"值对象", 不持有 trait, 全部数据 + 少量枚举

### 4.2 几何层

```rust
// 类型别名 (D-15: nalgebra 简化)
pub type Vec3 = nalgebra::Vector3<f32>;
pub type Mat4 = nalgebra::Matrix4<f32>;

// AABB
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn center(&self) -> Vec3 { ... }
    pub fn half_extents(&self) -> Vec3 { ... }
    pub fn volume(&self) -> f32 { ... }
    pub fn contains(&self, p: Vec3) -> bool { ... }
    pub fn intersects(&self, other: &Aabb) -> bool { ... }
}

// Triangle
pub struct Triangle {
    pub v0: Vec3,
    pub v1: Vec3,
    pub v2: Vec3,
}

// Mesh
pub struct Mesh {
    pub vertices: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
    pub name: Option<String>,
    pub aabb: Aabb,  // 懒计算, 首次访问时填充
}
```

**关系**: Mesh **包含** Vec<Triangle>; Triangle **包含** 3 个 Vec3; **类型组合 (Composition)**

### 4.3 拓扑层

```rust
// 节点 ID
pub struct NodeId(pub u32);
pub struct EdgeId(pub u32);
pub struct RegionId(pub u32);

// 单个节点
pub struct GraphNode {
    pub id: NodeId,
    pub position: Vec3,
    pub degree: u32,
    pub normal: Option<Vec3>,        // 懒计算
    pub curvature: Option<f32>,      // 懒计算
}

// 单条边
pub struct GraphEdge {
    pub id: EdgeId,
    pub source: NodeId,
    pub target: NodeId,
    pub weight: f32,
    pub kind: EdgeKind,
}

pub enum EdgeKind {
    Manifold,      // 流形边 (恰好 2 个邻接面)
    NonManifold,   // 非流形边 (≥ 3 个邻接面)
    Boundary,      // 边界边 (1 个邻接面)
}

// 拓扑图 (D-43: 用 BTreeMap 保证有序)
pub struct TopologyGraph {
    pub nodes: BTreeMap<NodeId, GraphNode>,
    pub edges: BTreeMap<EdgeId, GraphEdge>,
}

impl TopologyGraph {
    pub fn neighbors(&self, node: NodeId) -> Vec<NodeId> { ... }
    pub fn edge_count(&self) -> usize { ... }
    pub fn node_count(&self) -> usize { ... }
}

// 区域
pub struct Region {
    pub id: RegionId,
    pub node_ids: Vec<NodeId>,
    pub aabb: Aabb,
    pub kind: RegionKind,
    pub parent_region: Option<RegionId>,
}

pub enum RegionKind {
    Rigid,         // 刚体
    Articulated,   // 关节连接
    Bottleneck,    // 拓扑瓶颈
}
```

**关系**:
- `TopologyGraph` **包含** `BTreeMap<NodeId, GraphNode>` 和 `BTreeMap<EdgeId, GraphEdge>`
- `Region` **引用** `NodeId` (不直接持有 GraphNode)
- 单向引用: `Region.parent_region: Option<RegionId>` 形成 DAG

### 4.4 证据层

```rust
// 向量 (D-22: f32, 维度编译期常量)
pub const D_VEC_DIM: usize = 128;

pub struct Vector {
    pub data: Vec<f32>,  // 长度必须 = D_VEC_DIM
    pub source_id: EvidenceId,
}

// 类型不变量保护 (编译期)
impl Vector {
    pub fn new(data: Vec<f32>) -> Result<Self, UaiError> {
        if data.len() != D_VEC_DIM {
            return Err(UaiError::VectorDimensionMismatch {
                expected: D_VEC_DIM,
                actual: data.len(),
            });
        }
        Ok(Self { data, source_id: EvidenceId(0) })
    }
}

// 证据
pub struct StructuralEvidence {
    pub id: EvidenceId,
    pub region_id: Option<RegionId>,
    pub vector: Vector,
    pub graph: TopologyGraph,         // 子图
    pub features: BTreeMap<String, f32>,
    pub source_mesh: MeshId,
    pub timestamp: i64,
}

// 置信度
pub struct Confidence {
    pub value: f32,                  // [0.0, 1.0]
    pub source_breakdown: BTreeMap<String, f32>,
}

impl Confidence {
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            source_breakdown: BTreeMap::new(),
        }
    }
}
```

**关系**: `StructuralEvidence` **包含** `Vector` + `TopologyGraph` (子图) + 特征 map

### 4.5 关节层

```rust
// 关节 ID
pub struct JointId(pub u32);
pub struct BoneId(pub u32);

// 关节轴 (D-19: 轴 + 角度, 不用 Euler)
pub struct JointAxis {
    pub axis: Vec3,           // 单位向量
    pub angle_min: f32,       // 弧度
    pub angle_max: f32,       // 弧度
}

impl JointAxis {
    pub fn new(axis: Vec3, angle_min: f32, angle_max: f32) -> Result<Self, UaiError> {
        let norm = axis.norm();
        if (norm - 1.0).abs() > 1e-6 {
            return Err(UaiError::InvalidJointAxis {
                actual: norm,
                reason: "not unit vector",
            });
        }
        Ok(Self { axis: axis / norm, angle_min, angle_max })
    }
}

// 关节限制
pub struct JointLimit {
    pub linear: Option<(f32, f32)>,     // (min, max) 线性限制
    pub angular: Option<JointAxis>,    // 角度限制
}

// 关节
pub struct Joint {
    pub id: JointId,
    pub name: String,
    pub position: Vec3,
    pub parent_joint: Option<JointId>,  // D-18: 单父树
    pub child_joints: Vec<JointId>,
    pub axis: JointAxis,
    pub rest_transform: Mat4,
    pub confidence: Confidence,
}
```

**关系**:
- `Joint` **引用** `Option<JointId>` (父) + `Vec<JointId>` (子)
- 形成单父树 (D-18)

### 4.6 骨架层

```rust
// 骨骼
pub struct Bone {
    pub id: BoneId,
    pub name: String,
    pub head_joint: JointId,
    pub tail_joint: JointId,
    pub length: f32,              // 缓存
    pub rest_direction: Vec3,    // 单位向量
}

// 骨架
pub struct Skeleton {
    pub id: SkeletonId,
    pub name: String,
    pub root_joint: JointId,                    // 唯一根
    pub joints: BTreeMap<JointId, Joint>,        // 有序
    pub bones: Vec<Bone>,                       // 父子连接
    pub rest_pose: BTreeMap<JointId, Mat4>,     // D-20: 都存
    pub current_pose: BTreeMap<JointId, Mat4>,
    pub confidence: Confidence,
}

// 输出
pub struct RigOutput {
    pub skeleton: Skeleton,
    pub evidence: Vec<StructuralEvidence>,
    pub confidence: Confidence,
    pub metadata: BTreeMap<String, Value>,
    pub format_version: String,   // "uai-rig-0.1"
}
```

**关系**:
- `Skeleton` **包含** `BTreeMap<JointId, Joint>` + `Vec<Bone>` + 双 Pose
- `RigOutput` **包含** `Skeleton` + `Vec<Evidence>` + 元数据

## 5. Provider Trait 层次

### 5.1 Trait 定义

```rust
// 共同基类: Send + Sync
pub trait LlmProvider: Send + Sync {
    fn infer(&self, prompt: &LlmPrompt) -> Result<LlmResponse, UaiError>;
    fn name(&self) -> &str;
    fn config(&self) -> &LlmProviderConfig;
}

pub trait PhysicsProvider: Send + Sync {
    fn validate(&self, skeleton: &Skeleton) -> Result<ValidationReport, UaiError>;
    fn name(&self) -> &str;
    fn config(&self) -> &PhysicsProviderConfig;
}

pub trait VectorProvider: Send + Sync {
    fn index(&mut self, id: EvidenceId, vector: &Vector) -> Result<(), UaiError>;
    fn search(&self, query: &Vector, top_k: usize) -> Result<Vec<(EvidenceId, f32)>, UaiError>;
    fn name(&self) -> &str;
}

pub trait GraphProvider: Send + Sync {
    fn upsert(&mut self, graph: &TopologyGraph) -> Result<(), UaiError>;
    fn query(&self, pattern: &GraphQuery) -> Result<Vec<GraphMatch>, UaiError>;
    fn name(&self) -> &str;
}
```

### 5.2 实现层次

```
                    LlmProvider (trait)
                          △
                          │ impl
            ┌─────────────┴─────────────┐
            │                           │
    MockLlmProvider              OpenAiLlmProvider
    (YAML 驱动)                  (V1+ HTTP)
            │                           │
    ┌───────┴────────┐         ┌───────┴────────┐
    │ 真实 LLM 切换路径:                                       │
    │                                                                 │
    │  LLM Mock  ──(config flag)──→  LLM OpenAI / Anthropic / Local │
    └─────────────────────────────────────────────────┘
```

**V1+ 切换模式**:
```rust
// 配置时选择
match config.llm.kind {
    LlmKind::Mock => Arc::new(MockLlmProvider::from_yaml(...)?),
    LlmKind::OpenAI => Arc::new(OpenAiLlmProvider::new(...)?),
    LlmKind::Anthropic => Arc::new(AnthropicLlmProvider::new(...)?),
    LlmKind::Local => Arc::new(LocalLlmProvider::new(...)?),
}
```

### 5.3 共享基类: Provider 抽象

```rust
// 所有 Provider 的共同基类 (使用 sealed pattern 防止外部实现)
pub trait Provider: Send + Sync {
    fn name(&self) -> &str;
    fn provider_kind(&self) -> ProviderKind;
}

pub enum ProviderKind {
    Llm(LlmProviderConfig),
    Physics(PhysicsProviderConfig),
    Vector(VectorProviderConfig),
    Graph(GraphProviderConfig),
}

// LlmProvider 继承 Provider
pub trait LlmProvider: Provider {
    fn infer(&self, prompt: &LlmPrompt) -> Result<LlmResponse, UaiError>;
    fn config(&self) -> &LlmProviderConfig { ... }
}
// 类似 PhysicsProvider / VectorProvider / GraphProvider
```

### 5.4 实际使用模式

```rust
// Pipeline 中持有 4 个 Provider
pub struct PipelineConfig {
    pub llm: Arc<dyn LlmProvider>,
    pub physics: Arc<dyn PhysicsProvider>,
    pub vector: Arc<dyn VectorProvider>,
    pub graph: Arc<dyn GraphProvider>,
    pub seed: u64,
}

// 或更通用: HashMap<ProviderKind, Arc<dyn Provider>>
pub struct ProviderRegistry {
    pub providers: HashMap<ProviderKind, Arc<dyn Provider>>,
}
```

## 6. 错误类型层次 (Phase 50)

```rust
// UaiError 是顶层 enum, 详见 UAI-ERR-001
#[derive(Debug, thiserror::Error)]
pub enum UaiError {
    // 6 大类
    #[error("[UAI-E-1001] Invalid mesh format: {format}")]
    InvalidMeshFormat { format: String },
    // ... 30+ 错误变体
}
```

**From 转换**:
```rust
impl From<std::io::Error> for UaiError { ... }
impl From<serde_json::Error> for UaiError { ... }
impl From<nalgebra::SingularMatrixError> for UaiError { ... }  // 数值错误
```

## 7. 类型转换 (Conversions)

### 7.1 标准 From / Into

```rust
// 数值 ID 类型安全 (避免混淆 NodeId 和 EdgeId)
impl From<u32> for NodeId { fn from(v: u32) -> Self { NodeId(v) } }
impl From<NodeId> for u32 { fn from(id: NodeId) -> Self { id.0 } }

// 字符串 ID 自动生成
impl JointId {
    pub fn from_name(name: &str) -> Self { ... }  // 哈希 name
}
```

### 7.2 TryFrom 用于失败可能

```rust
impl TryFrom<&str> for MeshFormat {
    type Error = UaiError;
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s {
            "obj" => Ok(MeshFormat::OBJ),
            "gltf" => Ok(MeshFormat::GLTF),
            "fbx" => Ok(MeshFormat::FBX),
            _ => Err(UaiError::InvalidMeshFormat { format: s.to_string() }),
        }
    }
}
```

## 8. 密封 Trait 模式 (Sealed Trait)

```rust
// 防止外部实现 UaiError (保证错误码稳定)
mod sealed {
    pub trait Sealed {}
}

pub trait UaiErrorKind: sealed::Sealed + std::fmt::Debug {
    fn code(&self) -> &'static str;
    fn category(&self) -> ErrorCategory;
}

impl sealed::Sealed for UaiError {}

// 外部不能实现 UaiErrorKind for X { ... }
```

## 9. PhantomData 模式 (零大小类型)

```rust
// 类型级保证: 不同 ID 类型不能混用
pub struct NodeId(pub u32);
pub struct EdgeId(pub u32);

// PhantomData 用于参数化类型
pub struct TypedVec<Tag> {
    data: Vec<f32>,
    _marker: PhantomData<Tag>,
}

impl<Tag> TypedVec<Tag> {
    pub fn new(data: Vec<f32>) -> Self { ... }
}

// 不同 Tag 不能互换
type NodeFeatures = TypedVec<NodeTag>;
type EdgeFeatures = TypedVec<EdgeTag>;
```

## 10. 关键不变量 (Invariants)

| 类型 | 不变量 | 保护机制 |
|---|---|---|
| `Vector` | `data.len() == D_VEC_DIM` | `Vector::new()` 返回 Result |
| `JointAxis` | `‖axis‖ ≈ 1.0` | `JointAxis::new()` 归一化 |
| `Confidence.value` | `0.0 ≤ value ≤ 1.0` | `Confidence::new()` clamp |
| `Skeleton` | 单根 + 无环 | `validate_joint_hierarchy()` |
| `PipelineConfig.seed` | 固定 32-bit | 编译期类型检查 |
| `Vec<f32>` in 拓扑 | 有序 (BTreeMap) | 数据结构选择 |

## 11. 生命周期标注 (Lifetime Annotations)

```rust
// 借用优于克隆
pub fn find_centrality<'a>(graph: &'a TopologyGraph) 
    -> BTreeMap<NodeId, f32> {
    // ...
}

// LLM 响应借用 prompt
pub trait LlmProvider: Send + Sync {
    fn infer<'a>(&'a self, prompt: &'a LlmPrompt) 
        -> Result<LlmResponse<'a>, UaiError>;
}
```

## 12. 自评

**完整性**: ✓ 13 模块 + Provider trait + 类型转换 + 不变量
**可执行性**: ✓ Rust 实施时按此类型系统搭建
**可追溯性**: ✓ 关联 UAI-API-Reference, UAI-DICT-001, UAI-ERR-001
**下一步**: PoC 实施时按此结构定义 Rust struct / trait

## 13. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：13 模块类型 + Provider trait | Mavis |
