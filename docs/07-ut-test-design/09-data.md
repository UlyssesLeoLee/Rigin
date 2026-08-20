# §9. 测试数据

> 📄 **来源**: `UAI-UT-001 §9` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [08-environment](08-environment.md) | ➡️ 下一节: [10-test-cases-modules](10-test-cases-modules.md)

---


| 类别 | 来源 | 存储 |
|---|---|---|
| 标准测试资产 (FIX-001~005) | UAI-MOCK-001 Part B.4 | `tests/fixtures/` (LFS 或 git) |
| 边界用例资产 | 手工构造 | `tests/fixtures/edge_cases/` |
| 反例资产 (Bottleneck≠Joint) | 手工构造 + 标注 | `tests/fixtures/counterexamples/` |
| V1+ 输入类型资产 | 第三方公开数据集 + 手工构造 | `tests/fixtures/v1/<type>/` |
| Golden 输入 (编译算法) | 手工构造 | `tests/fixtures/golden_inputs/` |

**fixtures.toml 规范** (每个资产元数据):
```toml
[FIX-001]
category = "humanoid"
is_counterexample = false
expected_qualitative = "high_confidence_skeleton"
size = "medium"
source = "synthetic"
license = "internal"
```

---
