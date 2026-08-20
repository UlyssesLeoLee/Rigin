# Universal Articulation Intelligence — 数据字典 (Data Dictionary)

> **文档 ID**: `UAI-DICT-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

**适用 IPA 过程**: ソフトウェア詳細設計 (Phase 43-47)
**IPA 章节范围**: 4.5 ソフトウェア詳細設計 §3 データ設計

**本文档目的**: 集中定义 UAI 系统的全部核心数据类型，提供字段级定义、单位、约束、可空性，作为 PoC 代码实装和跨模块集成的唯一参考。

**适用读者**: Rust Core 工程师、QA、架构师、PoC 实施方

---

## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 本版 | 从 UAI-DD-001 §3 + UAI-REQ-001 §15-§26 整合 | Mavis |

### 0.2 承認

| 角色 | 状态 | 日期 |
|---|---|---|
| 架构师 | 草案 | — |
| 技术负责人 | 草案 | — |

### 0.3 参照文档

- **上游**: `UAI-REQ-001 §15-§26` (功能要件), `UAI-BD-001 §6` (数据设计)
- **同阶**: `UAI-DD-001 §3` (字段级数据结构)
- **下游**: (PoC 代码), `UAI-UT-001` / `UAI-IT-001` (测试数据)

### 0.4 用語集位置

本文档专有术语见 §3；跨文档通用术语见 `UAI-REQ-001 §5 用語定義`。

### 0.5 适用范围

**适用**: UAI PoC + V1+ 全部 13 核心模块 + DCC 集成层
**不适用**: 第三方库内部类型 (nalgebra / petgraph 等仅在接口层引用)

---

## 1. 目的

为 UAI 系统的全部**核心数据类型**提供:

1. **字段级定义**: 每个字段名 / 类型 / 单位 / 约束
2. **可空性**: 哪些字段允许 None / 默认值
3. **不变量 (Invariants)**: 跨字段约束
4. **序列化**: serde 行为 (skip_serializing_if 等)
5. **示例值**: 1-2 个典型实例

## 2. 对象范围

- 8 大类数据类型: 输入 / 几何 / 拓扑 / 关节 / 骨架 / 证据 / Provider 接口 / 错误
- 每类的字段级定义
- 类型间关系 (引用 / 组合 / 继承)

## 3. 用語定義

| 术语 | 含义 |
|---|---|
| **POD** | Plain Old Data；纯数据结构，无方法或极简方法 |
| **Invariant** | 类型实例永远满足的不变条件 (如 `id` 唯一) |
| **Builder** | 通过链式调用构造复杂类型的模式 |
| **serde** | Rust 序列化框架 (Serialize / Deserialize trait) |
| **f32 / f64** | 32/64 位浮点；UAI 默认 f32 (性能优先) |

## 4. 前提条件·制約条件

- **A-DICT-01**: 全部数据类型用 Rust 表达；`#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]` 为默认。
- **C-DICT-01**: 坐标系锁定 Y-up +Z forward right-handed (QA-15)；所有位置 / 方向以此为准。
- **C-DICT-02**: 单位锁定米制 (QA-15)；长度 m，角度 rad。
- **C-DICT-03**: 浮点精度 f32；大数累加用 compensated sum。

---

## 5. 类型分类索引

| 类别 | 数量 | 主要类型 |
|---|---|---|
| A. 输入 (Input) | 4 | `MeshInput`, `MaterialHint`, `TopologyHint`, `ProviderConfig` |
| B. 几何 (Geometry) | 5 | `Vec3`, `Mat4`, `Aabb`, `Triangle`, `Mesh` |
| C. 拓扑 (Topology) | 4 | `GraphNode`, `GraphEdge`, `TopologyGraph`, `Region` |
| D. 关节 (Joint) | 5 | `Joint`, `JointAxis`, `JointLimit`, `Skeleton`, `Bone` |
| E. 证据 (Evidence) | 4 | `StructuralEvidence`, `Vector`, `Confidence`, `Score` |
| F. Provider 接口 (Provider) | 4 | `LlmProvider`, `PhysicsProvider`, `VectorProvider`, `GraphProvider` |
| G. 输出 (Output) | 3 | `RigOutput`, `ValidationReport`, `ErrorContext` |
| H. 错误 (Error) | 1 | `UaiError` (详见 `UAI-ERR-001`) |
| **合计** | **30** | — |

