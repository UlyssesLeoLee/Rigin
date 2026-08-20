# §8. 风险（承接需求 §41，聚焦本阶段新增风险）

> 📄 **来源**: `UAI-POC-001 §8` ([返回原文](../04-poc-plan/UAI-PoC-Development-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — PoC 最小闭环开发计划书  
> ⬅️ 上一节: [07-followup-roadmap](07-followup-roadmap.md) | ➡️ 下一节: [09-self-review](09-self-review.md)

---


| 编号 | 风险 | 应对 |
|---|---|---|
| UAI-POC-RISK-001 | Mock Provider 契约与未来真实 Provider 实际行为差异过大，导致"Mock 通过但真实接入失败" | §5 EXIT-008 强制要求契约一致性架构评审；Mock 行为模式须覆盖正常/失败/边界三类，不能只覆盖"理想路径" |
| UAI-POC-RISK-002 | 为求"跑通"而弱化 UAI-FR-TOP-006（Bottleneck≠Joint）约束，用简化逻辑直接判定 | EXIT-002 强制反例测试作为验收门槛，不可跳过 |
| UAI-POC-RISK-003 | 最小闭环范围被隐性放大（Scope Creep），实际做成了完整 MVP 才交付 | §2.2 明确排除清单具有一票否决效力，评审时逐条核对 |

---
