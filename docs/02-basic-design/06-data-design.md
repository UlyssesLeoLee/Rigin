# §6. 数据设计（概念模型，UAI-BD-DATA-*）

> 📄 **来源**: `UAI-BD-001 §6` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [05-function-design](05-function-design.md) | ➡️ 下一节: [07-external-interface](07-external-interface.md)

---


> 本节仅定义概念实体与关系（Conceptual/Logical Data Model），不涉及具体数据库物理表结构、字段类型、索引设计（留待详细设计阶段）。

### 6.1 核心概念实体

| 实体 | 说明 | 所属知识层（对应需求） |
|---|---|---|
| Asset | 一个被处理的三维资产（含类型、来源、处理状态） | Instance Graph |
| Region | 结构拆分产生的一个区域节点（含层级关系） | Instance Graph |
| GeometryEvidence / TopologyEvidence | 与 Region 关联的特征证据记录 | Instance Graph（引用，非存储原始几何） |
| RelationEdge | Region 间关系（CONNECTS/PART_OF/SYMMETRIC_WITH/MOVES_RELATIVE_TO/ATTACHED_VIA） | Instance Graph |
| ArticulationHypothesis | 一个结构假设（含 DSL 引用、Confidence、触发规则引用） | Instance Graph（当前资产内） |
| ValidationReport | 一次物理验证结果 | Experience Graph |
| CorrectionRecord | 一次人工修正记录 | Experience Graph |
| Pattern / Rule | 抽象结构规律（含 Confidence/Support/Evidence/Counterexample/Version） | Pattern / Rule Graph |
| ProcessingRun | 一次完整处理流程的执行记录（用于可追溯性，对应 UAI-NFR-OBS-002） | Experience Graph |

### 6.2 核心关系设计（概念级 ER，非物理表）

```
Asset 1—* Region
Region *—* Region        : RelationEdge（CONNECTS/PART_OF/SYMMETRIC_WITH/MOVES_RELATIVE_TO/ATTACHED_VIA）
Region 1—* ArticulationHypothesis
ArticulationHypothesis 1—* ValidationReport
ArticulationHypothesis 0..1—* CorrectionRecord
ProcessingRun 1—* ArticulationHypothesis   （用于追溯一次运行产出的全部假设）
Pattern *—* ArticulationHypothesis         : 引用关系（该假设由哪些历史 Pattern 支持）
Pattern 1—* Evidence/Counterexample（内嵌属性，非独立强实体，视存储实现而定）
```

### 6.3 数据职责边界设计（落实需求 UAI-FR-GRAPH-004）

- 原始 Mesh 顶点/面数据：存储于文件系统或专用几何存储，图数据库仅保存**引用（Reference/Pointer）**，不存储原始几何。
- 向量数据（GeometryVector/TopologyVector/MotionVector/PhysicsVector/SemanticVector）：存储于 Vector Store，图节点仅保存向量 ID 引用。
- 图数据库承载：Region 层级/关系、Hypothesis、Validation/Correction 记录、Pattern/Rule。

### 6.4 数据版本化设计方针（对应 UAI-DATA-003）

Instance/Experience/Pattern 三层 Schema 均须携带 `schema_version` 字段；Pattern/Rule 实体须携带独立 `pattern_version`，允许同一逻辑规律的多个版本并存并被追溯比较。

---
