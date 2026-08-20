# §36. Error Handling Requirements

> 📄 **来源**: `UAI-REQ-001 §36` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [35-api-integration-requirements](35-api-integration-requirements.md) | ➡️ 下一节: [37-acceptance-criteria](37-acceptance-criteria.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-ERR-001 | 分级失败处理 | 系统须区分输入错误、内部处理失败、验证未通过三类结果，并分别给出可操作的反馈 | MUST |
| UAI-ERR-002 | 部分失败可恢复 | 单个 Region/Hypothesis 处理失败不得导致整体资产处理流程崩溃 | MUST |
| UAI-ERR-003 | 失败可追溯 | 所有失败须记录足够上下文（输入摘要、失败阶段、错误原因）用于事后分析 | MUST |

---
