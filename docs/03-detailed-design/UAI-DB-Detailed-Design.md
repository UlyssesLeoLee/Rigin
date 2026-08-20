# Universal Articulation Intelligence — DB 详细设计 (DB Detailed Design)

> **文档 ID**: `UAI-DB-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

**适用 IPA 过程**: ソフトウェア詳細設計 (Phase 47 DB 詳細設計)
**IPA 章节范围**: 4.5 ソフトウェア詳細設計 §5 DB 詳細設計

**本文档目的**: 定义 UAI 系统的**数据结构详细设计**, 包括内存表示、序列化格式、索引策略、生命周期管理。作为 PoC 实施时的数据层蓝图。

**适用读者**: Rust Core 工程师、PoC 实施方

---

## 0. 文档管理信息

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：核心数据结构 + 内存表示 + 序列化 | Mavis |

## 1. 目的

为 UAI 数据层提供:

1. **内存表示**: 核心类型的内存布局
2. **序列化格式**: JSON / 二进制 / 自定义
3. **索引策略**: O(1) / O(log n) 查找
4. **生命周期**: 创建 / 共享 / 释放时机
5. **一致性约束**: 跨字段不变量

## 2. 范围

**包含**: Mesh / Topology / Joint / Skeleton 的内存表示 + 序列化
**不包含**: 第三方库内部 (nalgebra / petgraph); SQL 部分 (无 SQL, 见 Phase 48 跳过)

## 3. 数据存储总览

| 数据类型 | 存储位置 | 容量 (PoC) | 容量 (V1+) |
|---|---|---|---|
| `Mesh` | 内存 | 5K 顶点 / 10K 三角面 | 同 PoC |
| `TopologyGraph` | 内存 + petgraph | 5K 节点 / 15K 边 | 同 PoC |
| `Region[]` | 内存 | 10-100 | 同 PoC |
| `StructuralEvidence[]` | 内存 (PoC) / LanceDB (V1+) | 10-1000 | 1M+ |
| `VectorIndex` | 内存 (PoC) / LanceDB (V1+) | 1K-10K 向量 | 1M+ |
| `GraphStore` | 内存 + petgraph (PoC) / Neo4j (V1+) | 1K-10K 节点 | 1M+ |
| `Joint[]` | 内存 | 10-50 | 100-500 |
| `Skeleton` | 内存 | 1 个 (每个输入 1 个) | 同 |
| `RigOutput` | 内存 + JSON 导出 | ~250KB | ~500KB |

**PoC 阶段**: 全部 in-memory, 无持久化
**V1+ 阶段**: Vector / Graph 用 LanceDB / Neo4j 持久化

## 4. 核心数据结构的内存表示

### 4.1 Mesh

```rust
pub struct Mesh {
    pub vertices: Vec<Vec3>,           // 5K × 12 字节 = 60KB
    pub triangles: Vec<Triangle>,     // 10K × 36 字节 = 360KB
    pub name: Option<String>,         // ~50 字节
    pub aabb: Aabb,                   // 24 字节
}
// 估算总大小: ~420KB (5K-triangle)
```

**内存布局**:
```
Mesh (Rust struct, on heap)
├── vertices: Vec<Vec3>
│   ├── ptr (8 bytes)
│   ├── len (8 bytes)
│   ├── cap (8 bytes)
│   └── data: [Vec3; N] where Vec3 = [f32; 3] = 12 bytes
│       → 连续内存 (Cache-friendly)
├── triangles: Vec<Triangle>
│   └── data: [Triangle; M] where Triangle = 3 × Vec3 = 36 bytes
│       → 连续内存
├── name: Option<String>
│   └── Option<Box<str>>
└── aabb: Aabb (24 bytes, stack-allocated)
```

**优化**:
- 顶点用 `Vec<Vec3>` 而非 `Vec<[f32; 3]>` (类型别名, 性能等价)
- 三角面直接存顶点而非索引 (PoC 简化, V1+ 可改为索引)

### 4.2 TopologyGraph

```rust
pub struct TopologyGraph {
    pub nodes: BTreeMap<NodeId, GraphNode>,   // 5K 节点
    pub edges: BTreeMap<EdgeId, GraphEdge>,   // 15K 边
}
```

**为什么 BTreeMap 而非 HashMap** (D-43):
- **有序**: 迭代顺序确定 (Idempotency 必需)
- **可重现**: 相同输入 → 相同输出顺序
- **序列化稳定**: JSON 输出可对比

**内存开销**:
- BTreeMap 节点 ~ 2x HashMap (红黑树指针)
- 5K 节点 + 15K 边 ≈ 1.5MB (BTreeMap)

**替代方案 (V1+ 评估)**:
- `petgraph::Graph` (用邻接表, 更快)
- 但 petgraph 内部用 HashMap 索引, 不满足 Idempotency
- **决策**: PoC 用 BTreeMap 包装 petgraph

```rust
// 内部实现: 用 petgraph + BTreeMap 包装
pub struct TopologyGraph {
    pub nodes: BTreeMap<NodeId, GraphNode>,
    pub edges: BTreeMap<EdgeId, GraphEdge>,
}

