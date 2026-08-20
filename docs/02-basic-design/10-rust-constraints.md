# §10. Rust 技术约束落实设计（UAI-BD-RUST-*）

> 📄 **来源**: `UAI-BD-001 §10` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [09-non-functional-design](09-non-functional-design.md) | ➡️ 下一节: [11-dsl-syntax-design](11-dsl-syntax-design.md)

---


- UAI-BD-RUST-001：模块 1-4, 6, 8, 10, 11, 13 须以 Rust 实现（对应 UAI-NFR-RUST-001）。
- UAI-BD-RUST-002：模块 7（LLM Reasoning Adapter）若需引入 Python（如调用特定研究模型的官方 Python 实现），须以独立进程/子服务形式存在，与 Rust Core 之间仅通过 §7.5 定义的抽象接口契约（结构化数据，非共享内存对象）通信，符合 UAI-NFR-RUST-003。
- UAI-BD-RUST-003：模块 9（Physics Validation Coordinator）中，Rust 侧负责协调与结果解析，具体物理仿真内核可为外部引擎（Rust 或非 Rust 均可，通过抽象接口调用），不违反 Rust Core 原则（物理引擎内核本身在系统边界外，见需求 §12）。
- UAI-BD-RUST-004：本阶段不锁定具体 crate（如是否用 petgraph/nalgebra 等），仅确认能力方向：异步运行时能力、Web 服务能力、序列化能力、数据并行能力、数学/几何计算能力、图结构能力、GPU 抽象能力、FFI 能力（对应 UAI-NFR-RUST-002）。

---
