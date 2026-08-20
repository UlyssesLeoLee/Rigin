# §7. 测试技法

> 📄 **来源**: `UAI-IT-001 §7` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [06-integration-targets](06-integration-targets.md) | ➡️ 下一节: [08-environment](08-environment.md)

---


| 技术 | 适用场景 |
|---|---|
| **接口契约测试 (Contract)** | 对模块间数据契约（GeometryEvidence/RigHypothesis/ValidationReport 等）做 schema 验证, 确认上下游对字段语义理解一致 |
| **数据流追踪 (Data Flow)** | 对跨模块传递的关键对象, 在源/中/汇三处断言 schema_version/字段非空/引用有效 |
| **集成覆盖率 (Integration Coverage)** | 对每个集成点构造"调用对"覆盖率指标: 调用次数 / 错误传播路径数 / 降级路径命中数 |
| **降级路径传播 (Degraded Path)** | LlmDegraded/PhysicsSkipped 等降级标志在下游模块须被正确识别, 不虚报高置信度 |
| **Provider 切换集成 (Provider Swap)** | 同集成点切换 Mock/Real Provider, 调用方代码无修改 |
| **状态机跨模块 (Cross-Module State)** | ProcessingRun 状态机在多模块串联下的状态转移正确性 |
| **错误传播 (Error Propagation)** | 模块内错误须被下游正确接收并转化为合适的错误码 (UAI-ERRC-*) 与 ProcessingRun.degraded_mode_flags |
| **一致性 (Consistency)** | 相同输入在端到端集成下产出与单模块单元测试组合一致的最终结果 |

---
