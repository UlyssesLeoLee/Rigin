# §25. Human-in-the-loop Requirements

> 📄 **来源**: `UAI-REQ-001 §25` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [24-confidence-requirements](24-confidence-requirements.md) | ➡️ 下一节: [26-learning-loop-requirements](26-learning-loop-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-HIL-001 | 人工修正录入 | 系统须支持记录 AI 原始判断与 Artist 修正结果 | MUST |
| UAI-FR-HIL-002 | 修正原因记录 | 修正记录须包含修改原因（结构化或自由文本） | SHOULD |
| UAI-FR-HIL-003 | 修正与验证分数关联 | 修正记录须关联 Physics Score 与 Final Accepted Result | MUST |
| UAI-FR-HIL-004 | 修正反哺学习闭环 | 人工修正记录须能进入 Experience Graph 供后续 Pattern Mining 使用 | MUST |
| UAI-FR-HIL-005 | 聚焦不确定区域 | 系统须能标出低置信度区域，引导人工优先处理，而非要求逐一全量审查 | SHOULD |