// 查询时: BTreeMap 提供有序迭代
// 修改时: 重新构建 petgraph 视图
```

### 4.3 Joint + Skeleton

```rust
pub struct Joint {
    pub id: JointId,                  // 4 字节
    pub name: String,                 // 24 字节 (String 头) + 实际字符
    pub position: Vec3,               // 12 字节
    pub parent_joint: Option<JointId>,// 8 字节
    pub child_joints: Vec<JointId>,   // 24 字节 (Vec 头) + N × 4 字节
    pub axis: JointAxis,              // 24 字节
    pub rest_transform: Mat4,         // 64 字节
    pub confidence: Confidence,       // 8 字节
}
// 估算: ~200 字节 (不含 name 实际字符)

pub struct Skeleton {
    pub id: SkeletonId,
    pub name: String,
    pub root_joint: JointId,
    pub joints: BTreeMap<JointId, Joint>,  // 50 关节 × ~200 字节 = 10KB
    pub bones: Vec<Bone>,                   // 49 骨骼 × ~80 字节 = 4KB
    pub rest_pose: BTreeMap<JointId, Mat4>,// 50 × 64 字节 = 3.2KB
    pub current_pose: BTreeMap<JointId, Mat4>,
    pub confidence: Confidence,
}
// 估算总大小: ~20KB (50 关节)
```

**关键设计**:
- `joints` 用 `BTreeMap` (有序, Idempotency)
- `rest_pose` 和 `current_pose` 都存 (D-20, ~6.4KB 总开销)
- 父子关系: `Option<JointId>` (单父) + `Vec<JointId>` (子列表)

### 4.4 StructuralEvidence + Vector

```rust
pub struct StructuralEvidence {
    pub id: EvidenceId,
    pub region_id: Option<RegionId>,
    pub vector: Vector,                  // 128 × 4 = 512 字节
    pub graph: TopologyGraph,            // 子图 ~100KB
    pub features: BTreeMap<String, f32>,// 50 项 × 30 字节 = 1.5KB
    pub source_mesh: MeshId,
    pub timestamp: i64,
}
// 估算: ~115KB (含子图)
```

**Vector 内存**:
```rust
pub struct Vector {
    pub data: Vec<f32>,    // 128 × 4 = 512 字节
    pub source_id: EvidenceId,
}
// 固定大小 (编译期常量 D_VEC_DIM = 128)
```

**优化**: V1+ 可用 `Vec<f32>` 替换为 `Box<[f32; 128]>` 节省 16 字节/向量

## 5. 序列化设计

### 5.1 序列化策略

| 类型 | 格式 | 原因 |
|---|---|---|
| `Mesh` | 自定义二进制 (PoC) | 大小, 不导出 |
| `TopologyGraph` | JSON (D-43 可读性) | 调试, 跨语言 |
| `Region[]` | JSON (内嵌在 Graph) | 一致性 |
| `StructuralEvidence` | JSON | 调试, 持久化 (V1+) |
| `Joint` | JSON | 调试, DCC 集成 |
| `Skeleton` | JSON (主) + FBX (导出, V1+) | DCC 工具输入 |
| `RigOutput` | JSON (主) | 单一格式 |
| `ValidationReport` | JSON | 调试 |

### 5.2 JSON 序列化约定

```rust
// 字段命名: snake_case (Rust 默认)
#[derive(Serialize, Deserialize)]
pub struct Joint {
    pub id: JointId,                  // → "id": 0
    pub name: String,                 // → "name": "shoulder"
    pub position: Vec3,               // → "position": [1.0, 0.0, 0.0]
    pub parent_joint: Option<JointId>,// → "parent_joint": null 或 0
    pub child_joints: Vec<JointId>,   // → "child_joints": [1, 2]
    pub axis: JointAxis,              // → "axis": { "axis": [...], "angle_min": ..., "angle_max": ... }
    pub rest_transform: Mat4,         // → "rest_transform": [[...], [...], ...]
    pub confidence: Confidence,       // → "confidence": { "value": 0.95, "source_breakdown": {...} }
}

