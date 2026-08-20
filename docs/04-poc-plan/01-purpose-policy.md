# §1. 目的与基本方针

> 📄 **来源**: `UAI-POC-001 §1` ([返回原文](../04-poc-plan/UAI-PoC-Development-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — PoC 最小闭环开发计划书  
> ⬅️ 上一节: [00-document-mgmt](00-document-mgmt.md) | ➡️ 下一节: [02-scope-definition](02-scope-definition.md)

---


本计划的目标不是实现需求定义书 §39 MVP 范围的全部功能，而是实现一个**更小的、可在最短时间内跑通并证明架构假设成立的闭环**（下称"最小闭环"）。最小闭环是 MVP 的真子集，二者关系为：

```
最小闭环 ⊂ MVP（需求 §39）⊂ V1 ⊂ Research
```

基本方针：
- **先跑通，再补全**：最小闭环阶段允许所有外部依赖（LLM/Physics/Vector/Graph）使用 Mock 实现（见 `UAI-MOCK-001`），只要 Rust Core 领域逻辑（模块 1-4, 6, 8, 10-11, 13）是真实实现。
- **不跳过风险验证点**：需求文档标注为核心研究风险的两项（R-01 LLM 可靠性、R-07 未知类别泛化）即使在最小闭环阶段也不得用"假装通过"的方式回避——Mock LLM 必须能模拟"失败/低置信度"分支，最小闭环必须包含至少一个非训练模板类别的测试资产。
- **单元与集成解耦**：模块内部逻辑（Geometry/Topology/Decomposition/Compiler）先各自独立可测试，再组装为端到端链路，避免"先端到端、后补单测"的债务积累。

---
