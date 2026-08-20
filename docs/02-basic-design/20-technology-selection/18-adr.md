# §18. 决策记录 (ADR)

> 📄 **来源**: `UAI-TECH-001 §18` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [17-risk-register](17-risk-register.md) | ➡️ 下一节: [19-cross-references](19-cross-references.md)

---


> 重要技术选型决策的不可变记录, 后续变更须追加新 ADR (不修改历史)。

### ADR-001: Rust 作为核心领域语言

**状态**: Accepted  
**日期**: 2026-08-18

**背景 (Context)**: UAI 系统需要高性能、内存安全、热路径可控的领域逻辑; 同时需对接 AI/ML 生态

**决策 (Decision)**: Rust 用于全部领域逻辑 (模块 1-13), Python 仅限 AI Adapter 边界 (UAI-NFR-GEN-001~003)

**结果 (Consequences)**: + 内存安全/零成本抽象; + 异步 + 并行生态成熟; - 学习曲线; - AI/ML 生态覆盖度弱于 Python; - 编译时间较长

**备选方案 (Considered)**: C++ (无内存安全), Go (GC 不可控), Python 核心 (无类型系统 + 性能不可接受)

---

### ADR-002: tokio 作为异步运行时

**状态**: Accepted  
**日期**: 2026-08-18

**背景 (Context)**: 需要 I/O 并发 (HTTP/DB/CLI subprocess) + 大量第三方库依赖

**决策 (Decision)**: tokio 1.x, feature: full

**结果 (Consequences)**: + 生态最大; + tracing/serde 集成; - 与 sync code 互操作需 spawn_blocking

**备选方案 (Considered)**: async-std (生态弱), smol (生态更弱), 纯同步 (无法满足 CLI/HTTP 并发)

---

### ADR-003: PoC 阶段全 Mock Provider

**状态**: Accepted (PoC), 后续 V1+ Re-evaluate  
**日期**: 2026-08-18

**背景 (Context)**: PoC 阶段目标是验证架构 (Provider 抽象 + 13 模块) 而非物理仿真准确性; 真实 Provider 接入成本高 (账号/密钥/集成)

**决策 (Decision)**: PoC 阶段 LLM/Physics/Vector/Graph/DCC 全部 Mock (UAI-MOCK-001); V1+ 按 §9 评估并替换

**结果 (Consequences)**: + PoC 周期短; + 架构验证聚焦; - PoC 不验证真实 Provider 行为; V1+ 需补充真实 Provider 集成测试

**备选方案 (Considered)**: PoC 接入真实 Provider (周期长), 完全无 Mock (无法验证降级路径)

---

### ADR-004: 不锁具体 crate 最终版本

**状态**: Accepted (与 UAI-NFR-RUST-002 一致)  
**日期**: 2026-08-18

**背景 (Context)**: 需求阶段明确要求能力方向而非具体选型; 生态演进快, 锁定版本可能阻碍升级

**决策 (Decision)**: 本文件给出版本范围 (如 1.x, ≥ 1.75) 而非精确版本; 实际版本由 Cargo.lock 在依赖管理策略下确定

**结果 (Consequences)**: + 升级灵活; + 跟踪生态演进; - 需在 ADR 中显式记录关键决策 (升级时评估)

**备选方案 (Considered)**: 锁定具体版本 (如 tokio =1.36.0 精确) 阻碍升级; 锁定 minor (如 tokio =1.x) 折中

---

### ADR-005: Python 仅在独立进程边界使用

**状态**: Accepted  
**日期**: 2026-08-18

**背景 (Context)**: UAI-NFR-RUST-003 要求 Python 与 Rust Core 进程边界清晰, 不共享内存

**决策 (Decision)**: Python AI Adapter 作为独立进程, 通过 JSON/Protobuf over stdio 与 Rust 通信; 禁止 ctypes / PyO3 直接嵌入 (PoC 阶段)

**结果 (Consequences)**: + 进程隔离, Core 不受 AI Adapter 崩溃影响; + Python 生态完整; - IPC 性能损失; V1+ 评估 PyO3 嵌入的可行性

**备选方案 (Considered)**: PyO3 嵌入 (进程隔离弱), CFFI (类似 PyO3 但 C 风格)

---

### ADR-006: 几何/拓扑/物理 库选型

**状态**: Accepted (PoC)  
**日期**: 2026-08-18

**背景 (Context)**: 需要 3D 几何/拓扑分析/物理仿真; 生态有 nalgebra/glam/parry3d/Rapier 等候选

**决策 (Decision)**: PoC 阶段: nalgebra (线性代数) + parry3d (几何查询) + petgraph (图结构) + rstar (空间索引); V1+ 物理仿真评估 Rapier3D (parry3d 同生态)

**结果 (Consequences)**: + nalgebra/parry3d 互操作良好; + petgraph 满足 Region Adjacency 需求; - nalgebra 体积大 (编译时间)

**备选方案 (Considered)**: glam (轻量但功能不全), ndarray (通用但不针对 3D), 手工实现 (重复劳动)

---