// 可选字段: 跳过 None
#[derive(Serialize, Deserialize)]
pub struct StructuralEvidence {
    // ...
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region_id: Option<RegionId>,
    // ...
}

// 浮点: NaN/Inf 报错 (serde 默认)
```

### 5.3 版本字段

```rust
pub struct RigOutput {
    // ...
    pub format_version: String,   // "uai-rig-0.1"
    // 未来: "uai-rig-0.2", "uai-rig-1.0"
}
```

**版本兼容**:
- 0.0.x: 内部 draft
- 0.x: 公开 API 实验
- 1.x: 稳定 API
- 解析时: 拒绝 major version 不匹配的输入

### 5.4 Idempotency 保证 (D-43 + QA-20)

```rust
// 序列化时: BTreeMap 自动排序
let json = serde_json::to_string(&skeleton)?;
// 相同输入 → 字节级相同输出

// 哈希: 相同输入 → 相同哈希
let hash = blake3::hash(json.as_bytes());
// 用作缓存键 / 内容寻址
```

## 6. 索引策略

### 6.1 PoC 阶段 (朴素)

| 索引 | 实现 | 复杂度 |
|---|---|---|
| `JointId` → `Joint` | `BTreeMap<JointId, Joint>` | O(log n) |
| `EvidenceId` → `Evidence` | `Vec<StructuralEvidence>` + 线性扫描 | O(n) |
| `NodeId` → `GraphNode` | `BTreeMap<NodeId, GraphNode>` | O(log n) |
| `Mesh.position` → `NodeId` | `BTreeMap<Vec3, NodeId>` (合并用) | O(log n) |
| `Vector` → `EvidenceId` | `HashMap<Vector, Vec<EvidenceId>>` (PoC) | O(1) |
| 文本搜索 | (无, V1+ 引 tantivy) | — |

### 6.2 V1+ 阶段 (真实 DB)

| 索引 | 实现 | 复杂度 |
|---|---|---|
| `Vector` 相似度搜索 | LanceDB (HNSW) | O(log n) |
| `Graph` 关系查询 | Neo4j (Cypher) | O(degrees) |
| 全文搜索 | Tantivy (本地) / Meilisearch | O(log n) |
| 时序数据 | InfluxDB (可选) | O(log n) |

## 7. 共享与所有权

### 7.1 PoC 阶段 (单线程)

```rust
let mesh = mesh::parse(&input)?;             // 独占所有权
let graph = topology::build_graph(&mesh)?;   // 独占所有权, 移动 mesh 数据

// 需要保留 mesh 用于后续
// 方案 A: clone (PoC 可接受)
let graph = topology::build_graph(&mesh)?;
let mesh2 = mesh.clone();  // 显式 clone, 性能 O(V)

// 方案 B: 内部用 Arc (V1+ 评估)
let mesh = Arc::new(mesh::parse(&input)?);
let graph = topology::build_graph(mesh.clone())?;
```

### 7.2 V1+ 阶段 (多线程)

```rust
use std::sync::Arc;

let mesh = Arc::new(mesh::parse(&input)?);
let graph = Arc::new(topology::build_graph((*mesh).clone())?);

// 多个 region 并行处理
let regions: Vec<Region> = regions
    .par_iter()
    .map(|r| process_region(r, mesh.clone(), graph.clone()))
    .collect();
