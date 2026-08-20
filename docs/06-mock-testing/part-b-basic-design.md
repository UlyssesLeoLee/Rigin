# Part B. 基本设计（对应 UAI-BD-001 层级）

> 📄 **来源**: `UAI-MOCK-001 Part B` ([返回原文](../06-mock-testing/UAI-Mock-Test-Project-Design.md))  
> 📑 **所属文档**: UAI Mock 测试项目设计书  
> ⬅️ 上一节: [part-a-requirements](part-a-requirements.md) | ➡️ 下一节: [part-c-detailed-design](part-c-detailed-design.md)

---


## B.1 系统构成

```
tests/mock-harness/
  ├── mock_llm/          Mock LLM Provider 实现
  ├── mock_physics/       Mock Physics Provider 实现
  ├── mock_vector/         Mock Vector Store 实现
  ├── mock_graph/           Mock Graph Store 实现
  ├── fixtures/              测试资产集 + 元数据
  └── scenarios/              §A.4 断言规格对应的集成测试场景
```

## B.2 模块设计

| 设计 ID | 模块 | 职责 | 对应 Part A |
|---|---|---|---|
| UAI-MOCK-BD-001 | MockLlmProvider | 实现 UAI-DD-001 §8.5 LLM Provider 接口；内部维护「场景 → 响应」查找表，按测试用例 ID 或输入证据摘要哈希匹配预置响应 | UAI-MOCK-FR-001 |
| UAI-MOCK-BD-002 | MockPhysicsProvider | 实现 Physics Provider 接口；接收 Rig Hypothesis 引用，返回按测试用例预置的 ValidationMetrics | UAI-MOCK-FR-002 |
| UAI-MOCK-BD-003 | MockVectorStore / MockGraphStore | 实现 Vector/Graph Provider 接口；返回固定的 Top-K 候选列表（不做真实相似度计算） | UAI-MOCK-FR-003 |
| UAI-MOCK-BD-004 | FixtureCatalog | 测试资产的加载与元数据管理，供 scenarios 引用 | UAI-MOCK-FR-005 |
| UAI-MOCK-BD-005 | ScenarioRunner | 驱动"资产 + Mock 配置 → 运行 CLI 最小子集 → 断言输出"的集成测试执行 | UAI-MOCK-FR-006 |

## B.3 与产品核心模块的接口关系

Mock 模块不修改、不依赖 UAI 核心模块（UAI-BD-ARC-001~013）的内部实现，只作为 §7.5 Provider 抽象接口的一种实现体注入。核心模块通过配置（部署方案书 §5.1）决定装配 Mock 还是未来的真实 Provider，二者对核心模块而言类型等价。

## B.4 测试资产规格

| 资产 ID | 类别标注 | 用途 |
|---|---|---|
| FIX-001 | 人形（已知类别） | 验证常规分层拆分与对称性检测 |
| FIX-002 | 四足动物（已知类别） | 验证非人形模板下的拆分泛化 |
| FIX-003 | 未知/虚构类别（如多足混合结构） | 对应需求 KPI: Unknown Category Generalization，验证 UAI-FR-DEC-003/004 |
| FIX-004 | 哑铃形单一刚体（人工构造反例） | 高 Topological Bottleneck 但物理上不可动——对应 UAI-FR-TOP-006、AC-02、PoC EXIT-002 |
| FIX-005 | 简单铰接双段结构（正例） | 作为 FIX-004 反例的对照组，验证真实关节应获得更高置信度 |

---