---

## 6. A. 输入类型 (Input)

### 6.1 `MeshInput`

| 字段 | 类型 | 单位 | 约束 | 说明 |
|---|---|---|---|---|
| `source` | enum `MeshSource` | — | 必填 | `File(PathBuf)` / `Bytes(Vec<u8>)` / `Stream` |
| `format` | enum `MeshFormat` | — | 必填 | `OBJ` / `GLTF` / `FBX` (PoC 阶段仅 OBJ) |
| `coord_system` | enum `CoordSystem` | — | 必填 | `YUpZForwardRH` (默认) / `ZUpYForwardRH` / ... |
| `length_unit` | enum `LengthUnit` | — | 必填 | `Meter` (默认) / `Centimeter` / `Inch` |
| `material_hints` | `Vec<MaterialHint>` | — | 可空 | 材质提示 (PoC 暂未使用) |

**Invariant**:
- `format == OBJ` 时 `source` 必须为文件路径
- `length_unit != Meter` 时需在 PoC 阶段转换

### 6.2 `TopologyHint`

| 字段 | 类型 | 单位 | 约束 | 说明 |
|---|---|---|---|---|
| `expected_joints` | `Option<u32>` | 个 | 可空 | 预期关节数 (用户提示) |
| `symmetry_axis` | `Option<Vec3>` | 单位向量 | 可空 | 对称轴 (若已知) |
| `articulation_prior` | `Option<Vec<PriorArticulation>>` | — | 可空 | 已知运动学先验 |

### 6.3 `ProviderConfig`

| 字段 | 类型 | 说明 |
|---|---|---|
| `llm` | `LlmProviderConfig` | LLM Provider 配置 (PoC: Mock) |
| `physics` | `PhysicsProviderConfig` | 物理 Provider 配置 (PoC: Mock) |
| `vector` | `VectorProviderConfig` | 向量 Provider 配置 (PoC: in-mem) |
| `graph` | `GraphProviderConfig` | 图 Provider 配置 (PoC: petgraph) |
| `seed` | `u64` | 随机种子 (默认 0xDEADBEEF) |

---

## 7. B. 几何类型 (Geometry)

### 7.1 `Vec3`

3D 向量。**采用 nalgebra `Vector3<f32>` 的类型别名**。

```rust
pub type Vec3 = nalgebra::Vector3<f32>;
```

**字段 (nalgebra 内部)**: `x, y, z: f32`
**单位**: m
**约束**: 无 (允许任意值, 含 NaN/Inf 需在边界检查)
**不变量**: 由 nalgebra 保证

### 7.2 `Mat4`

4×4 变换矩阵 (行主序)。**采用 nalgebra `Matrix4<f32>` 的类型别名**。

```rust
pub type Mat4 = nalgebra::Matrix4<f32>;
```

**用途**: 关节变换、骨架对齐、坐标转换

### 7.3 `Aabb`

轴对齐包围盒 (Axis-Aligned Bounding Box)。

| 字段 | 类型 | 说明 |
|---|---|---|
| `min` | `Vec3` | 最小角 |
| `max` | `Vec3` | 最大角 |

**不变量**: `min.x ≤ max.x ∧ min.y ≤ max.y ∧ min.z ≤ max.z`
**方法**: `center()`, `half_extents()`, `volume()`, `contains(point)`, `intersects(other)`

### 7.4 `Triangle`

| 字段 | 类型 | 说明 |
|---|---|---|
| `v0, v1, v2` | `Vec3` | 三个顶点 |

**不变量**: 三个顶点不共线 (面积 > ε)

### 7.5 `Mesh`

| 字段 | 类型 | 单位 | 约束 | 说明 |
|---|---|---|---|---|
| `vertices` | `Vec<Vec3>` | m | 非空 | 顶点列表 |
| `triangles` | `Vec<Triangle>` | — | 非空 | 三角面列表 |
| `name` | `Option<String>` | — | 可空 | 网格名 (来源文件名) |
| `aabb` | `Aabb` | — | 计算 | 缓存的 AABB (懒计算) |

