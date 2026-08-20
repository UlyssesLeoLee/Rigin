# §7. 运行时与基础库选型

> 📄 **来源**: `UAI-TECH-001 §7` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [06-core-language](06-core-language.md) | ➡️ 下一节: [08-geometry-topology-math](08-geometry-topology-math.md)

---


> **本节摘要**: tokio 异步运行时 + serde 序列化 + thiserror/anyhow 错误处理 + tracing 日志 + clap CLI。

### tokio

> **选用** ✅

**版本范围**: `1.x (≥ 1.36)`

**选型理由**:

1) Rust 异步生态事实标准, 主流 Web 框架 (axum/actix-web) / 数据库驱动 (sqlx) 全部基于 tokio; 2) 高性能多线程调度器; 3) 完善的 I/O 抽象 (TcpStream/Process/File); 4) 与 tracing / serde / hyper 等无缝集成。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| async-std | 生态覆盖度不如 tokio, 部分库 (如 sqlx) 优先 tokio; PoC 阶段不选。 |
| smol | 轻量但生态小, V1+ 评估。 |

**使用制约**: feature: full (含 fs/process/net/time); 多线程 runtime; #[tokio::test] 用于异步测试。

---

### serde

> **选用** ✅

**版本范围**: `1.x`

**选型理由**:

Rust 序列化事实标准, JSON/YAML/TOML/BSON/Postcard 全部支持; derive 宏简化代码; Provider IPC/Evidence 持久化统一格式。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| 手工序列化 | 重复劳动且易错, 不选。 |

**使用制约**: feature: derive; format 主要 JSON (inter-process), 评估 Postcard (二进制, 性能敏感路径)。

---

### thiserror + anyhow

> **选用** ✅

**版本范围**: `thiserror 1.x, anyhow 1.x`

**选型理由**:

1) thiserror 用于领域库, 定义结构化错误类型 (ErrorCode); 2) anyhow 用于应用层与测试, 包装 + 上下文添加; 3) 二者配合实现 '领域严格 + 应用灵活' 的错误处理层次。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| eyre | 与 anyhow 类似, 但生态更倾向 anyhow; 不选。 |

**使用制约**: 模块库 (lib.rs) 使用 thiserror; bin/cli/集成测试使用 anyhow。

---

### tracing + tracing-subscriber

> **选用** ✅

**版本范围**: `0.1.x`

**选型理由**:

1) 结构化日志标准 (UAI-NFR-OBS-001), span-based 上下文追踪 (满足 ProcessingRun.stage_timeline 可追溯性); 2) 与 tokio 集成优秀; 3) 支持 JSON 输出供 ELK/Loki 解析。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| log + env_logger | 无 span 概念, 异步上下文难追踪; 不选。 |

**使用制约**: feature: env-filter, json; 关键处理阶段 (拆分/检索/推理/验证) 强制 span; 关键 ID (run_id / asset_id / hypothesis_id) 注入到 span 字段。

---

### clap

> **选用** ✅

**版本范围**: `4.x (含 derive)`

**选型理由**:

1) CLI 事实标准 (UAI-API-004), derive 宏简化参数定义; 2) 自动生成 --help; 3) 子命令嵌套支持 (submit/status/result/correct/batch-submit/export)。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| structopt | 已合并入 clap 4, 不再单独使用。 |

**使用制约**: derive feature; V1+ 阶段可选 V1+ extensions (V1+ 才用得到)。

---
