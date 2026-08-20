# §4. 里程碑（UAI-POC-MS-*）

> 📄 **来源**: `UAI-POC-001 §4` ([返回原文](../04-poc-plan/UAI-PoC-Development-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — PoC 最小闭环开发计划书  
> ⬅️ 上一节: [03-wbs](03-wbs.md) | ➡️ 下一节: [05-exit-criteria](05-exit-criteria.md)

---


| 里程碑 | 达成标志 | 依赖 WBS |
|---|---|---|
| M1 单元级基础可用 | WBS-1~4 全部完成，Geometry/Topology 单元测试通过（对应 UAI-BD-TEST-001） | WBS-1~4 |
| M2 结构拆分可用 | 可对至少 3 个测试资产产出非空 Structural Part Graph | WBS-5 |
| M3 DSL/Compiler 闭环 | 可手写 DSL 文本，经 Validator+Compiler 产出 Rig Hypothesis，含至少一个编译失败用例验证 | WBS-6, WBS-7 |
| M4 Mock Provider 就绪 | 四类 Mock Provider 均实现 §8.5 契约，含正常/失败/边界三类响应模式 | WBS-8 |
| M5 端到端链路打通 | CLI `submit` 到 `result` 可返回含 Confidence 的完整结果（对应需求 AC-08） | WBS-9~13 |
| M6 最小闭环验收 | §5 全部退出准则通过，含反例测试集（UAI-FR-TOP-006 相关） | WBS-14, WBS-15 |

里程碑之间不设固定日历日期（本文档不承诺具体交付日期，由实际执行团队在启动时补充排期）；但要求严格保持 M1→M6 的依赖顺序，不允许在 M2 未达成前开始 WBS-9/10/11 的集成联调，以避免过早引入跨模块调试成本。

---
