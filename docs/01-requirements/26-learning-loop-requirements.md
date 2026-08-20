# §26. Learning Loop Requirements

> 📄 **来源**: `UAI-REQ-001 §26` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [25-human-in-loop-requirements](25-human-in-loop-requirements.md) | ➡️ 下一节: [27-functional-summary](27-functional-summary.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-LEARN-001 | 闭环链路完整性 | 系统须实现 Structural Evidence → Graph/Vector Retrieval → AI Reasoning → Rig Hypothesis → Physics Validation → Success/Failure → Experience Graph → Pattern Mining → Rule Graph → Future Reasoning 完整链路 | MUST（MVP 可用最小闭环验证，见 §24） |
| UAI-FR-LEARN-002 | 失败不丢弃 | 失败案例须保留并参与后续规律挖掘，不得静默丢弃 | MUST |
| UAI-FR-LEARN-003 | 规律版本化 | Pattern/Rule Graph 中的规律须支持版本管理，允许规律随证据积累演化 | SHOULD |

---