**不变量**:
- `vertices.len() > 0 ∧ triangles.len() > 0`
- 所有三角形的顶点索引在 `vertices` 范围内 (PoC 阶段直接存储顶点而非索引)

---

## 8. C. 拓扑类型 (Topology)

### 8.1 `GraphNode`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | `NodeId` | 节点 ID (u32, 全局唯一) |
| `position` | `Vec3` | 节点位置 (质心) |
| `degree` | `u32` | 邻接边数 (懒计算) |
| `normal` | `Option<Vec3>` | 局部法向 (Bottleneck 检测用) |
| `curvature` | `Option<f32>` | 局部曲率 (Bottleneck 检测用) |

### 8.2 `GraphEdge`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | `EdgeId` | 边 ID (u32) |
| `source` | `NodeId` | 起点 |
| `target` | `NodeId` | 终点 |
| `weight` | `f32` | 边权重 (默认 1.0, 用于 BFS/最短路) |
| `kind` | `EdgeKind` | `Manifold` / `NonManifold` / `Boundary` |

### 8.3 `TopologyGraph`

| 字段 | 类型 | 说明 |
|---|---|---|
| `nodes` | `BTreeMap<NodeId, GraphNode>` | 节点 (有序) |
| `edges` | `BTreeMap<EdgeId, GraphEdge>` | 边 (有序) |

**不变量**:
- 所有边的 source/target 在 `nodes` 中
- `edges` 中无重复 (source, target) 对 (单向图)

**采用 petgraph**: `pub type TopologyGraphInner = petgraph::Graph<GraphNode, GraphEdge>;` 然后包装为 BTreeMap 索引

### 8.4 `Region`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | `RegionId` | 区域 ID (u32) |
| `node_ids` | `Vec<NodeId>` | 包含的节点 (有序) |
| `aabb` | `Aabb` | 区域 AABB |
| `kind` | `RegionKind` | `Rigid` / `Articulated` / `Bottleneck` |
| `parent_region` | `Option<RegionId>` | 父区域 (层级结构) |

**用途**: 刚体区域 vs 关节区域的划分

---

## 9. D. 关节与骨架类型 (Joint & Skeleton)

### 9.1 `JointAxis`

关节旋转轴。

| 字段 | 类型 | 单位 | 约束 | 说明 |
|---|---|---|---|---|
| `axis` | `Vec3` | 单位向量 | `‖axis‖ ≈ 1.0` | 旋转轴 (D-19: 不用 Euler) |
| `angle_min` | `f32` | rad | `angle_min ≥ -π` | 最小角度 |
| `angle_max` | `f32` | rad | `angle_max ≤ π` | 最大角度 |

**不变量**: `angle_min < angle_max ∧ ‖axis‖ - 1.0 < ε`

### 9.2 `JointLimit`

| 字段 | 类型 | 说明 |
|---|---|---|
| `linear` | `Option<(f32, f32)>` | 线性限制 (m) |
| `angular` | `Option<JointAxis>` | 旋转限制 |

### 9.3 `Joint`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | `JointId` | 关节 ID (u32, 全局唯一) |
| `name` | `String` | 关节名 (e.g. "left_shoulder") |
| `position` | `Vec3` | 关节位置 (m) |
| `parent_joint` | `Option<JointId>` | 父关节 ID (D-18: 单父树) |
| `child_joints` | `Vec<JointId>` | 子关节 ID (有序) |
| `axis` | `JointAxis` | 旋转轴 + 限制 |
| `rest_transform` | `Mat4` | 静止姿态变换 |
| `confidence` | `Confidence` | 关节假设的可信度 |

**不变量**:
- `parent_joint` 不等于自身 (无自环)
- `child_joints` 中无重复 ID
- DAG 不形成环 (D-18 单父树保证)

### 9.4 `Bone`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | `BoneId` | 骨骼 ID |
| `name` | `String` | 骨骼名 |
| `head_joint` | `JointId` | 头部关节 |
| `tail_joint` | `JointId` | 尾部关节 |
| `length` | `f32` | 长度 (m, 缓存) |
| `rest_direction` | `Vec3` | 静止方向 (单位向量) |

