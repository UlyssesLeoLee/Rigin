# §6. 核心语言选型

> 📄 **来源**: `UAI-TECH-001 §6` ([返回原文](../UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [05-selection-principles](05-selection-principles.md) | ➡️ 下一节: [07-runtime-libraries](07-runtime-libraries.md)

---


> **本节摘要**: Rust 作为核心领域语言, Python 仅在 AI Adapter 边界使用。

### Rust

> **核心选用** ✅

**版本范围**: `stable (≥ 1.75)`

**选型理由**:

1) 内存安全 + 零成本抽象 + 强类型系统, 满足 UAI-NFR-RUST-001 (领域逻辑必须用 Rust); 2) 异步 (tokio) + 并行 (rayon) 生态成熟, 满足 UAI-NFR-PERF-003 (并行几何/拓扑); 3) Cargo 工具链与 crates.io 生态完善, 满足 UAI-NFR-RUST-002 (能力方向); 4) 无 GC, 实时性能可控, 适合热路径。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| C++ | 无内存安全保障, 需手动 RAII 与并发管理, 与 UAI-NFR-GEN-001 原则冲突; 不选。 |
| Go | 运行时 GC 暂停不可控, 数值计算生态弱; 不适合本系统。 |
| Java/Kotlin | JVM 启动开销大, 与 Rust Core 互操作复杂; 不选。 |

**使用制约**: edition 2021; MSRV 1.98.0 (per 2026-08-26 17:03 升 1.98.0;PoC 阶段前为 1.75.0,2026-08-20 升 1.82.0,本次升 1.98.0); unsafe 仅限 syscall/FFI 边界 (经 review); 编译目标: native (Linux x86_64/aarch64, macOS, Windows)。

**Rust 工具链**: edition: **2021**, MSRV: **1.98.0**

---

### Python

> **选用 (边界使用)**

**版本范围**: `≥ 3.11`

**选型理由**:

1) AI/ML 生态 (PyTorch / Transformers / sentence-transformers) 绝大多数为 Python 官方实现; 2) 满足 UAI-NFR-GEN-002 (Python 仅在生态必需时引入); 3) Python 仅在 MOD-007 (LLM Reasoning Adapter) 边界使用, 通过独立进程/明确 IPC 与 Rust Core 通信。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| Rust 原生 ML (tch-rs / candle) | 生态覆盖度尚不及 Python, 部分模型无 Rust 绑定; PoC 阶段不选, V1+ 视情况评估。 |

**使用制约**: 3.11+ (性能改进: zero-cost exception, faster CPython); 通过 subprocess / 标准化 JSON/Protobuf over stdio 与 Rust Core 通信, 不共享进程内存 (UAI-NFR-RUST-003)。

---
