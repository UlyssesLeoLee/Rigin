# §11. Use Case 列表（概要）

> 📄 **来源**: `UAI-REQ-001 §11` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [10-user-journey](10-user-journey.md) | ➡️ 下一节: [12-system-boundary](12-system-boundary.md)

---


| ID | 用例 | 触发者 | 概述 |
|---|---|---|---|
| UC-01 | 静态网格结构分解 | Artist / Pipeline | 输入 Mesh，输出 Structural Part Graph |
| UC-02 | 关节假设生成 | 系统（自动） | 基于证据生成多假设 Articulation Hypothesis |
| UC-03 | 物理验证 | 系统（自动） | 对 Rig Hypothesis 执行 Motion Probe 与仿真校验 |
| UC-04 | 相似结构检索 | 系统（自动） | Vector + Graph 检索历史相似案例 |
| UC-05 | 人工修正录入 | Artist | 修改 AI 判断，系统记录修正原因与结果 |
| UC-06 | 经验回写与规律挖掘 | 系统（离线批处理） | 将成功/失败案例沉淀为 Pattern/Rule |
| UC-07 | 运动证据驱动结构发现 | Artist / Pipeline | 基于视频/序列证据推导结构与关节 |
| UC-08 | 置信度与解释查询 | Artist | 查看某关节判断的证据、置信度、备选假设 |
| UC-09 | 批量资产处理 | Pipeline 工程师 | 批量提交资产，异步获取结构与 Rig 结果 |

---
