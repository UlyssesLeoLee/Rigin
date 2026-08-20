# §3. 用语定义

> 📄 **来源**: `UAI-TECH-001 §3` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [02-scope](02-scope.md) | ➡️ 下一节: [04-preconditions-constraints](04-preconditions-constraints.md)

---


> 本节定义本文档专有术语; 跨文档通用术语 (Structural Evidence / Bottleneck / Region / Universal Rig Graph 等) 见 `UAI-REQ-001 §5 用语定义`。

| 术语 | 定义 |
|---|---|
| Crates.io | Rust 官方包注册中心, 本项目所有 Rust 依赖的唯一来源 (排除临时 git/path 依赖)。 |
| MSRV (Minimum Supported Rust Version) | 本项目所支持的最旧 Rust 编译器版本, CI 在该版本上验证编译/测试。 |
| Feature Flag | Cargo 的条件编译机制, 用于按需引入可选依赖 (如 tokio 的 'full' feature)。 |
| Provider 抽象 | 见 UAI-BD-001 §7.5: LLM/Physics/Vector/Graph/DCC 外部依赖通过统一接口接入, 不与具体实现耦合 (UAI-NFR-EXT-001)。 |
| PoC Mock | PoC 阶段对外部 Provider 的全替代实现 (UAI-MOCK-001), 行为符合 §8.5 契约, V1+ 替换为真实 Provider。 |
| ADR (Architecture Decision Record) | 重要技术选型决策的不可变记录, 上下文 + 决策 + 后果 + 备选, 后续变更追加新 ADR。 |
| Cargo.lock 策略 | 是否将 Cargo.lock 提交到版本库的策略; 库 vs 二进制项目惯例不同。 |
| Snapshot 测试 | 对确定性算法输出做快照比对 (insta), snapshot 文件随代码 review。 |
| Mutation Testing | 通过注入代码变异验证测试用例检出能力, mutation score = 被检出变异 / 总变异数。 |

---
