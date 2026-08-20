# §8. 几何/拓扑/数学库选型

> 📄 **来源**: `UAI-TECH-001 §8` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [07-runtime-libraries](07-runtime-libraries.md) | ➡️ 下一节: [09-physics-providers](09-physics-providers.md)

---


> **本节摘要**: nalgebra 线性代数 + parry3d 几何 (形状/距离) + petgraph 图结构。

### nalgebra

> **选用** ✅

**版本范围**: `0.32.x`

**选型理由**:

1) Rust 线性代数事实标准, 纯 Rust 实现, SIMD 加速; 2) 矩阵/向量/四元数/SVD/Eigen 分解齐全, 满足对称性/中轴/测地距离等几何需求 (UAI-FR-GEO-001~006); 3) 与 glam/parry3d 互操作良好。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| glam | 更轻量但功能不如 nalgebra 完整 (无 SVD/Eigen); 适合游戏但不适合本系统的几何推理; 评估中。 |
| ndarray | 通用 N 维数组, 不针对 3D 几何优化; 几何模块不选。 |

**使用制约**: feature: serde-serialize (Evidence 持久化); matrix 维度固定时优先 Array2 而非 DMatrix (性能)。

---

### parry3d

> **选用** ✅

**版本范围**: `0.13.x (Rapier 生态)`

**选型理由**:

1) 几何查询库 (距离/相交/凸包/AABB), 与 nalgebra 集成; 2) 同生态的 Rapier 物理引擎可作为 V1+ 真实物理 Provider; 3) 为 UAI-DD-MOD-009 (Physics Validation) 与 UAI-FR-PHY-001~009 提供几何基础。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| Parry2D | 2D 不适合 3D 资产; 不选。 |

**使用制约**: feature: serde-serialize; 与 nalgebra DMatrix/Vector3 互操作; 性能敏感路径用 f32 精度。

---

### petgraph

> **选用** ✅

**版本范围**: `0.6.x`

**选型理由**:

1) Rust 图结构事实标准, 提供 Graph/DiGraph/GraphMap 等多种表示; 2) 支持 BFS/DFS/拓扑排序/最短路径/连通分量等算法, 满足 UAI-FR-TOP-005 (Region Adjacency Graph); 3) 可选 serde 序列化 (Knowledge Graph 持久化)。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| graphlib-rs | 功能覆盖不如 petgraph; 不选。 |

**使用制约**: Region Adjacency Graph 用 DiGraph; 节点/边权重自定义; 序列化采用 dot/serde_json (供可视化与 IPC)。

---

### rstar (R*-tree)

> **选用** ✅

**版本范围**: `0.12.x`

**选型理由**:

1) 空间索引库, 用于 3D 邻接查询 / 测地距离近似 (UAI-FR-GEO-005); 2) 与 parry3d 的 AABB 查询互补; 3) 纯 Rust, 无 C 依赖。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| kdtree-rs | KD-tree 适用性弱于 R*-tree (维度可扩展性); 评估。 |

**使用制约**: feature: serde-serialize; 在测地距离/邻接 region 查询处使用, 不作为通用数据结构。

---