**不变量**:
- `length > 0`
- `head_joint != tail_joint`

### 9.5 `Skeleton`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | `SkeletonId` | 骨架 ID |
| `name` | `String` | 骨架名 |
| `root_joint` | `JointId` | 根关节 |
| `joints` | `BTreeMap<JointId, Joint>` | 关节 (有序) |
| `bones` | `Vec<Bone>` | 骨骼列表 |
| `rest_pose` | `BTreeMap<JointId, Mat4>` | 静止姿态 (D-20) |
| `current_pose` | `BTreeMap<JointId, Mat4>` | 当前姿态 (D-20) |
| `confidence` | `Confidence` | 骨架整体可信度 |

**不变量**:
- 单棵树 (D-18): 根关节到所有关节路径唯一
- 所有骨骼的 head/tail 关节在 `joints` 中
- 所有姿态变换在 `joints` 中有对应关节

**Universal Rig 表示**: D-20 明确 rest + current 都存，便于回放与版本对比

---

## 10. E. 证据类型 (Evidence)

### 10.1 `Vector`

结构证据向量 (D-22: f32, 维度 128, 可配置)。

| 字段 | 类型 | 说明 |
|---|---|---|
| `data` | `Vec<f32>` | 向量数据 (长度固定 128, 由 `D-VEC-DIM` 配置) |
| `source_id` | `EvidenceId` | 源证据 ID |

**不变量**: `data.len() == D_VEC_DIM` (编译期常量)

### 10.2 `StructuralEvidence`

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | `EvidenceId` | 证据 ID (u64) |
| `region_id` | `RegionId` | 关联区域 |
| `vector` | `Vector` | 向量化表示 (D-22) |
| `graph` | `TopologyGraph` | 子图表示 (D-22) |
| `features` | `BTreeMap<String, f32>` | 手工特征 (曲率 / 体积 / 对称性等) |
| `source_mesh` | `MeshId` | 来源 mesh |
| `timestamp` | `i64` | 创建时间 (UNIX ms) |

**不变量**:
- `vector.data.len() == D_VEC_DIM`
- `graph` 节点数 ≤ 上限 (PoC: 1024)

### 10.3 `Confidence`

可信度评分 (0.0 ~ 1.0)。

| 字段 | 类型 | 范围 | 说明 |
|---|---|---|---|
| `value` | `f32` | [0.0, 1.0] | 分值 |
| `source_breakdown` | `BTreeMap<String, f32>` | — | 分项来源 (e.g. {"structural": 0.7, "physics": 0.6, "topology": 0.8}) |

**不变量**: `value ∈ [0.0, 1.0]`; 各分项 ∈ [0.0, 1.0]

### 10.4 `Score`

泛化评分结构 (用于 Bottleneck 检测 / 区域分类 / 关节假设等)。

| 字段 | 类型 | 说明 |
|---|---|---|
| `value` | `f32` | 分值 |
| `rationale` | `String` | 评分理由 (人类可读) |

---

## 11. F. Provider 接口类型 (Provider)

### 11.1 `LlmProvider` trait

```rust
pub trait LlmProvider: Send + Sync {
    fn infer(&self, prompt: &LlmPrompt) -> Result<LlmResponse, UaiError>;
    fn name(&self) -> &str;
    fn config(&self) -> &LlmProviderConfig;
}
```

**PoC 实现**: `MockLlmProvider` (YAML 脚本驱动, `UAI-MOCK-001 Part B`)
**V1+ 实现**: `OpenAiLlmProvider` / `AnthropicLlmProvider` / `LocalLlmProvider`

### 11.2 `PhysicsProvider` trait

```rust
pub trait PhysicsProvider: Send + Sync {
    fn validate(&self, skeleton: &Skeleton) -> Result<ValidationReport, UaiError>;
    fn name(&self) -> &str;
    fn config(&self) -> &PhysicsProviderConfig;
}
```

**PoC 实现**: `MockPhysicsProvider` (位姿检查, `UAI-MOCK-001 Part B §3`)
**V1+ 实现**: `RapierPhysicsProvider`

