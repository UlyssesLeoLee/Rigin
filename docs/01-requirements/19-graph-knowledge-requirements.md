# §19. Graph Knowledge Requirements

> 📄 **来源**: `UAI-REQ-001 §19` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [18-dsl-requirements](18-dsl-requirements.md) | ➡️ 下一节: [20-vector-retrieval-requirements](20-vector-retrieval-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-GRAPH-001 | Instance Graph | 系统须为每个资产维护 Instance Graph，记录 CONNECTS / PART_OF / SYMMETRIC_WITH / MOVES_RELATIVE_TO / ATTACHED_VIA 等关系 | MUST |
| UAI-FR-GRAPH-002 | Experience Graph | 系统须记录 AI 判断、Physics Validation 结果、人工修正、成功/失败标记，形成可查询历史 | MUST |
| UAI-FR-GRAPH-003 | Pattern/Rule Graph | 系统须能从大量实例抽象出结构规律，并保存 Confidence、Support、Evidence、Counterexample、Version | SHOULD（MVP 可用最小子集验证，见 §39） |
| UAI-FR-GRAPH-004 | 图数据库职责边界 | 图数据库不得用于存储原始 Mesh 顶点数据；仅存储结构关系、特征摘要引用与经验/规律数据 | MUST |
| UAI-FR-GRAPH-005 | 失败案例保留 | 失败的 Articulation Hypothesis 及其验证结果不得被丢弃，须写入 Experience Graph | MUST |
