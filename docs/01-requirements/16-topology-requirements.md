# §16. Topology Requirements

> 📄 **来源**: `UAI-REQ-001 §16` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [15-geometry-requirements](15-geometry-requirements.md) | ➡️ 下一节: [17-decomposition-requirements](17-decomposition-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-TOP-001 | 连通性与组件分析 | 系统须能计算 Connectivity、Component 划分 | MUST |
| UAI-FR-TOP-002 | 边界与缝合线检测 | 系统须能识别 Boundary、Seam | SHOULD |
| UAI-FR-TOP-003 | 分支与环路检测 | 系统须能识别 Branch、Loop 结构 | MUST |
| UAI-FR-TOP-004 | 瓶颈检测 | 系统须能检测 Topological Bottleneck 作为关节候选证据之一 | MUST |
| UAI-FR-TOP-005 | 区域邻接分析 | 系统须能构建 Region Adjacency / Structural Connectivity 图 | MUST |
| UAI-FR-TOP-006 | 瓶颈非关节等价约束 | 系统禁止将 Bottleneck 直接判定为 Joint；瓶颈须与其他证据（Motion/Physics/Grammar）联合判断 | MUST |

验收标准：任何"仅凭 Topological Bottleneck 直接输出 Joint"的实现路径视为不合规，须在测试用例中构造"存在瓶颈但非关节"的反例验证。

---