```

## 8. 内存管理策略

### 8.1 分配原则 (D-42)

- **栈优先**: 小对象 (Aabb, JointId) 在栈上
- **堆按需**: 大对象 (Mesh, Skeleton) 在堆上
- **零拷贝**: 借用优于克隆 (`&[T]` 而非 `Vec<T>`)
- **容量预分配**: 已知大小时 `Vec::with_capacity(N)`

### 8.2 内存限制 (PoC)

| 对象 | 上限 | 触发 OOM 错误 |
|---|---|---|
| Mesh 顶点数 | 1M | 内存不足 |
| 三角面数 | 5M | 内存不足 |
| 拓扑图节点 | 1M | 内存不足 |
| 证据数 | 100K | 索引超限 |
| 关节数 | 1K | (无上限) |
| 递归深度 | 32 | 栈溢出 (应避免) |

### 8.3 内存监控 (Observability)

```rust
pub struct MemoryStats {
    pub mesh_bytes: usize,
    pub graph_bytes: usize,
    pub evidence_bytes: usize,
    pub total_bytes: usize,
}

impl Pipeline {
    pub fn memory_stats(&self) -> MemoryStats { ... }
}
```

## 9. 一致性约束 (Consistency Constraints)

### 9.1 跨字段不变量

| 约束 | 强制机制 |
|---|---|
| `Skeleton.joints` 中所有 parent 引用有效 | `validate_joint_hierarchy()` |
| `Skeleton.bones` 中所有 head/tail 在 joints 中 | `validate_skeleton_consistency()` |
| `Region.node_ids` 在 graph 中 | `validate_region_membership()` |
| `StructuralEvidence.region_id` 在 regions 中 | `validate_evidence_consistency()` |
| `Vector.data.len() == D_VEC_DIM` | `Vector::new()` 返回 Result |
| `JointAxis.axis` 是单位向量 | `JointAxis::new()` 归一化 |
| `Confidence.value ∈ [0, 1]` | `Confidence::new()` clamp |

### 9.2 验证函数

```rust
pub fn validate_skeleton(skel: &Skeleton) -> Result<(), UaiError> {
    // 1. 层级验证
    validate_joint_hierarchy(&skel.joints)?;
    
    // 2. 骨骼验证
    for bone in &skel.bones {
        if !skel.joints.contains_key(&bone.head_joint) {
            return Err(UaiError::InvariantViolation {
                msg: format!("bone {} head_joint not in joints", bone.id.0),
            });
        }
        if !skel.joints.contains_key(&bone.tail_joint) {
            return Err(UaiError::InvariantViolation {
                msg: format!("bone {} tail_joint not in joints", bone.id.0),
            });
        }
    }
    
    // 3. Pose 验证
    for joint_id in skel.rest_pose.keys() {
        if !skel.joints.contains_key(joint_id) {
            return Err(UaiError::InvariantViolation {
                msg: format!("rest_pose has unknown joint {}", joint_id.0),
            });
        }
    }
    
    Ok(())
}
```

## 10. 持久化策略 (V1+)

### 10.1 PoC 阶段: 无持久化

- 所有数据 in-memory
- 程序退出后全部丢失
- 测试 fixture 每次重新加载

### 10.2 V1+ 阶段: 多层持久化

| 数据 | 存储 | 备份 | TTL |
|---|---|---|---|
| `Mesh` (输入) | 客户方文件库 | rsync | 永久 |
| `Vector` 索引 | LanceDB (本地 + S3) | 每日 snapshot | 30 天 |
| `Graph` 存储 | Neo4j | 每日 backup | 30 天 |
| `Skeleton` 输出 | 对象存储 (S3) | 永久 | 永久 |
| 配置 / 日志 | Git / S3 | 永久 | 永久 |
| 监控指标 | Prometheus | 30 天 | 30 天 |

## 11. 总结

| 维度 | PoC | V1+ |
|---|---|---|
| 存储 | 全部 in-memory | Vector/Graph 用真实 DB |
| 索引 | BTreeMap + 朴素 HashMap | LanceDB (HNSW) + Neo4j |
| 序列化 | JSON (主) | JSON + 二进制 |
| 并发 | 单线程 | 多线程 + Arc |
| 持久化 | 无 | 多层备份 |
| 容量 | 5K-triangle | 1M-triangle |

## 12. 自评

**完整性**: ✓ 内存表示 + 序列化 + 索引 + 生命周期 + 一致性约束
**可执行性**: ✓ Rust 实施时按此实现数据结构
**可追溯性**: ✓ 关联 UAI-DICT-001 (类型), UAI-ERR-001 (验证错误), UAI-API-Reference
**下一步**: PoC 实施时按此设计 struct / 序列化

## 13. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：内存表示 + 序列化 + 索引 | Mavis |
