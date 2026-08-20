# §16. 用语表

> 📄 **来源**: `UAI-BD-001 §16` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [15-risk-design-response](15-risk-design-response.md) | ➡️ 下一节: [17-traceability-matrix](17-traceability-matrix.md)

---


沿用需求定义书 `UAI-REQ-001` §5 术语定义；本文档新增以下设计层术语：

| 术语 | 定义 |
|---|---|
| ProcessingRun | 一次完整的资产处理流程执行实例，是可追溯性设计的核心锚点 |
| Test Double | 测试替身，用于在无外部依赖条件下进行确定性回归测试 |
| 降级模式（Degraded Mode） | 当外部依赖（LLM/Physics）不可用时，系统切换至规则驱动或标记结果为部分可信的运行模式 |

---
