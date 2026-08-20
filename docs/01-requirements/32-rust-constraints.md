# §32. Rust Technical Constraints

> 📄 **来源**: `UAI-REQ-001 §32` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [31-observability-requirements](31-observability-requirements.md) | ➡️ 下一节: [33-deployment-constraints](33-deployment-constraints.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-NFR-RUST-001 | Rust 为核心运行时 | 领域逻辑、DSL Parser、Compiler、图处理、API 服务均以 Rust 实现 | MUST |
| UAI-NFR-RUST-002 | 能力方向而非库锁定 | 需求阶段只描述能力要求（异步运行时能力、Web 服务能力、序列化能力、数据并行能力、数学/几何计算能力、图结构能力、GPU 抽象能力、跨语言 FFI 能力），不锁定具体第三方库选型 | MUST |
| UAI-NFR-RUST-003 | Python 边界隔离 | 若引入 Python AI Adapter，须通过进程边界或明确 FFI/IPC 契约与 Rust Core 通信，不得共享内存态领域模型 | MUST |
