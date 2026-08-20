# §9. 测试数据

> 📄 **来源**: `UAI-IT-001 §9` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [08-environment](08-environment.md) | ➡️ 下一节: [10-test-cases](10-test-cases.md)

---


| 类别 | 来源 | 存储 |
|---|---|---|
| 集成测试 fixture | 完整证据上下文 (含已计算 Geometry/Topology) | `tests/integration/fixtures/` |
| Mock Provider 行为预设 | UAI-MOCK-001 Part C.1~C.3 | `tests/test_doubles/` |
| V1+ 集成 fixture | 新输入类型 + 新输出原语组合 | `tests/integration/v1_plus/` |
| In-memory store 实例 | 运行时构造 | 进程内 |

---
