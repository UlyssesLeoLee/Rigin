# §3. 用语定义

> 📄 **来源**: `UAI-UT-001 §3` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [02-scope](02-scope.md) | ➡️ 下一节: [04-preconditions-constraints](04-preconditions-constraints.md)

---


> 本节定义本文档专有术语; 跨文档通用术语 (Structural Evidence / Bottleneck / Region / Universal Rig Graph 等) 见 `UAI-REQ-001 §5 用语定义`。

| 术语 | 定义 |
|---|---|
| 单体测试 (单体テスト) | 针对单个函数/结构体的隔离测试, 通常为同一 crate 内 #[test] 函数, 不跨模块边界调用真实实现 (外部依赖须 Mock)。 |
| Mock / Stub / Spy | 测试替身 (Test Double) 的三种角色: Mock 验证行为, Stub 提供固定返回值, Spy 记录调用历史。 |
| Property-based Testing | 基于属性的测试, 自动生成随机输入并验证不变量, 用于算法/数据结构 (如 Region Adjacency 树形不变量) 验证。 |
| Snapshot Testing | 对确定性算法输出做快照比对, 适用于 DSL 编译、Bottleneck 评分等纯函数 (浮点须 deterministic mode)。 |
| Mutation Testing | 通过注入代码变异验证测试用例检出能力, mutation score = 被检出变异 / 总变异数。 |
| Line / Branch / Path Coverage | 覆盖率三个层级: 行覆盖 (语句执行比例) / 分支覆盖 (if-else 两支均被覆盖) / 路径覆盖 (所有控制流路径)。 |
| 测试夹具 (Fixture) | 测试数据与初始状态的统称, 含 mesh 文件、Evidence 预置、in-memory store 等。 |

---
