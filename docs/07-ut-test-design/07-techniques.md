# §7. 测试技法

> 📄 **来源**: `UAI-UT-001 §7` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [06-test-targets-coverage](06-test-targets-coverage.md) | ➡️ 下一节: [08-environment](08-environment.md)

---


| 技术 | 适用场景 |
|---|---|
| **等价类划分** | 按 UAI-FR-* 需求 ID 划分功能等价类，每个等价类至少 1 个代表用例。 |
| **边界值分析** | 对数值型输入（厚度/曲率/伸长度等）在 [0, 1] / 阈值附近构造边界值。 |
| **错误猜测** | 针对已知风险（R-01 LLM 不可靠、R-02 Bottleneck 误判等）设计对抗性用例。 |
| **状态转移测试** | 针对 ProcessingRun 状态机（Accepted→Running→Completed/PartiallyCompleted/Failed）与 ValidationReport 状态构造覆盖。 |
| **契约测试** | 对 Provider 抽象接口（LLM/Physics/Vector/Graph/DCC）构造符合 §8.5 / §11.5 接口契约的 Mock 实现，确保调用方契约兼容性。 |
| **属性测试（Property-based）** | 对结构不变量（如 Region Adjacency Graph 无环、Skeleton Hierarchy 严格树形）使用随机生成+不变量断言。 |
| **黄金主测试（Golden Master）** | 对 DSL 编译、Bottleneck 评分等确定性算法使用固定输入+固定期望输出比对。 |

---
