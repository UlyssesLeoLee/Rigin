# §3. 用语定义

> 📄 **来源**: `UAI-ST-001 §3` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [02-scope](02-scope.md) | ➡️ 下一节: [04-preconditions-constraints](04-preconditions-constraints.md)

---


> 本节定义本文档专有术语; 跨文档通用术语 (Structural Evidence / Bottleneck / Region / Universal Rig Graph 等) 见 `UAI-REQ-001 §5 用语定义`。

| 术语 | 定义 |
|---|---|
| 业务场景 (業務シナリオ) | 按 Use Case / User Journey 端到端描述用户视角的完整行为, 是系统测试的核心组织单元。 |
| 验收测试 (受け入れテスト) | 对应 UAI-REQ-001 §37 AC-01~08 的硬性验收门禁, 由业务方与 QA 共同签字。 |
| KPI 基线 | 性能/准确率等度量指标在 PoC 阶段首次实测建立的基线值, 后续版本对照回归。 |
| 降级路径 (Degraded Path) | Provider 不可用时系统切换的显式运行模式 (LlmDegraded/PhysicsSkipped/DccRpaFallbackUsed), 非错误状态。 |
| Soak Test | 24h+ 持续低负载运行, 用于检测内存泄漏/性能漂移/死锁等稳定性问题。 |
| Chaos Test (混沌测试) | 故障注入测试, 随机让 Provider 失败, 验证系统韧性。 |
| Provider 切换回归 (Mock↔Real) | Mock 与真实 Provider 行为等价性验证, 验证 UAI-NFR-EXT-001 架构不变性。 |

---
