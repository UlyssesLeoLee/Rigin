# §20. Vector Retrieval Requirements

> 📄 **来源**: `UAI-REQ-001 §20` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [19-graph-knowledge-requirements](19-graph-knowledge-requirements.md) | ➡️ 下一节: [21-llm-reasoning-requirements](21-llm-reasoning-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-VEC-001 | 多类型向量 | 系统须支持 GeometryVector、TopologyVector、MotionVector、PhysicsVector、SemanticVector 等节点向量 | MUST（MVP 至少 Geometry+Topology） |
| UAI-FR-VEC-002 | 相似结构检索 | 向量检索用于寻找几何/拓扑/运动相似的历史结构，不承担关系模式判断职责 | MUST |
| UAI-FR-VEC-003 | Vector→Graph 联动 | 检索流程须遵循 Unknown Structure → Vector Retrieval → Similar Historical Structures → Graph Matching → Structural Patterns → AI Reasoning | MUST |
| UAI-FR-VEC-004 | 职责边界声明 | 系统文档与实现须明确 Vector DB 不是知识系统本身，仅为相似性索引 | MUST |

---