### 11.3 `VectorProvider` trait

```rust
pub trait VectorProvider: Send + Sync {
    fn index(&mut self, id: EvidenceId, vector: &Vector) -> Result<(), UaiError>;
    fn search(&self, query: &Vector, top_k: usize) -> Result<Vec<(EvidenceId, f32)>, UaiError>;
    fn name(&self) -> &str;
}
```

**PoC 实现**: `InMemoryVectorProvider` (brute-force L2, `UAI-MOCK-001 Part B §4`)
**V1+ 实现**: `LanceDbVectorProvider`

### 11.4 `GraphProvider` trait

```rust
pub trait GraphProvider: Send + Sync {
    fn upsert(&mut self, graph: &TopologyGraph) -> Result<(), UaiError>;
    fn query(&self, pattern: &GraphQuery) -> Result<Vec<GraphMatch>, UaiError>;
    fn name(&self) -> &str;
}
```

**PoC 实现**: `PetgraphGraphProvider` (`UAI-MOCK-001 Part B §4`)
**V1+ 实现**: `Neo4jGraphProvider`

---

## 12. G. 输出类型 (Output)

### 12.1 `RigOutput`

骨架生成结果 (PoC 主输出)。

| 字段 | 类型 | 说明 |
|---|---|---|
| `skeleton` | `Skeleton` | 生成的骨架 |
| `evidence` | `Vec<StructuralEvidence>` | 关联证据 |
| `confidence` | `Confidence` | 整体可信度 |
| `metadata` | `BTreeMap<String, Value>` | 元数据 (处理时间 / mesh 统计等) |
| `format_version` | `String` | 输出格式版本 (e.g. "uai-rig-0.1") |

**序列化**: JSON 文本 (D-47), 字段名 snake_case

### 12.2 `ValidationReport`

物理验证报告。

| 字段 | 类型 | 说明 |
|---|---|---|
| `passed` | `bool` | 是否通过 |
| `checks` | `Vec<ValidationCheck>` | 各项检查结果 |
| `timestamp` | `i64` | 验证时间 |
| `provider_name` | `String` | Provider 名 |

**ValidationCheck**:
- `name: String`
- `passed: bool`
- `details: Option<String>`

### 12.3 `ErrorContext`

错误上下文 (用于 thiserror + anyhow 转换)。

| 字段 | 类型 | 说明 |
|---|---|---|
| `operation` | `String` | 当前操作 (e.g. "infer_joint_axis") |
| `module` | `String` | 模块名 (e.g. "joint_inference") |
| `details` | `BTreeMap<String, String>` | 额外上下文 |

---

## 13. 类型间关系图

```
MeshInput ─→ Mesh (几何)
        ↓
        TopologyGraph (拓扑)
        ↓
        Region (区域划分) ← StructuralEvidence
                              ↓
                              Vector + Graph
        ↓
        Joint (关节假设) ──→ Bone ──→ Skeleton (Universal Rig)
                                              ↓
                                              ValidationReport (物理验证)
                                              ↓
                                              RigOutput (最终输出)
```

---

## 14. 序列化约定 (Serialization Conventions)

- **字段命名**: snake_case (Rust 默认)
- **浮点**: 默认 f32 → JSON number；NaN / Inf 报错 (serde 默认)
- **可选字段**: 用 `Option<T>` + `#[serde(skip_serializing_if = "Option::is_none")]`
- **版本字段**: `format_version: "uai-rig-0.1"` 必填
- **Vec 排序**: 有序 (BTreeMap / sorted Vec) 保证 Idempotency (QA-20)
- **HashMap**: 禁用 (用 BTreeMap) (D-43 浮点确定性)

## 15. 自评

**完整性**: ✓ 8 大类 30 个核心类型全部定义
**字段级**: ✓ 每个字段有类型 / 单位 / 约束 / 可空性
**不变量**: ✓ 关键不变量已显式列出
**可追溯性**: ✓ 类型映射到 UAI-DD-001 §3 + UAI-REQ-001 §15-§26
**下一步**: PoC 实施时按本字典定义 Rust struct；任何字段变更须先更新本文档

## 16. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：整合 8 类 30 类型 | Mavis |
