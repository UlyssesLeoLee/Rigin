# §12. 错误处理设计（UAI-BD-ERR-*，对应 §36）

> 📄 **来源**: `UAI-BD-001 §12` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [11-dsl-syntax-design](11-dsl-syntax-design.md) | ➡️ 下一节: [13-migration](13-migration.md)

---


| 设计 ID | 错误类别 | 设计对策 |
|---|---|---|
| UAI-BD-ERR-001 | 输入错误 | Ingestion 阶段统一拦截，返回结构化错误码 + 原因，不进入处理管线 |
| UAI-BD-ERR-002 | 内部处理失败（单元级） | 单 Region/单假设失败须被隔离，不影响其余单元；`ProcessingRun` 整体状态标记为"部分完成"而非整体失败 |
| UAI-BD-ERR-003 | 验证未通过 | 视为正常业务结果（非系统错误），通过 Validation Report 正常返回，驱动假设降权/重排序 |

---
