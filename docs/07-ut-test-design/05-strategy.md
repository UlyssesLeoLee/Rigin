# §5. 测试策略

> 📄 **来源**: `UAI-UT-001 §5` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [04-preconditions-constraints](04-preconditions-constraints.md) | ➡️ 下一节: [06-test-targets-coverage](06-test-targets-coverage.md)

---


### 2.1 总体测试方法

白盒测试为主，以模块为粒度组织；Mock 替代外部 Provider 与跨模块依赖，保证测试在无外部服务条件下确定性与可重复执行。

### 2.2 测试技术与适用场景

| 技术 | 适用场景 |
|---|---|
| **等价类划分** | 按 UAI-FR-* 需求 ID 划分功能等价类，每个等价类至少 1 个代表用例。 |
| **边界值分析** | 对数值型输入（厚度/曲率/伸长度等）在 [0, 1] / 阈值附近构造边界值。 |
| **错误猜测** | 针对已知风险（R-01 LLM 不可靠、R-02 Bottleneck 误判等）设计对抗性用例。 |
| **状态转移测试** | 针对 ProcessingRun 状态机（Accepted→Running→Completed/PartiallyCompleted/Failed）与 ValidationReport 状态构造覆盖。 |
| **契约测试** | 对 Provider 抽象接口（LLM/Physics/Vector/Graph/DCC）构造符合 §8.5 / §11.5 接口契约的 Mock 实现，确保调用方契约兼容性。 |
| **属性测试（Property-based）** | 对结构不变量（如 Region Adjacency Graph 无环、Skeleton Hierarchy 严格树形）使用随机生成+不变量断言。 |
| **黄金主测试（Golden Master）** | 对 DSL 编译、Bottleneck 评分等确定性算法使用固定输入+固定期望输出比对。 |

### 2.3 Mock 策略

| 维度 | 方针 |
|---|---|
| **philosophy** | Mock 外部 Provider（LLM/Physics/Vector/Graph/DCC），不 Mock 核心领域逻辑（UAI-NFR-GEN-001 Rust 侧逻辑必须真实运行）。 |
| **tools** | Mock 工具能力方向: 函数级桩（trait mock）、行为预设（scenario-based mock）、调用记录（spy）。具体 crate 选型留待实装（候选：mockall、wiremock、custom scenario registry，参考 UAI-MOCK-001 的实现模式）。 |
| **fixture** | 测试资产（FIX-001~005）由 UAI-MOCK-001 提供；新输入类型（Point Cloud / 3DGS / Video）的 fixture 须按相同元数据规范构造。 |
| **determinism** | 所有时间相关测试使用注入时钟（clock injection），不依赖 wall clock。 |

### 2.4 覆盖目标

| 指标 | 目标值 | 备注 |
|---|---|---|
| **statement** | 0.85 | — |
| **branch** | 0.75 | — |
| **path** | 对所有关键算法（Bottleneck 评分/拆分终止/多假设排序/Pattern 抽象）覆盖主要路径，复杂分支不少于 60% | — |
| **mutation** | 对核心模块（MOD-001/003/004/008/009/010）执行 mutation testing，mutation score ≥ 0.70 | — |
| **note** | V1+ 扩展模块（DCC/新输入/新输出）的覆盖率目标初期为 0.70（语句）/ 0.60（分支），成熟后提升至核心模块标准。 | — |

### 2.5 命名约定

测试函数命名: `ut_<module>_<component>_<scenario>_<expected>`，例如 `ut_ingest_integrity_validator_non_manifold_mesh_returns_reject`。

### 2.6 测试隔离

每个测试用例须为独立 crate 内 #[test] / #[tokio::test] 函数，禁止用例间共享可变状态；使用 fresh fixture per case（#[fixture] 每次新建）。

### 2.7 异步处理

所有 async 函数测试使用 #[tokio::test] 或等价机制；不依赖真实时间（tokio::time::pause / advance）。


---
