# §4. 前提条件·制约条件

> 📄 **来源**: `UAI-TECH-001 §4` ([返回原文](../UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [03-terms](03-terms.md) | ➡️ 下一节: [05-selection-principles](05-selection-principles.md)

---


### 4.1 前提条件 (前提条件)

> 系统能够实施本文档定义内容所必须满足的前置条件。

- 上游需求/基本设计/详细设计 (UAI-REQ-001 / UAI-BD-001 / UAI-DD-001) v0.3 已承認。
- PoC 计划 (UAI-POC-001) §2 已明确最小闭环范围与 Mock 策略。
- 部署方案 (UAI-DEPLOY-001) §2 已明确 PoC 阶段运行环境 (Linux/macOS/Windows, CPU 路径)。
- Mock Provider 项目 (UAI-MOCK-001) Part C.1~C.5 已实现 Provider 行为契约。

### 4.2 制约条件 (制約条件)

> 本文档需在以下制约条件下成立; 违反制约条件可能导致设计失效或需重新审视。

- 本阶段 (PoC) 不引入 GPU compute 依赖, 几何/物理计算走 CPU 路径 (与 UAI-DEPLOY-001 §2 一致)。
- Python 仅在 MOD-007 (LLM Adapter) 边界使用, 通过独立进程通信 (UAI-NFR-RUST-003)。
- 具体 crate 版本不锁定 (Cargo.lock 提交, 但 Cargo.toml 中使用版本范围), 季度审查升级。
- unsafe 仅限 syscall/FFI 边界, 须经 review (UAI-NFR-GEN-001 Rust 安全保证)。
- PoC 阶段全 Mock, 真实 Provider 接入由 V1+ 评估 (ADR-003)。

### 4.3 假设 (Assumptions)

> 当前阶段假定成立的外部条件, 若后续被推翻, 需重新审视本文档结论。

- A-TECH-01: 主流 Rust crate (tokio/serde/nalgebra/petgraph) 的 MSRV 1.98 在 PoC 期间保持稳定, 不会因升级强制提升 MSRV。(per 2026-08-26 17:03 升 1.98.0,已 cargo check --workspace 验证兼容)
- A-TECH-02: Python 3.11+ 在 PoC 目标 OS 上 (Linux x86_64/aarch64, macOS, Windows) 均可用。
- A-TECH-03: Mock Provider 行为可代表 PoC 阶段所有外部依赖, 真实 Provider 接入时仅替换实现, 不修改调用方 (UAI-POC-EXIT-008)。

---
