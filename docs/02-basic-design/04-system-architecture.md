# §4. 系统构成设计（UAI-BD-ARC-*）

> 📄 **来源**: `UAI-BD-001 §4` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [03-system-summary](03-system-summary.md) | ➡️ 下一节: [05-function-design](05-function-design.md)

---


### 4.1 逻辑构成图

```
                        ┌─────────────────────────────────────────┐
                        │              UAI Rust Core                │
                        │                                           │
  Asset Input ────────▶ │  [1] Ingestion & Validation               │
                        │        │                                  │
                        │        ▼                                  │
                        │  [2] Geometry Feature Engine               │
                        │  [3] Topology Feature Engine               │
                        │        │                                  │
                        │        ▼                                  │
                        │  [4] Structural Decomposition Engine       │
                        │        (Structural Grammar Rule Set)       │
                        │        │                                  │
                        │        ▼                                  │
                        │  [5] Retrieval Coordinator ──────────────┼──▶ Vector Store (外部/可替换)
                        │        │                                  │
                        │        │                                  ├──▶ Graph Store (外部/可替换)
                        │        ▼                                  │      Instance / Experience / Pattern Graph
                        │  [6] Structural DSL Layer                  │
                        │        │                                  │
                        │        ▼                                  │
                        │  [7] LLM Reasoning Adapter ───────────────┼──▶ LLM Provider (外部/可替换)
                        │        │                                  │
                        │        ▼                                  │
                        │  [8] Rig Compiler (deterministic)          │
                        │        │                                  │
                        │        ▼                                  │
                        │  [9] Physics Validation Coordinator ───────┼──▶ Physics Engine (外部/可替换)
                        │        │                                  │
                        │        ▼                                  │
                        │ [10] Confidence & Explanation Service       │
                        │        │                                  │
                        │        ▼                                  │
                        │ [11] Human-in-the-loop Correction Service   │
                        │        │                                  │
                        │        ▼                                  │
                        │ [12] Learning Loop / Pattern Mining Worker  │
                        │                                           │
                        │  [13] API Gateway / CLI                    │
                        └─────────────────────────────────────────┘
```

### 4.2 モジュール一覧（模块一览）

| 设计 ID | 模块名 | 职责 | 部署单元角色（对应需求 UAI-NFR-DEPLOY-003） | 对应需求 |
|---|---|---|---|---|
| UAI-BD-ARC-001 | Ingestion & Validation | 校验输入资产格式与完整性，转换为内部统一表示 | Library / Process 入口 | UAI-NFR-SEC-001, UAI-ERR-001 |
| UAI-BD-ARC-002 | Geometry Feature Engine | 计算 Curvature/Thickness/Volume/Elongation/Symmetry/Spatial Relation/Geodesic/Medial | Library（可并行 Worker 化） | UAI-FR-GEO-001~006 |
| UAI-BD-ARC-003 | Topology Feature Engine | 计算 Connectivity/Component/Boundary/Seam/Branch/Loop/Bottleneck/Adjacency | Library | UAI-FR-TOP-001~006 |
| UAI-BD-ARC-004 | Structural Decomposition Engine | 执行层级化递归拆分，应用 Structural Grammar 规则集，判断拆分终止 | Library | UAI-FR-DEC-001~004, UAI-FR-GRAM-001~003 |
| UAI-BD-ARC-005 | Retrieval Coordinator | 协调 Vector 检索与 Graph 匹配，产出候选相似结构与模式 | Service（可远程调用 Vector/Graph Store） | UAI-FR-VEC-001~004, UAI-FR-GRAPH-001~003 |
| UAI-BD-ARC-006 | Structural DSL Layer | 定义 DSL 语法与语义，承载 LLM 输出的高层结构描述，作为 LLM 与 Compiler 之间的契约边界 | Library | UAI-FR-DSL-001~004 |
| UAI-BD-ARC-007 | LLM Reasoning Adapter | 封装 LLM Provider 调用，输入 Structural Evidence，输出 DSL 层多假设 + 置信度 | Service（外部 Provider 抽象层，含 Python Adapter 可能性） | UAI-FR-AI-001~006, UAI-NFR-EXT-001 |
| UAI-BD-ARC-008 | Rig Compiler | 确定性地将 DSL 编译为 Structural Graph / Articulation Graph / Rig Graph / Skeleton / Constraints / Skinning Regions | Library | UAI-FR-DSL-003, UAI-FR-RIG-001~006 |
| UAI-BD-ARC-009 | Physics Validation Coordinator | 协调外部物理引擎执行 Motion Probe/仿真，汇总验证结果，驱动假设重排序 | Service / GPU Worker | UAI-FR-PHY-001~009 |
| UAI-BD-ARC-010 | Confidence & Explanation Service | 汇总证据、假设、验证结果，产出结构化置信度与解释输出 | Library/Service | UAI-FR-CONF-001~003 |
| UAI-BD-ARC-011 | Human-in-the-loop Correction Service | 接收人工修正，关联原始判断/修正结果/验证分数，写入 Experience Graph | Service | UAI-FR-HIL-001~005 |
| UAI-BD-ARC-012 | Learning Loop / Pattern Mining Worker | 离线/异步从 Experience Graph 挖掘 Pattern/Rule，回写 Pattern Graph | Worker（异步批处理） | UAI-FR-LEARN-001~003, UAI-FR-GRAPH-003 |
| UAI-BD-ARC-013 | API Gateway / CLI | 对外暴露资产提交/结果查询/修正提交接口；CLI 为 MVP 主要交互形态 | Service + CLI | UAI-API-001~004 |

### 4.3 配置构成设计方针（UAI-BD-ARC-014）

MVP 阶段（Local-first，对应 UAI-NFR-DEPLOY-001）：模块 1-4, 6, 8, 10-11, 13 以单一本地进程（Library 集合）形式运行；模块 5（Retrieval）、7（LLM Adapter）、9（Physics）作为可插拔外部依赖，通过抽象接口调用（本地或远程均可）；模块 12（Learning Loop）作为独立异步 Worker 进程，可离线运行。

V1+ 阶段：模块 5/7/9/12 可独立拆分为 Service/GPU Worker 部署单元，具体拆分粒度与通信协议留待详细设计阶段确定，遵循需求 UAI-NFR-DEPLOY-004（避免过早服务拆分）。

---
