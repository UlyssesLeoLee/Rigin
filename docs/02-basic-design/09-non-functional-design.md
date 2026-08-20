# §9. 非功能设计（UAI-BD-NFR-*）

> 📄 **来源**: `UAI-BD-001 §9` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [08-processing-flow](08-processing-flow.md) | ➡️ 下一节: [10-rust-constraints](10-rust-constraints.md)

---


### 9.1 性能设计方针（对应 §29）

- UAI-BD-NFR-001：Geometry/Topology 特征抽取阶段设计为可并行任务单元（按 Region 或按网格分块并行），以利用多核（对应 UAI-NFR-PERF-003）。
- UAI-BD-NFR-002：批量资产处理设计为异步队列模式（提交即返回 `ProcessingRun` ID，结果异步查询），避免同步阻塞（对应 UAI-NFR-PERF-002）。
- UAI-BD-NFR-003：具体性能 SLA 数值（吞吐、延迟阈值）留待详细设计阶段基于基准测试确定（对应需求 Open Issue OI-01），本阶段仅确定"异步 + 并行"的设计方向。

### 9.2 可扩展性设计（对应 §28.2）

- UAI-BD-NFR-004：LLM/Physics/Vector/Graph 四类外部依赖均通过 §7.5 定义的抽象接口接入，核心模块（4/6/8/10）不得直接依赖具体 Provider 的 SDK 类型，只依赖抽象接口类型。

### 9.3 部署设计方针（对应 §28.3、§33）

- UAI-BD-NFR-005：MVP 部署为单机本地进程（含内嵌或本地可选 Vector/Graph Store），符合 Local-first 要求（UAI-NFR-DEPLOY-001）。
- UAI-BD-NFR-006：模块间通信在 MVP 阶段可为进程内函数调用；服务化边界（若干模块拆分为独立 Service）在详细设计阶段依据实际性能瓶颈决定，本阶段不预先锁定（对应 UAI-NFR-DEPLOY-004）。

### 9.4 安全设计方针（对应 §30）

- UAI-BD-NFR-007：Ingestion 阶段（UAI-BD-FUNC-013）承担输入校验职责，是唯一允许接受外部不可信输入的边界模块。
- UAI-BD-NFR-008：LLM/云服务调用凭据须通过独立配置/密钥管理机制注入，不与领域数据混合存储或记录在日志中。

### 9.5 可观测性设计方针（对应 §31）

- UAI-BD-NFR-009：每个 `ProcessingRun` 须记录各阶段（1-10）的开始/结束时间、状态、关键中间结果引用，形成可追溯执行轨迹。
- UAI-BD-NFR-010：Confidence & Explanation Service（模块10）的输出须包含足够信息以回答"某关节判断的证据链是什么"（对应 UAI-NFR-OBS-002）。

---
