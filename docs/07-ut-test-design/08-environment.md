# §8. 测试环境

> 📄 **来源**: `UAI-UT-001 §8` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [07-techniques](07-techniques.md) | ➡️ 下一节: [09-data](09-data.md)

---


### 测试设施架构

建立 `tests/test_doubles/` 目录，统一托管所有 Mock 实现；Mock 与产品代码同 crate 编译以便类型检查，但通过 cfg(test) 隔离避免进入发布物。

### 各组件

| 设施 | 描述 |
|---|---|
| **fixture_management** | 测试资产（mesh / 序列 / 视频 / 3DGS）以二进制形式提交至 tests/fixtures/，配合 fixtures.toml 元数据描述文件（含预期分类/反例标记/定性期望方向）。 |
| **assertion_libraries** | 基础断言: 内置 assert!/assert_eq!; 浮点容差: approx crate 或自定义 ulps 容差; JSON Schema 校验: jsonschema crate; 图同构: 自定义或 petgraph 辅助。 |
| **property_testing** | 使用 proptest / quickcheck 风格框架; DSL 解析、Region Adjacency 构造、Pattern 抽象等场景生成随机输入并验证不变量。 |
| **snapshot_testing** | 对确定性算法（DSL 编译输出、Bottleneck 评分）的输出使用 insta 或等价 snapshot 测试，snapshot 文件与代码同仓 review。 |
| **coverage_tool** | cargo-tarpaulin 或 cargo-llvm-cov; 在 CI 中生成 coverage.html 与 lcov.info; 覆盖率门禁以 core 模块（lib.rs 起的 domain 层）为目标范围，不含 bin/cli 与 example。 |
| **test_execution_modes** | fast (默认): 排除 marked_slow 的用例，CI 必跑，< 5 min; full: 包含所有用例，含 mutation testing，本地/CI nightly; property: 仅属性测试，独立 run profile |
| **mock_provider_reuse** | 复用 UAI-MOCK-001 定义的 Mock Provider，但本层级关注 Mock 自身的单元测试（即"测 Mock 行为是否符合契约"，而非通过 Mock 测产品）。 |


---
