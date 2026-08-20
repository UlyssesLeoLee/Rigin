# §7. 外部接口设计（UAI-BD-IF-*）

> 📄 **来源**: `UAI-BD-001 §7` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [06-data-design](06-data-design.md) | ➡️ 下一节: [08-processing-flow](08-processing-flow.md)

---


> 本节定义接口契约层面的请求/响应结构方向，不锁定具体序列化格式或传输协议实现细节（如是否为 REST/gRPC，留待详细设计阶段依据 UAI-NFR-RUST-002 的能力方向选型）。

### 7.1 UAI-BD-IF-001 资产提交接口

- 对应需求：UAI-API-001
- 请求概念结构：资产文件引用/内容、资产类型标注（MVP: Static Mesh）、可选处理参数（如是否启用某些非 MUST 验证项）
- 响应概念结构：`ProcessingRun` ID、初始状态（Accepted/Rejected + 原因）

### 7.2 UAI-BD-IF-002 结果查询接口

- 对应需求：UAI-API-002
- 请求概念结构：`ProcessingRun` ID 或 `Asset` ID
- 响应概念结构：Structural Part Graph、Rig Graph（Universal + 导出的 Skeleton 子集）、Confidence Data 列表、Validation Report

### 7.3 UAI-BD-IF-003 人工修正提交接口

- 对应需求：UAI-API-003
- 请求概念结构：目标 `ArticulationHypothesis`/Joint 引用、修正内容、修正原因（可选）
- 响应概念结构：`CorrectionRecord` ID、确认状态

### 7.4 UAI-BD-IF-004 CLI 设计方针

- 对应需求：UAI-API-004
- CLI 须覆盖：提交资产（同步/异步模式）、查询状态与结果、批量提交（对应 UAI-NFR-PERF-002）、导出结果到本地文件
- CLI 为 MVP 的主要交互入口，API 为其底层能力的可编程访问方式

### 7.5 UAI-BD-IF-005 内部 Provider 抽象接口设计方针（对应 UAI-NFR-EXT-001）

以下四类外部依赖须通过统一抽象接口接入，接口契约（请求/响应形状）在本阶段定义，具体 Provider 实现留待详细设计：

| Provider 类别 | 抽象接口职责 | 对应需求 |
|---|---|---|
| LLM Provider | 输入 Structural Evidence（结构化文本/JSON），输出 DSL 假设 + 初步置信度 | UAI-FR-AI-005 |
| Physics Engine | 输入 Rig Hypothesis + Motion Probe 定义，输出 Validation Report | UAI-FR-PHY-009 |
| Vector Store | 输入查询向量，输出 Top-K 相似节点引用 | UAI-FR-VEC-001 |
| Graph Store | 输入图查询（关系模式匹配），输出匹配子图 | UAI-FR-GRAPH-004 |

---
