# §4. 前提条件·制约条件

> 📄 **来源**: `UAI-UT-001 §4` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [03-terms](03-terms.md) | ➡️ 下一节: [05-strategy](05-strategy.md)

---


### 4.1 前提条件 (前提条件)

> 系统能够实施本文档定义内容所必须满足的前置条件。

- 上游设计文档 (UAI-REQ-001 v0.3 / UAI-BD-001 v0.3 / UAI-DD-001 v0.3) 已承認, 模块边界与接口契约稳定。
- Mock Provider 项目 (UAI-MOCK-001) 已实现并提供 §8.5 接口契约的 Mock 实现。
- 测试资产 (FIX-001~005, 见 UAI-MOCK-001 Part B.4) 已构造并托管。
- Rust 工具链 (stable) + cargo-tarpaulin/cargo-mutants/proptest 等测试工具已就绪 (能力方向, 具体 crate 选型见 §8)。

### 4.2 制约条件 (制約条件)

> 本文档需在以下制约条件下成立; 违反制约条件可能导致设计失效或需重新审视。

- 本阶段 (PoC) 不引入 GPU 依赖; 几何/拓扑特征计算走 CPU 路径, 性能断言按 CPU 路径设定。
- Python 仅在 Mock LLM (MOD-007) 边界使用, 不得承载任何核心领域逻辑 (UAI-NFR-GEN-001~003)。
- 覆盖率门禁按 ipa_standards.SECTION_STRUCTURES 中定义的 0.85/0.75 目标, 不可下调。
- 覆盖率工具的 measurement scope 仅限 core domain 层 (lib.rs 起的 domain 子模块), 不含 bin/cli/example。

### 4.3 假设 (Assumptions)

> 当前阶段假定成立的外部条件, 若后续被推翻, 需重新审视本文档结论。

- A-UT-01: 浮点计算可通过 deterministic mode (如 RUSTFLAGS='-C target-feature=+avx2' 锁定, 或数值化输入对比) 实现跨平台字节级一致。
- A-UT-02: Property-based 测试生成器在合理时间预算 (PoC 阶段单次不超过 10000 cases) 内可达到足够覆盖。

---
