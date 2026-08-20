# §13. 测试工具链选型

> 📄 **来源**: `UAI-TECH-001 §13` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [12-parallelism](12-parallelism.md) | ➡️ 下一节: [14-cicd-quality-gates](14-cicd-quality-gates.md)

---


> **本节摘要**: cargo test + rstest + mockall + proptest + insta + cargo-tarpaulin + cargo-mutants + criterion。

### cargo test (内置)

> **选用** ✅

**版本范围**: `—`

**选型理由**:

Rust 官方测试 runner, #[test] / #[tokio::test] / 集成测试目录约定; 零额外依赖。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| cargo-nextest | 更快, 更友好的输出; V1+ 评估。 |

**使用制约**: lib / bins / tests / examples 四类测试目录; #[test] 单测 + tests/ 集成 + examples/ 示例。

---

### rstest

> **选用** ✅

**版本范围**: `0.18.x`

**选型理由**:

1) 参数化测试 (#[case(1, 2, 3)]); 2) fixture 注入 (#[fixture]); 3) 与 cargo test 集成。

**使用制约**: 用于减少样板代码 (尤其 UAI-UT-001 170 条用例); fixture 隔离状态。

---

### mockall

> **选用** ✅

**版本范围**: `0.11.x`

**选型理由**:

1) 自动生成 trait mock (#[automock]); 2) 设置期望 (expect_call); 3) 满足 UAI-UT-001 §4 测试设施 (Mock 工具能力方向)。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| mock-it / faux | 功能覆盖不如 mockall; 不选。 |

**使用制约**: 用于 Provider 抽象 (LlmProvider / PhysicsEngine / VectorStore) 的 mock; in-memory impl 与 mockall 互补 (前者真实场景, 后者断言行为)。

---

### proptest

> **选用** ✅

**版本范围**: `1.x`

**选型理由**:

1) Property-based 测试, 自动生成随机输入验证不变量 (Region Adjacency 树形 / Skinning 归一化 / PartGraph 无环); 2) 满足 UAI-UT-001 §2.2 属性测试技术。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| quickcheck (Rust) | API 类似, 生态略小; 不选。 |

**使用制约**: 配置 case 数量 (PoC: 256; V1+: 10000); 失败用例自动缩减; 10000 cases 仅在 nightly CI 跑。

---

### insta

> **选用** ✅

**版本范围**: `1.x`

**选型理由**:

1) Snapshot 测试 (DSL 编译输出 / Bottleneck 评分 / PartGraph 序列化); 2) snapshot 文件随代码 review; 3) 满足 UAI-UT-001 §2.2 黄金主测试。

**使用制约**: snapshot 文件与代码同仓, 不可随意修改; 浮点输出用 deterministic mode 或容差比对。

---

### cargo-tarpaulin / cargo-llvm-cov

> **选用** ✅

**版本范围**: `—`

**选型理由**:

1) 代码覆盖率工具, 满足 UAI-UT-001 §6.2 覆盖目标 (语句 0.85 / 分支 0.75); 2) tarpaulin 简单, llvm-cov 更准 (支持 branch coverage); 3) 选 tarpaulin 起步, V1+ 评估 llvm-cov。

**使用制约**: measurement scope: lib.rs 起的 domain 子模块; 不含 bin/cli/example; CI 必过覆盖率门禁。

---

### cargo-mutants

> **选用** ✅

**版本范围**: `24.x`

**选型理由**:

Mutation testing, 验证测试用例检出能力, 满足 UAI-UT-001 §2.4 mutation score ≥ 0.70; 核心模块 (MOD-001/003/004/008/009/010) 强制。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| mutagen | cargo-mutants 集成更好; 不选。 |

**使用制约**: 仅在 nightly CI 跑 (耗时较长); V1+ 视情况扩大覆盖模块。

---

### criterion

> **选用** ✅

**版本范围**: `0.5.x`

**选型理由**:

1) 性能基准测试, 满足 UAI-ST-001 §8 性能测试; 2) 统计显著 (P50/P95/P99); 3) 与 cargo bench 集成。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| divan | 更现代, 但生态小于 criterion; 评估。 |

**使用制约**: 用于 PoC 阶段建立基线 (端到端延迟/吞吐); V1+ 持续回归; thresholds/ 目录存放基线 JSON。

---
