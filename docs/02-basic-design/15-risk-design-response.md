# §15. 风险与设计层应对（UAI-BD-RISK-*，承接需求 §41）

> 📄 **来源**: `UAI-BD-001 §15` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [14-test-policy](14-test-policy.md) | ➡️ 下一节: [16-terms](16-terms.md)

---


| 设计 ID | 承接风险 | 设计层应对 |
|---|---|---|
| UAI-BD-RISK-001 | R-01（LLM 不可靠） | §5.5 降级路径设计 + §8.2 失败路径设计，确保 LLM 故障不阻断整体流程且不虚报置信度 |
| UAI-BD-RISK-002 | R-02（Bottleneck 误判为 Joint） | §5.2 设计约束（瓶颈仅输出证据强度，非布尔结论）+ §14 反例回归测试 |
| UAI-BD-RISK-003 | R-03（图数据库职责蔓延） | §6.3 数据职责边界设计，原始几何/向量数据不进入图存储 |
| UAI-BD-RISK-004 | R-04（Python 侵入核心） | §10 Rust 技术约束落实设计，明确 Python 仅存在于模块 7 的独立进程边界 |
| UAI-BD-RISK-005 | R-06（物理验证成本高） | §8.2 验证不可用时的降级路径 + MVP 阶段仅验证三项（对应需求 §39） |

---
