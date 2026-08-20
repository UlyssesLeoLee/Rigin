# §12. 并行与性能

> 📄 **来源**: `UAI-TECH-001 §12` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [11-http-rpc](11-http-rpc.md) | ➡️ 下一节: [13-testing-toolchain](13-testing-toolchain.md)

---


> **本节摘要**: rayon (CPU 数据并行) + tokio 多线程 runtime (I/O 并发)。

### rayon

> **选用** ✅

**版本范围**: `1.x`

**选型理由**:

1) CPU 数据并行 (par_iter / par_bridge), 满足 UAI-NFR-PERF-003 (并行几何/拓扑); 2) 与 tokio 集成 (rayon::current_thread + tokio::spawn_blocking); 3) 简单易用。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| tokio::task::spawn_blocking | 用于 I/O 阻塞任务, 非纯数据并行; 与 rayon 互补。 |

**使用制约**: Region-level 并行采用 rayon par_iter; 不在 tokio 任务中直接用 rayon (死锁风险); 大网格 (1M 顶点) 实测调优 (chunk_size)。

---
