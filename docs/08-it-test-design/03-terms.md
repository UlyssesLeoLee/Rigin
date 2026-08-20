# §3. 用语定义

> 📄 **来源**: `UAI-IT-001 §3` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [02-scope](02-scope.md) | ➡️ 下一节: [04-preconditions-constraints](04-preconditions-constraints.md)

---


> 本节定义本文档专有术语; 跨文档通用术语 (Structural Evidence / Bottleneck / Region / Universal Rig Graph 等) 见 `UAI-REQ-001 §5 用语定义`。

| 术语 | 定义 |
|---|---|
| 集成点 (Integration Point) | 两个相邻模块之间的接口与数据流, 是集成测试的核心组织单元。 |
| 接口契约 (Interface Contract) | 模块间数据对象的 Schema (字段/类型/不变量), 是契约测试的验证目标。 |
| 数据流追踪 (Data Flow Tracing) | 对跨模块传递的关键对象, 在源/中/汇三处断言 schema_version/字段非空/引用有效。 |
| 降级路径传播 (Degraded Path) | LlmDegraded/PhysicsSkipped 等降级标志在下游模块须被正确识别, 不虚报高置信度。 |
| Provider 切换 (Provider Swap) | 同集成点切换 Mock/Real Provider, 调用方代码无修改, 验证 UAI-NFR-EXT-001。 |
| In-Memory Store | 集成测试用的图/向量/经验存储的内存实现, 与生产接口一致 (UAI-NFR-EXT-001)。 |

---
