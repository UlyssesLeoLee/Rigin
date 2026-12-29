


---

# 系统方式设计书 / 软件方式设计书

> **文档 ID**: `UAI-BD-001` &nbsp;|&nbsp; **版本**: v0.3  
> **文档状态**: 已合併至主干 (基本设计/详细设计阶段), 待承認  
> **作成日**: 2026-08-18

**适用 IPA 过程**: 系统方式设计过程 / 软件方式设计过程 (システム方式设计プロセス / ソフトウェア方式设计プロセス)  
**IPA 章节范围**: システム方式设计 4.3 / ソフトウェア方式设计 4.4  
**成果物类型**: 系统方式设计书 / 软件方式设计书 (システム方式设计书 / ソフトウェア方式设计书)

**本文档目的**: 基于要件定义书, 将系统要件转化为系统构成、模块划分、数据概念模型、外部接口契约、核心处理流程、非功能设计方针。

**适用读者**: 架构师、Rust/AI 工程师、Pipeline 工程师、评审委员会

---

## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更内容 | 作成者 |
|---|---|---|---|
| v0.3 | 2026-08-18 | v0.3: 第二轮三级文档交叉审核 (详见 UAI-DD-001 §13.0.2), 修正 §4.1 逻辑构成图与 §4.2 模块一览表编号不一致 | AI Research / Architecture (assisted) |

### 0.2 承認体系 (承認欄)

| 角色 | 姓名 | 承認状态 | 日期 |
|---|---|---|---|
| 需求负责人 / 架构负责人 | （待指定） | 未承認 | — |
| 技术负责人 | （待指定） | 未承認 | — |
| QA / 测试负责人 | （待指定） | 未承認 | — |
| 业务方代表 (AC 验收) | （待指定） | 未承認 | — |

> **注**: 本文档为 Draft 状态, 进入下一阶段前需由承認体系中的相应角色完成正式承認。

### 0.3 参照文档一覧 (参照文書一覧)

| 文档 ID | 文档名 | 关系 |
|---|---|---|
| `UAI-REQ-001` | 需求定义书 v0.3 | 上游依据 (FR/NFR 需求 ID) |
| --- | --- | --- |
| `UAI-DD-001` | 详细设计书 v0.3 | 下游文档, 13 个模块进一步展开 |
| `UAI-POC-001` | PoC 计划书 v0.1 | 下游关联 |
| `UAI-DEPLOY-001` | 部署方案书 v0.1 | 下游关联 |
| `UAI-MOCK-001` | Mock 项目设计书 v0.1 | 下游关联 |
| `UAI-UT-001` | 单元测试设计书 v0.1 | 下游关联 (§14 测试方针) |

### 0.5 适用范围与读者

**适用范围**: 基于要件定义书, 将系统要件转化为系统构成、模块划分、数据概念模型、外部接口契约、核心处理流程、非功能设计方针。

**适用读者**: 架构师、Rust/AI 工程师、Pipeline 工程师、评审委员会

---

## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更内容 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-18 | 初版发布 | AI Research / Architecture |
| v0.2 | 2026-08-18 | 三级文档交叉审核修订：(1) §17 追踪矩阵拆分 UAI-API-001~004 与 UAI-API-005（DCC 集成预留），避免过度声称本文档已设计 DCC 接口；(2) 澄清 UAI-BD-ARC-014 编号仅限部署配置设计方针，DCC 相关正式编号回填时须使用 UAI-BD-ARC-015 以避免冲突；(3) §6.1/§6.2 实体命名由 ValidationRecord 统一改为 ValidationReport，与详细设计书 §3.4/§4 字段级设计保持术语一致 | AI Research / Architecture |
| v0.3 | 2026-08-18 | 第二轮三级文档交叉审核（详见详细设计书 §13.0.2）：修正 §4.1 逻辑构成图与 §4.2 模块一览表的编号不一致——LLM Reasoning Adapter 独立编号为 [7]、Rig Compiler 改为 [8]、Physics Validation Coordinator 改为 [9]，并删除模块表中不存在的幻影模块「Universal Rig Graph Store」；§5.11 输出分级引用改指需求定义书附录 A.2 | AI Research / Architecture |

### 0.2 承认体系（Approval Matrix）

| 角色 | 姓名 | 承认状态 | 日期 |
|---|---|---|---|
| 需求负责人（Requirements Owner） | （待指定） | 未承认 | — |
| 技术负责人（Technical Lead） | （待指定） | 未承认 | — |
| AI 研究负责人 | （待指定） | 未承认 | — |

### 0.3 参照文档一览

| 文档 ID | 文档名 | 关系 |
|---|---|---|
| UAI-REQ-001 | 《Universal Articulation Intelligence 需求定义书》v0.3 | 上游依据 |
| UAI-BD-001 | 本文档 | 自身 |
| （未定） | 《Universal Articulation Intelligence 详细设计书》 | 下游文档，本文档进入下一阶段的输入 |

### 0.4 用語集位置 (用語集)

本文档专有术语定义于本文档用语表小节; UAI 项目跨文档通用术语见 `UAI-REQ-001 §5 用语定义` (要件定义书)。

### 0.5 适用范围与读者

面向：架构师、Rust/AI 工程师、Pipeline 工程师、评审委员会。本文档描述系统的外部设计（模块划分、接口、数据概念模型、处理流程），不描述内部类结构、算法实现细节或数据库物理设计，这些内容留待详细设计阶段。

---

## 1. 文档目的

本文档基于 `UAI-REQ-001` 需求定义书，将需求转化为系统的基本设计（外部设计），确定：系统整体构成、子系统/模块划分与职责边界、数据概念模型（非物理表设计）、外部接口规格（API/CLI 契约层面，非实现）、核心处理流程、非功能设计方针。目的是为详细设计与 PoC 实现提供可执行、可评审、可追踪的设计基线。

## 2. 基本设计范围与非目标

**范围内**：逻辑系统构成、模块划分与职责、模块间数据流、Structural DSL 的语法层设计方针（非 Parser 实现）、图/向量知识库的概念模型（Instance/Experience/Pattern 三层的实体与关系设计）、核心处理流程（拆分/检索/推理/验证/学习闭环）的时序设计、外部接口的请求/响应契约（Schema 层面）、非功能设计方针（性能/可扩展/部署/可观测性的设计对策）。

**范围外（非目标）**：具体编程语言级类/结构体设计、具体第三方库版本选型（仅给出能力方向，与需求文档一致）、数据库物理表 DDL、UI 视觉设计、具体算法伪代码之外的实现细节、部署脚本/IaC 配置。

---

## 3. 系统概要

UAI 系统接收三维资产（MVP：Static Mesh）与可选运动证据，经由 Rust 核心运行时执行几何/拓扑特征抽取、层级化结构拆分、图/向量联合检索、LLM 结构推理（经 Structural DSL 中介）、物理验证闭环，最终产出 Universal Rig Graph 及其派生表示（Skeleton/Skinning/Constraints），并将处理过程与人工修正结果沉淀至三层知识图谱，形成自学习闭环。

---

## 4. 系统构成设计（UAI-BD-ARC-*）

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

## 5. 机能设计（UAI-BD-FUNC-*）

对每个核心处理阶段给出：输入、处理概要、输出、异常处理方针。（详细算法留待详细设计阶段）

### 5.1 UAI-BD-FUNC-001 几何特征抽取

- 输入：Ingestion 后的内部统一网格表示
- 处理概要：并行计算曲率/厚度/体积/伸长度/对称性/空间关系/测地距离/中轴结构，产出 GeometryEvidence 记录
- 输出：GeometryEvidence（关联至 Region ID）
- 异常处理：退化网格（非流形/孤立顶点）须被 Ingestion 阶段提前拦截（UAI-BD-FUNC-013）；若局部特征计算失败，标记该 Region 特征缺失，不阻断整体流程（对应 UAI-ERR-002）
- 对应需求：UAI-FR-GEO-001~006

### 5.2 UAI-BD-FUNC-002 拓扑特征抽取

- 输入：内部统一网格表示
- 处理概要：计算连通性/组件/边界/缝合线/分支/环路/瓶颈/区域邻接，产出 TopologyEvidence 与 Region Adjacency Graph
- 输出：TopologyEvidence、Region Adjacency Graph
- 设计约束：瓶颈检测结果须以"证据强度分数"形式输出，不得直接输出布尔型"是否为关节"结论（对应 UAI-FR-TOP-006 的设计落地）
- 对应需求：UAI-FR-TOP-001~006

### 5.3 UAI-BD-FUNC-003 层级化结构拆分

- 输入：GeometryEvidence、TopologyEvidence、Region Adjacency Graph
- 处理概要：自顶向下递归应用 Structural Grammar 规则集（Bottleneck/Motion Independence/Deformation Continuity/Symmetry/Repetition/Chain/Hub/Physics Override Rule），对每个 Region 输出"继续拆分 / 终止"判定及触发规则引用
- 输出：Structural Part Graph（层级树 + 每层判定依据）
- 对应需求：UAI-FR-DEC-001~004、UAI-FR-GRAM-001~003

### 5.4 UAI-BD-FUNC-004 向量+图联合检索

- 输入：Structural Part Graph 中各 Region 的特征向量（Geometry/Topology Vector，MVP 子集）
- 处理概要：先执行向量近似最近邻检索获得候选相似历史 Region 集合，再对候选集合执行 Graph Matching（比对 Instance Graph 关系模式），输出结构化 Similar Pattern 候选列表
- 输出：Similar Pattern 候选（含相似度分数、来源 Instance/Pattern 引用）
- 对应需求：UAI-FR-VEC-001~004、UAI-FR-GRAPH-001~003

### 5.5 UAI-BD-FUNC-005 LLM 结构假设生成

- 输入：Structural Evidence（Geometry+Topology+可选 Motion/Physics 摘要）+ Similar Pattern 候选
- 处理概要：调用 LLM Reasoning Adapter，输入结构化证据摘要（非原始几何），输出至少一个主假设与一个备选假设，每个假设以 Structural DSL 表达，附带触发规则/证据引用
- 输出：DSL 假设列表（主 + 备选），每项含 Confidence（初步，未经物理验证）
- 异常处理：LLM 调用失败或返回不可解析 DSL 时，须触发降级路径（如回退至纯规则驱动假设），不得让整体流程失败
- 对应需求：UAI-FR-AI-001~006、UAI-FR-DSL-001~002

### 5.6 UAI-BD-FUNC-006 DSL 编译

- 输入：DSL 假设
- 处理概要：确定性编译为 Structural Graph / Articulation Graph / Rig Graph（Universal Rig Graph 子集）/ Skeleton / Constraints / Skinning Regions
- 输出：编译后的 Rig Hypothesis（结构化，非 DSL 文本）
- 异常处理：DSL 语法/语义非法时拒绝编译并返回结构化错误（阶段+原因），不得静默产出不完整 Rig
- 对应需求：UAI-FR-DSL-003、UAI-FR-RIG-001~003

### 5.7 UAI-BD-FUNC-007 物理验证

- 输入：Rig Hypothesis（一个或多个）
- 处理概要：对每个假设执行 Motion Probe，驱动物理仿真，检测 Penetration/Stretching/Volume Loss/Joint Instability/Constraint Violation（MVP 三项：Penetration/Stretching/Joint Instability，见需求 §39）
- 输出：Validation Report（每假设一份，含通过/失败项与量化分数）
- 处理：验证结果反馈至假设排序（重排序或触发修正建议）
- 对应需求：UAI-FR-PHY-001~009

### 5.8 UAI-BD-FUNC-008 置信度与解释汇总

- 输入：Rig Hypothesis 列表 + Validation Report + Similar Pattern 引用
- 处理概要：综合规则触发证据、检索相似度、物理验证结果，计算最终 Confidence，生成正/负证据说明与备选假设摘要
- 输出：Confidence Data（对应需求结构：Confidence/Evidence/Alternative/Reason/Validation Result）
- 对应需求：UAI-FR-CONF-001~003

### 5.9 UAI-BD-FUNC-009 人工修正录入

- 输入：Artist 提交的修正（针对特定 Joint Candidate / Region）
- 处理概要：记录原始 AI 判断快照、修正结果、修正原因（可选结构化标签+自由文本）、当前 Physics Score，标记 Final Accepted Result
- 输出：Correction Record（写入 Experience Graph）
- 对应需求：UAI-FR-HIL-001~005

### 5.10 UAI-BD-FUNC-010 经验回写与规律挖掘

- 输入：Experience Graph 中新增的处理记录（含成功/失败/人工修正）
- 处理概要：异步批处理任务定期（或触发式）扫描新增记录，聚合相似证据模式，更新或新增 Pattern/Rule（含 Confidence/Support/Evidence/Counterexample/Version）
- 输出：Pattern Graph 更新
- 对应需求：UAI-FR-LEARN-001~003、UAI-FR-GRAPH-003、UAI-FR-GRAPH-005

### 5.11 UAI-BD-FUNC-011 Rig 结果导出

- 输入：最终确认（或高置信度未修正）的 Rig Hypothesis
- 处理概要：将 Universal Rig Graph 导出为 Skeleton（含 Joint/Axis/DOF/Range of Motion，MVP 子集）
- 输出：导出结果（对应需求定义书 附录 A.2 输出范围分级）
- 对应需求：UAI-FR-RIG-003~006

### 5.12 UAI-BD-FUNC-012 API/CLI 请求处理

- 输入：外部请求（资产提交/结果查询/修正提交）
- 处理概要：请求校验 → 路由至对应内部服务 → 结构化响应
- 输出：API/CLI 响应（见 §7 接口设计）
- 对应需求：UAI-API-001~005

### 5.13 UAI-BD-FUNC-013 输入校验（Ingestion）

- 输入：原始资产文件
- 处理概要：格式校验、非流形/退化几何检测、大小限制校验
- 输出：内部统一表示 或 结构化拒绝原因
- 对应需求：UAI-NFR-SEC-001、UAI-ERR-001

---

## 6. 数据设计（概念模型，UAI-BD-DATA-*）

> 本节仅定义概念实体与关系（Conceptual/Logical Data Model），不涉及具体数据库物理表结构、字段类型、索引设计（留待详细设计阶段）。

### 6.1 核心概念实体

| 实体 | 说明 | 所属知识层（对应需求） |
|---|---|---|
| Asset | 一个被处理的三维资产（含类型、来源、处理状态） | Instance Graph |
| Region | 结构拆分产生的一个区域节点（含层级关系） | Instance Graph |
| GeometryEvidence / TopologyEvidence | 与 Region 关联的特征证据记录 | Instance Graph（引用，非存储原始几何） |
| RelationEdge | Region 间关系（CONNECTS/PART_OF/SYMMETRIC_WITH/MOVES_RELATIVE_TO/ATTACHED_VIA） | Instance Graph |
| ArticulationHypothesis | 一个结构假设（含 DSL 引用、Confidence、触发规则引用） | Instance Graph（当前资产内） |
| ValidationReport | 一次物理验证结果 | Experience Graph |
| CorrectionRecord | 一次人工修正记录 | Experience Graph |
| Pattern / Rule | 抽象结构规律（含 Confidence/Support/Evidence/Counterexample/Version） | Pattern / Rule Graph |
| ProcessingRun | 一次完整处理流程的执行记录（用于可追溯性，对应 UAI-NFR-OBS-002） | Experience Graph |

### 6.2 核心关系设计（概念级 ER，非物理表）

```
Asset 1—* Region
Region *—* Region        : RelationEdge（CONNECTS/PART_OF/SYMMETRIC_WITH/MOVES_RELATIVE_TO/ATTACHED_VIA）
Region 1—* ArticulationHypothesis
ArticulationHypothesis 1—* ValidationReport
ArticulationHypothesis 0..1—* CorrectionRecord
ProcessingRun 1—* ArticulationHypothesis   （用于追溯一次运行产出的全部假设）
Pattern *—* ArticulationHypothesis         : 引用关系（该假设由哪些历史 Pattern 支持）
Pattern 1—* Evidence/Counterexample（内嵌属性，非独立强实体，视存储实现而定）
```

### 6.3 数据职责边界设计（落实需求 UAI-FR-GRAPH-004）

- 原始 Mesh 顶点/面数据：存储于文件系统或专用几何存储，图数据库仅保存**引用（Reference/Pointer）**，不存储原始几何。
- 向量数据（GeometryVector/TopologyVector/MotionVector/PhysicsVector/SemanticVector）：存储于 Vector Store，图节点仅保存向量 ID 引用。
- 图数据库承载：Region 层级/关系、Hypothesis、Validation/Correction 记录、Pattern/Rule。

### 6.4 数据版本化设计方针（对应 UAI-DATA-003）

Instance/Experience/Pattern 三层 Schema 均须携带 `schema_version` 字段；Pattern/Rule 实体须携带独立 `pattern_version`，允许同一逻辑规律的多个版本并存并被追溯比较。

---

## 7. 外部接口设计（UAI-BD-IF-*）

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

## 8. 处理流程设计（UAI-BD-FLOW-*）

### 8.1 主处理时序（UAI-BD-FLOW-001，对应需求 Journey A/B、UC-01~UC-03）

```
Client → [13 API/CLI] → [1 Ingestion]
  → [2 Geometry] ∥ [3 Topology]（并行）
  → [4 Structural Decomposition]（消费 2/3 输出，循环至每个 Region 判定终止）
  → [5 Retrieval Coordinator]（Vector → Graph Matching）
  → [6 DSL Layer] ⇄ [7 LLM Adapter]（生成多假设 DSL）
  → [8 Rig Compiler]（DSL → Rig Hypothesis，确定性）
  → [9 Physics Validation]（对每个 Hypothesis 独立验证，可并行）
  → [10 Confidence & Explanation]（汇总排序）
  → 返回结果给 Client（经 [13]）
  → （可选）[11 Human Correction] → 写入 Experience Graph
  → （异步）[12 Learning Loop] 定期消费 Experience Graph → 更新 Pattern Graph
```

### 8.2 失败/降级路径设计（对应 UAI-ERR-001~003）

- Ingestion 校验失败 → 立即返回结构化拒绝原因，不进入后续阶段。
- 单 Region 特征计算失败 → 标记该 Region 为 `evidence_incomplete`，不阻断其余 Region 处理（UAI-ERR-002）。
- LLM 调用失败/超时 → 触发规则驱动降级假设生成（不依赖 LLM 的最小可用路径），并在 Confidence 输出中标注"降级模式"。
- 物理验证引擎不可用 → 假设仍可返回，但 Validation Report 标记为 `validation_skipped`，Confidence 计算须相应降权，不得虚报高置信度。
- 所有失败/降级须记录至 `ProcessingRun` 的执行日志，满足 UAI-NFR-OBS-002 可追溯性要求。

---

## 9. 非功能设计（UAI-BD-NFR-*）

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

## 10. Rust 技术约束落实设计（UAI-BD-RUST-*）

- UAI-BD-RUST-001：模块 1-4, 6, 8, 10, 11, 13 须以 Rust 实现（对应 UAI-NFR-RUST-001）。
- UAI-BD-RUST-002：模块 7（LLM Reasoning Adapter）若需引入 Python（如调用特定研究模型的官方 Python 实现），须以独立进程/子服务形式存在，与 Rust Core 之间仅通过 §7.5 定义的抽象接口契约（结构化数据，非共享内存对象）通信，符合 UAI-NFR-RUST-003。
- UAI-BD-RUST-003：模块 9（Physics Validation Coordinator）中，Rust 侧负责协调与结果解析，具体物理仿真内核可为外部引擎（Rust 或非 Rust 均可，通过抽象接口调用），不违反 Rust Core 原则（物理引擎内核本身在系统边界外，见需求 §12）。
- UAI-BD-RUST-004：本阶段不锁定具体 crate（如是否用 petgraph/nalgebra 等），仅确认能力方向：异步运行时能力、Web 服务能力、序列化能力、数据并行能力、数学/几何计算能力、图结构能力、GPU 抽象能力、FFI 能力（对应 UAI-NFR-RUST-002）。

---

## 11. Structural DSL 语法设计方针（UAI-BD-DSL-*，对应 UAI-FR-DSL-001~002）

> 仅给出语法层设计方向，不给出 Parser/Compiler 实现代码。

- UAI-BD-DSL-001：DSL 顶层结构为 `STRUCTURE <name> { PART ... }` 嵌套形式，PART 可嵌套 SEGMENT/JOINT 子元素。
- UAI-BD-DSL-002：PART 须支持 `role` 属性（如 `hub`、`appendage`），用于承载 Structural Grammar 中 Hub Rule 等规则的语义。
- UAI-BD-DSL-003：JOINT 元素须支持类型标注（如 `rotational`），作为 Rig Compiler 映射至 Universal Rig Graph 关节原语（Hinge/Ball Joint 等）的依据。
- UAI-BD-DSL-004：DSL 文本须可无损映射回其触发的 Structural Grammar 规则引用，保证 UAI-FR-GRAM-002（可解释性）在编译后依然可追溯。

---

## 12. 错误处理设计（UAI-BD-ERR-*，对应 §36）

| 设计 ID | 错误类别 | 设计对策 |
|---|---|---|
| UAI-BD-ERR-001 | 输入错误 | Ingestion 阶段统一拦截，返回结构化错误码 + 原因，不进入处理管线 |
| UAI-BD-ERR-002 | 内部处理失败（单元级） | 单 Region/单假设失败须被隔离，不影响其余单元；`ProcessingRun` 整体状态标记为"部分完成"而非整体失败 |
| UAI-BD-ERR-003 | 验证未通过 | 视为正常业务结果（非系统错误），通过 Validation Report 正常返回，驱动假设降权/重排序 |

---

## 13. 移行方针（Migration，对应共通フレーム惯例，本项目为新建系统）

本系统为新建（Green-field）项目，不涉及既有系统数据迁移。若未来对接既有 Rig 资产库（如导入 Existing Skeleton/Animation，对应需求输入分级 V1），须在对应版本单独制定数据迁移设计，本阶段不展开。

## 14. 测试方针（结合レベル，Integration-level，UAI-BD-TEST-*）

- UAI-BD-TEST-001：模块 2/3（Geometry/Topology）须有独立于 Structural Decomposition 的单元级验证入口，满足需求 §15 验收标准"可独立测试"要求。
- UAI-BD-TEST-002：须构造"高 Bottleneck 但非关节"反例资产集合，作为模块 4 与模块 6 集成测试的回归用例（对应需求 UAI-FR-TOP-006、AC-02）。
- UAI-BD-TEST-003：端到端集成测试须覆盖 §8.1 全链路（Static Mesh 输入 → 最终 Rig 输出），作为 MVP 验收（对应需求 AC-08）的技术验证载体。
- UAI-BD-TEST-004：LLM/Physics/Vector/Graph 四类外部依赖须可替换为测试替身（Test Double/Mock），保证核心链路可在无外部服务条件下进行确定性回归测试。

具体测试用例设计、覆盖率目标留待详细设计/测试设计阶段。

---

## 15. 风险与设计层应对（UAI-BD-RISK-*，承接需求 §41）

| 设计 ID | 承接风险 | 设计层应对 |
|---|---|---|
| UAI-BD-RISK-001 | R-01（LLM 不可靠） | §5.5 降级路径设计 + §8.2 失败路径设计，确保 LLM 故障不阻断整体流程且不虚报置信度 |
| UAI-BD-RISK-002 | R-02（Bottleneck 误判为 Joint） | §5.2 设计约束（瓶颈仅输出证据强度，非布尔结论）+ §14 反例回归测试 |
| UAI-BD-RISK-003 | R-03（图数据库职责蔓延） | §6.3 数据职责边界设计，原始几何/向量数据不进入图存储 |
| UAI-BD-RISK-004 | R-04（Python 侵入核心） | §10 Rust 技术约束落实设计，明确 Python 仅存在于模块 7 的独立进程边界 |
| UAI-BD-RISK-005 | R-06（物理验证成本高） | §8.2 验证不可用时的降级路径 + MVP 阶段仅验证三项（对应需求 §39） |

---

## 16. 用语表

沿用需求定义书 `UAI-REQ-001` §5 术语定义；本文档新增以下设计层术语：

| 术语 | 定义 |
|---|---|
| ProcessingRun | 一次完整的资产处理流程执行实例，是可追溯性设计的核心锚点 |
| Test Double | 测试替身，用于在无外部依赖条件下进行确定性回归测试 |
| 降级模式（Degraded Mode） | 当外部依赖（LLM/Physics）不可用时，系统切换至规则驱动或标记结果为部分可信的运行模式 |

---

## 17. 需求-设计追踪矩阵（Requirement-to-Design Traceability Matrix）

| 需求 ID（UAI-REQ-001） | 对应设计 ID（本文档） |
|---|---|
| UAI-FR-GEO-001~006 | UAI-BD-ARC-002, UAI-BD-FUNC-001 |
| UAI-FR-TOP-001~006 | UAI-BD-ARC-003, UAI-BD-FUNC-002 |
| UAI-FR-DEC-001~004, UAI-FR-GRAM-001~003 | UAI-BD-ARC-004, UAI-BD-FUNC-003 |
| UAI-FR-DSL-001~004 | UAI-BD-ARC-006, UAI-BD-ARC-008, UAI-BD-DSL-001~004, UAI-BD-FUNC-006 |
| UAI-FR-GRAPH-001~005 | UAI-BD-ARC-005, UAI-BD-DATA-001~004, UAI-BD-FUNC-004, UAI-BD-FUNC-010 |
| UAI-FR-VEC-001~004 | UAI-BD-ARC-005, UAI-BD-FUNC-004, UAI-BD-IF-005 |
| UAI-FR-AI-001~006 | UAI-BD-ARC-007, UAI-BD-FUNC-005, UAI-BD-IF-005 |
| UAI-FR-PHY-001~009 | UAI-BD-ARC-009, UAI-BD-FUNC-007, UAI-BD-IF-005 |
| UAI-FR-RIG-001~006 | UAI-BD-ARC-008, UAI-BD-FUNC-006, UAI-BD-FUNC-011 |
| UAI-FR-CONF-001~003 | UAI-BD-ARC-010, UAI-BD-FUNC-008 |
| UAI-FR-HIL-001~005 | UAI-BD-ARC-011, UAI-BD-FUNC-009 |
| UAI-FR-LEARN-001~003 | UAI-BD-ARC-012, UAI-BD-FUNC-010 |
| UAI-NFR-GEN-001~003, UAI-NFR-RUST-001~003 | UAI-BD-RUST-001~004 |
| UAI-NFR-EXT-001 | UAI-BD-NFR-004, UAI-BD-IF-005 |
| UAI-NFR-DEPLOY-001~004 | UAI-BD-ARC-014, UAI-BD-NFR-005~006 |
| UAI-NFR-PERF-001~005 | UAI-BD-NFR-001~003 |
| UAI-NFR-SEC-001~003 | UAI-BD-FUNC-013, UAI-BD-NFR-007~008 |
| UAI-NFR-OBS-001~003 | UAI-BD-NFR-009~010 |
| UAI-DATA-001~004 | UAI-BD-DATA-001~004 |
| UAI-API-001~004 | UAI-BD-IF-001~004 |
| UAI-API-005（DCC 集成接口预留） | 本文档未设计具体接口（仅需求侧预留），后续 DCC 通用集成设计见 `UAI-DD-001` §11.5，正式编号回填留待需求/基本设计下一版本（见该文档 Open Issue OI-06） |
| UAI-ERR-001~003 | UAI-BD-ERR-001~003, §8.2 |
| R-01~R-09 | UAI-BD-RISK-001~005（覆盖主要研究/架构风险；R-05/R-07/R-08/R-09 的设计层应对分别体现于 §2 范围控制、§14 测试方针、§5.3 规则可追溯设计、§5.9~5.10） |

---

## §17.1 実装状態列（2026-10-24 追記 / 2026-12-03 第 7 轮回填）

> 📌 **追記の理由**：§17 の表は「需求 → 設計」までで終わり、**設計 → コード**の区間に対応する
> 実装状態列が存在しなかった（对抗審查の A-05 / A-08）。本節は §17 を**補強**するものであり、
> §17 の既存行を改変しない。

**出典**：`SRC-RIGIN-LOCAL` @ `8770b4f80585bc226c81922f4d273865435155c6`（`main`）
＝ 本轮「主自动绑定流水线实装」提交（`feat(uai-core): 主自动绑定流水线端到端实装（第 7 轮对抗审查闭环）`）
**判定語**：`Implemented` / `Partial` / `Designed` / `Inferred` / `Absent` / `Unknown`
**根拠の種類**：`SourceCode`（`path:line` 付き）/ `TestTrace`（`cargo test` 実測）

| 設計 ID | 名称 | 実装状態 | 根拠（`path:line` / 実測） |
|---|---|---|---|
| UAI-BD-FUNC-001 | 幾何特徴抽取 | **`Implemented`** | `uai-core/src/topology.rs:176` `build_topology_graph` ＋ `uai-core/src/evidence.rs:82` `aggregate_overall`。CASE-011~016 有 UT（含**顶点量化 floor 语义**的回归防线） |
| UAI-BD-FUNC-002 | 位相特徴抽出 | **`Implemented`** | `uai-core/src/topology.rs`（`build_nodes` / `build_edges` / `build_adjacency` / `assign_node_attributes`）＋ `uai-core/src/joint.rs`；**第 12 輪 B-27（MOD-003 段）追加** `uai-core/src/topology_features.rs`：`ConnectivityAnalyzer` / `BoundarySeamDetector` / `BranchLoopDetector` / `BottleneckScorer` / `RegionAdjacencyBuilder` 五組件 ＋ `extract_topology`（`UAI-DD-MOD-003` 処理契約）。**CASE-021~030 全部有実断言**（夹具 `tests/fixtures/edge_cases/*.obj` 8 個，生成器 `scripts/gen_edge_case_fixtures.py` 可逐字节重现；**第 32 轮（2026-12-24）追加** PowerShell 等价实现 `scripts/gen_edge_case_fixtures.ps1` —— 本机无 Python ⇒ `.py` 不可复跑，改由 `.ps1` 承担，**生成端 LF 归一后与已入库 blob 的 Git blob OID 8/8 逐字节一致**，并由 CI `fixture-drift` job 把「夹具损坏/丢失」变成红灯；见审计 §7.33）；`TopologyEvidence` **不含** `is_joint` / `joint_type`（`UAI-FR-TOP-006` 強約束，由穷举结构体字面量 ＋ 序列化键集合**完全相等**断言双重锁定）。変異 M-TOP-1~8 **8/8 有牙齿**（累計 10 RED）。**第 13 輪（MOD-008 段）追加** `uai-core/src/rig_compiler.rs`：四段式編譯鏈（`DslToStructuralGraphCompiler` → `StructuralToArticulationCompiler` → `ArticulationToRigCompiler`）＋ `SkeletonExporter` / `SkinningRegionEstimator` / `ConstraintExporter`；**CASE-071~079 全部有実断言**，変異 M-RC-1~11 **11/11 有牙齿**（累計 15 RED）。**第 14 輪（2026-12-18）追加**：CASE-080 golden snapshot **已閉環** —— `compile_snapshot` 以既有依賴 `serde_json` 產出 pretty JSON，與入庫基線 `tests/fixtures/golden/standard_human_arm.snapshot.json` **字節級比對**（＋ 字節確定性 ＋ 四段產物覆蓋，共 3 条断言）；変異 M-GOLD-1~3 **3/3 有牙齿**（累計 5 RED，見 §17.1.2 第八組）⇒ **B-25 已关闭**。**更正（2026-12-19 第 19 輪）**：本行原記「**未閉環**：CASE-080 golden snapshot（需 `insta`，未授權）⇒ B-25」與事實不符 —— `Cargo.toml:47` 早已聲明 `insta`，`uai-core/Cargo.toml:35` 與 `uai-tests/Cargo.toml:22` 已列為 dev-dependency，只是全倉 `.rs` 0 處使用；該前提已於第 14 輪更正（審計 §7.15），本行**遲至本輪才同步** |
| UAI-BD-FUNC-003 | 階層的構造分割 | **`Implemented`** | `uai-core/src/partition.rs:361` `partition_graph`。CASE-031~040（加权求和 ＋ **严格**阈值 ＋ 层级不变量）＋ proptest 属性 2 条 |
| UAI-BD-FUNC-004 | ベクトル＋グラフ検索 | **`Implemented`** | `uai-core/src/retrieval.rs:86` `retrieve`。CASE-046~050（Vector **先于** Graph、Graph 调用次数 ≤ Vector 候选数） |
| UAI-BD-FUNC-005 | LLM 構造仮説生成 | **`Implemented`** | `uai-core/src/hypothesis.rs:104` `generate` ＋ `:175` `compose_prompt`。CASE-061~068（固定 key / 无凭据 / 降级不失败 / 主备选 ≥ 2） |
| UAI-BD-FUNC-006 | DSL コンパイル | **`Implemented`** | `uai-core/src/dsl.rs:1435` `parse_dsl` / `:1443` `compile_dsl` ＋ `DslValidator` / `DslSerializer`。CASE-051~060（语法 `6001` / 语义 `6002` **分码**）。**第 13 輪追加** `uai-core/src/rig_compiler.rs`：`compile_rig` / `compile_dsl_text` 四段式（`UAI-DD-MOD-008` §2.8），任一子段失敗返回 `CompileError{stage, reason, dsl_fragment_ref}` 且**不产出部分 Rig**（CASE-075）；新增錯誤碼 `UAI-E-6010` |
| UAI-BD-FUNC-007 | 物理検証 | **`Implemented`** | `uai-core/src/validation.rs:95` `generate_motion_probes` / `:137` `validate`。CASE-081~086（`validation_skipped` ＋ `overall_pass = None`） |
| UAI-BD-FUNC-008 | 信頼度と説明の集約 | **`Implemented`** | `uai-core/src/confidence.rs:109` `calculate_confidence` / `:215` `compose_explanation`。CASE-091~100（加权 / 降级降权 0.5x / 正负证据分离 / 空假设 ⇒ 置信度 0 且无正向证据） |
| UAI-BD-FUNC-009 | 手動修正入力 | **`Implemented`** | `uai-core/src/experience.rs:498` `add_correction`。CASE-101~110（`user_id` 脱敏 / 多次修正不覆盖 / `UAI-E-7001`） |
| UAI-BD-FUNC-010 | 経験の書き戻し・規則発掘 | **`Implemented`** | `uai-core/src/experience.rs:562` `scan` ＋ 规律挖掘。CASE-111~120（MIN_SUPPORT 门槛 / `pattern_version` 递增 ＋ 历史保留 / 反例保留） |
| UAI-BD-FUNC-011 | Rig 結果出力 | **`Implemented`** | `uai-core/src/rig.rs:173` `export_skeleton` ＋ `uai-core/src/pipeline.rs:403` `skeleton_content_hash`（内容寻址）。CASE-071~079。**第 13 輪**：`uai-core/src/rig_compiler.rs` の `SkeletonExporter` / `ConstraintExporter` / `SkinningRegionEstimator` で CASE-074 / 077 / 078 / 079 を実断言化（変異 M-RC-1~11 **11/11 有牙齿**） |
| UAI-BD-FUNC-012 | API／CLI 要求処理 | **`Partial`** | **已实装**：`uai-cli/src/main.rs:202` `ApiResponse`（三段式 `{status,data,error}`）＋ `:222` `ApiResponse::error` ＋ `:237` `to_api_error` ＋ `:251` `error_response`；子命令 `parse` / `validate` / `rig` / `export` ＋ `submit`（`:328`）/ `status`（`:334`）/ `correct`（`:339`）/ `batch-submit`（`:362`）。**CASE-127 满足**（成功/错误两分支 `data`·`error` 互斥；错误带 `code`/`message`/`stage`/`field`），端到端回归 `uai-cli/tests/cli_integration.rs`（**10 条**）＋ `uai-cli/tests/api_cli_integration.rs`（12 条）＋ `main.rs` 单元（8 条）。**CASE-129 已满足**（第 9 轮 B-23：缺失文件返回 `UAI-E-4001` 友好提示、非 panic / 非栈）。**CASE-125 已满足**（第 10 轮 B-24：`--format fbx` 缺省产出本地文件 `skeleton.fbx`，含 Universal Rig 子集；写出器 `uai-core/src/fbx.rs`，变异 M-FBX-1~6 **6/6 有牙齿**）。**未验证**：`UAI-IT-CASE-068` 的「可被 Maya / Blender 读取」**未实测**（本环境无 DCC 工具）⇒ 登记 **B-29**；判定维持 `Partial`（未满足 0 条 / 未验证 1 条）。**2026-12-10 由 `Implemented` 降级**：原判定把 2 条未满足的 CASE 列为依据 |
| UAI-BD-FUNC-013 | 入力検証（Ingestion） | **`Implemented`** | `uai-core/src/mesh.rs:110` `from_file` / `:312` `validate` / `:355` `parse` |
| UAI-BD-ERR-001〜003 | 統一エラー型 | **`Implemented`** | `uai-core/src/error.rs:51` `UaiError`（**27 变体 / 27 错误码** 1:1）＋ `ErrorCategory` 8 分类（第 11 輪 B-22：`5001` / `5021` 增为变体，`ErrorCategory::Config` 由死枚举值转为有变体；`From<MockConfigError> for UaiError` 落在 `uai-mock-providers`，孤儿规则。**第 13 輪 MOD-008**：`6010 RigCompileFailed` 增为变体，经 `From<CompileError> for UaiError` 汇入）。**逐码状态见** `docs/03-detailed-design/UAI-Error-Code-Catalog.md` §6.9（目录全集 **51** 码 ＝ **27** 实装 ＋ 24 未实装 ＋ 0 基础设施层） |
| UAI-API-001〜005 | API 設計 | `Unknown` | `http` 出現 0 件。設計文書のみ。**2026-12-20 第 23 輪 HEAD 対照注記（判定値は不改写）**：MVP 実装は `UAI-API-001〜004` の **4 変体** —— `uai-core/src/api.rs:346-369` `ApiId` ＋ `:397-408` `ROUTE_TABLE` の 1:1 写像。`UAI-API-005` は需求側で **COULD / Research-V1+**（DCC 予約枠）と明記され **MVP 範囲外** ⇒ **意図的に未実装**として逸脱登記（B-32 ⑥）。本行の判定値 `Unknown` は B-36 の口径問題（需求 ID を鍵にしている）に属し、本輪は**不改写** |
| UAI-DATA-001〜004 | データモデル | `Unknown` | DB 系依存・schema・マイグレーション不在 |

**集計**（本表 **16 行**の範囲）：`Implemented` **13** / `Partial` **1** / `Designed` 0 / `Absent` 0 / `Unknown` 2

> 📌 **口径の注意**：本表の 16 行は「機能 13 ＋ 統一エラー型 1 ＋ API 1 ＋ データモデル 1」。機能 13 件のうち **FUNC-012 は `Partial`**（CASE-129 は第 9 輪 B-23、CASE-125 は第 10 輪 B-24 で満足；残るは `UAI-IT-CASE-068` の外部 DCC 可読性**未検証** / B-29）⇒ `Implemented` 13 行は「機能 12 ＋ 統一エラー型 1」。
> 一方 `docs/14-gemarc-5d-atlas-v10.0/00-source/0D-Existence-Assessment.md` の
> `Implemented = 2` は**機能 13 件の範圍**で数えた値であり、双方の母集団が違う。
> **矛盾ではないが、比較する際は母集団を必ず確認すること。**

#### 17.1.0 覆盖範囲と缺口（2026-12-19 第 19 輪 取証）

> 📌 本節は**自称「16 行の範囲」**であり、**全設計 ID を覆うとは主張していない**（集計行も「本表 16 行の範囲」と明記）。
> 第 19 輪は §17 主表と本節を**機械的に突き合わせ**、以下 3 件の缺口を実測した。**旧行は不溯及改写せず、缺口として登記する。**

| 項目 | 実測 |
|---|---|
| §17 主表に現れる設計 ID 家族 | **9 家族**：`ARC`（ARC-002/003/004/005/006/007/008/009/010/011/012/014）／`FUNC`（001/002/003/004/005/006/007/008/009/010/011/013）／`IF`（IF-001~004 ＋ IF-005）／`NFR`（NFR-001~003/004/005~006/007~008/009~010）／`DATA`（001~004）／`DSL`（001~004）／`RUST`（001~004）／`RISK`（001~005）／`ERR`（001~003） |
| §17.1 が覆う家族 | **4 家族**：`FUNC`（001~013 の 13 行）／`ERR`（001〜003）／`DATA`（001〜004）／`API`（001〜005）＝ **16 行** |
| **未覆盖家族** | **6 家族**：`ARC` / `IF` / `NFR` / `RUST` / `RISK` / `DSL` —— いずれも実装状態行なし ⇒ **B-36** |
| **逆方向の缺口** | 本節に `UAI-BD-FUNC-012`（API／CLI 要求処理）の行があるが、**§17 主表に `UAI-BD-FUNC-012` の引用は存在しない**（実測：主表 23 数据行中 0 命中）⇒ §17.1.3「設計 ID の追加/削除は §17 の表と本節を同時に更新する」に**違反** ⇒ **B-36** |
| **鍵の口径不一致** | 本節の表頭は「設計 ID」だが、行 `UAI-API-001〜005` は**需求 ID**。かつ §17 主表は `UAI-API-005` について「本文档未设计具体接口（仅需求侧预留）」と明記 ⇒ 本節の当該行は**設計 ID を持たない需求**を鍵にしている ⇒ **B-36** |

> ⚠️ **判定**：`ARC` / `IF` / `NFR` / `RUST` / `RISK` / `DSL` の実装状態を**付けるべきかどうか**は
> 口径判断（架构・NFR・风险类设计 ID 是否需要代码级实现状态）であり、**機械的には決められない**。
> よって本輪は**缺口の登記にとどめ、判定語の付与はしない**（B-36 ＝ 待决策）。

### 17.1.1 テスト実測（TestTrace）

| 項目 | 実測 |
|---|---|
| コマンド | `cargo test --all-features --no-fail-fast` ＋ `cargo test --doc`（cargo/rustc 1.98.0） |
| 結果（**第 12 輪 2026-12-15 実測**） | **290 passed / 0 failed / 0 ignored**（`uai-core` **231** / `uai-mock-providers` **20** / `uai-cli` **30**（单元 8 ＋ api 集成 12 ＋ CLI 集成 10）/ `uai-tests` **8** / doctest 1） |
| 結果（**第 13 輪 2026-12-16 20:01 実測**） | **307 passed / 0 failed / 0 ignored**（`uai-core` **248** / `uai-mock-providers` **20** / `uai-cli` **30**（单元 8 ＋ api 集成 12 ＋ CLI 集成 10）/ `uai-tests` **8**（3 ＋ 5）/ doctest 1）。逐二进制归属由**已编译测试二进制的 `--list`** 直接读出，非推算 |
| 結果（**第 14 輪 2026-12-18 実測**） | **317 passed / 0 failed / 0 ignored**（`uai-core` **255** / `uai-mock-providers` **20** / `uai-cli` **33**（单元 8 ＋ api 集成 **15** ＋ CLI 集成 10）/ `uai-tests` **8**（3 ＋ 5）/ doctest 1）。逐二进制计数由**本次运行各测试二进制的 `running N tests` 行**直接读出，非推算；静态 `#[test]` **316** ＋ doctest **1** ＝ **317**，两者自洽 |
| `#[test]` 総数 / `#[ignore]` | 第 12 輪 **289** / **0** → 第 13 輪 **306** / **0** → 第 14 輪（本輪提交範囲）**309** / **0**（`rig_compiler.rs` 16 → **19**；`#[ignore]` 属性 0、源码内 3 处字面量均在文档注释中） |
| 第 12 輪 → 第 13 輪 増分 | **+17**（`rig_compiler.rs` 16 条：CASE-071~079 ＋ 确定性 ＋ 缺 refs 拒绝 ＋ 重复 `instance_id` 拒绝 ＋ 无关节拒绝 ＋ 反距离有效性；`error.rs` 1 条 `UAI-E-6010` UT） |
| 第 13 輪 → 第 14 輪 増分 | **+10**：本輪提交範囲 **+3**（`rig_compiler.rs` 16 → 19：CASE-080 golden 基线比对 ＋ 字节确定性 ＋ 四段产物覆盖）；**另 +7 属另一会话的在途改动**（`uai-core/src/pipeline.rs` ＋4 ＋ `uai-cli/tests/api_cli_integration.rs` ＋3），**不在本輪提交範囲内** |
| ⚠️ 静的计数と実行時计数の差（2026-12-18 実測） | 当前工作树静态 `#[test]` 为 **316**，比第 14 輪提交範囲的 **309** 多 **7** 条 —— 经逐文件统计与运行归属比对，全部属**另一会话的在途改动**（`pipeline.rs` ＋4 ＋ `api_cli_integration.rs` ＋3），**不在本輪提交範囲内**；本輪不替对方修，也不把它们计入本輪数字。运行总数 317 ＝ 静态 316 ＋ doctest 1，**`#[ignore]` 仍为 0** |
| 第 11 輪 → 第 12 輪 増分 | **+12**（`uai-core` 219 → 231 ＝ `topology_features.rs` 的 CASE-021~030 各 1 条 ＋ 未知节点区域 ＋ 确定性） |
| 意味 | `ignored` は **0 件** —— 旧 9 件の占位用例は本輪の実装で**実断言に置き換え済み**（空壳ではない） |
| 引用 | 対抗審查第 7 輪 §7.5 ＋ 第 8 輪 §7.9.4（`docs/14-gemarc-5d-atlas-v10.0/ADVERSARIAL_AUDIT.md`） |

> ⚠️ **2026-12-10 验收更正（§7.9.2 F-3 / F-4）**：第 7 輪は `uai-cli` に 3 件を計上していたが、
> 実測 `uai-cli` は当時 **0 件**（`main.rs` のみ・`#[test]` なし・`assert_cmd` なし）——
> その 3 件は `uai-tests/tests/integration_test.rs` の**跨 crate** テスト。
> 合計 218 自体は誤りではない（190＋19＋3＋5＋1）。誤っていたのは**帰属**。
> 第 8 輪で `uai-cli` に **13 件**（単体 6 ＋ 端到端 7）を新規追加 ⇒ 合計 **231**。
> 旧「`#[test]` 総数 218」も **230** に更正（218 は doctest を含む値だった）。

### 17.1.2 変異検証（断言が実際に「噛んでいる」ことの証拠）

| 項目 | 内容 |
|---|---|
| 方法 | 8 条の変異を**原地施加 → 個別に还原**（`edit` 逐字回滚 ＋ SHA256 校验；**不使用** `git checkout --` / `git stash`） |
| 結果（第一組・自做 8 条） | 6 条**有牙齿**（変異 ⇒ テスト変紅）；2 条**空転**（M7 量化 / M8 内容寻址） |
| 处置（第一組） | 空転の 2 缺口 ⇒ **新規回帰テスト 3 件**を追加（量化 2 件 ＋ 内容寻址 1 件）⇒ 変異の再適用で**変紅**を確認 |
| 結果（第二組・verifier 独立 5 条） | 3 条**有牙齿**（V-M3 排序方向 / V-M4 `compile_dsl` 語義校验 / V-M5 序列化 `source_rule_refs` 校验）；2 条**空転**（V-M2 `llm` 降権移除 ⇒ CASE-092/093 **恒真断言**；V-M6 関節 `position` 喂 `0f32` ⇒ 内容寻址**無牙**） |
| 处置（第二組） | V-M2 ⇒ CASE-092/093 改為**只切換降級標志**（其余分量完全相同）＋ 追加「降権 ≠ 置零」対照片（§7.8.2 W-1）；V-M6 ⇒ `test_skeleton_hash_depends_on_joint_geometry` 追加 ⇒ 再適用で**変紅**（§7.6.1 / §7.8.2 V-E）。另有 V-J ⇒ `test_skeleton_invariants_hold`（4 組不変数）新增 |
| 合計 | **13 条**（8 ＋ 5）＝ 有牙齿 **9** ／ 空転 **4**。空転 4 条**全部**已由新增断言閉環 |
| 詳細 | 対抗審查第 7 輪 §7.6 / §7.6.1 / §7.6.3（同上） |
| 方法（第三組） | B-23 の 4 条（M-API-1~4）を**1 条ずつ単独施加**。合并施加は**互相掩盖**するため隔离が必須；回滚は `edit` 逐字 ＋ SHA256 校验（`api.rs` = `B2DA7FF5…794D7` / `main.rs` = `AAD5945B…82831A`） |
| 結果（第三組・B-23 自做 4 条） | **4 条全部有牙齿**：M-API-1（`asset_type` 必填校验削除）⇒ **2 RED**；M-API-2（`std::fs::metadata` 探测削除）⇒ **4 RED**；M-API-3（`deterministic_run_id` の `seq` 無視）⇒ **2 RED**；M-API-4（`to_api_error` の `field: None` 化）⇒ **4 RED** |
| **掩盖事例（本輪の重要所見）** | 4 条合并施加時、`test_case_126_invalid_request_creates_no_run` は**変紅しなかった**；M-API-1 を**単独**施加して初めて変紅。根因：`api.rs:563-568` に**第二層 `asset_type` 兜底校验**が存在し、M-API-2 が文件探测を削ると実行流が第二層に流れ、断言が依然成立する ⇒ **合并施加の RED 集合は「各変異の RED 集合の和集合」より小さくなり得る** |
| 結果（第 8 輪・M-CLI 4 条） | **4 条全部有牙齿**（M-CLI-1 两种 export 格式退化 / M-CLI-2 错误响应同时带 `data` / M-CLI-3 `to_api_error` 写死错误码 / M-CLI-4 移除 `lowercase` 序列化）—— 详见审计 §7.9.3。**本行是第 10 輪補記**：第 9 輪の集計が本組を**漏算**していた（17 条 vs 21 条）⇒ ここで是正 |
| 方法（第四組） | B-24 の 6 条（M-FBX-1~6）を**1 条ずつ単独施加**（第三組の教训：合并施加は互相掩盖する）；回滚は `edit` 逐字 ＋ SHA256 校验（`fbx.rs` = `B2869C98…8E85E` / `main.rs` = `35EF1550…FA3C8F4`） |
| 結果（第四組・B-24 自做 6 条） | **6 条全部有牙齿**（各 1 RED）：M-FBX-1 局部平移改世界坐标 ⇒ `test_fbx_local_translation_is_relative_to_parent`；M-FBX-2 连接一律指向场景根 ⇒ `test_fbx_emits_one_model_and_connection_per_joint`；M-FBX-3 派生类型写死 `fixed` ⇒ `test_fbx_derived_kind_does_not_replace_raw_dof`；M-FBX-4 名称不净化 ⇒ `test_fbx_sanitizes_joint_names`；M-FBX-5 不登记悬挂父节点 ⇒ `test_fbx_dangling_parent_falls_back_to_root_and_is_reported`；M-FBX-6 FBX 缺省输出改回 stdout ⇒ `test_export_fbx_writes_default_skeleton_fbx_in_cwd` |
| 方法（第五組） | B-22 の 3 条（M-CFG-1~3）を**1 条ずつ単独施加**（第三組の教训：合并施加は互相掩盖する）；回滚は `edit` 逐字 ＋ SHA256 校验（`error.rs` = `B1534F12…CA5748` / `uai-mock-providers/src/lib.rs` = `34511864…A6D45F7`） |
| 結果（第五組・B-22 自做 3 条） | **3 条全部有牙齿**：M-CFG-1（`code()` 的 5001/5021 互换）⇒ **2 RED**（`test_error_config_variants_are_distinct_and_categorized` ＋ `test_mock_config_error_converts_into_uai_error`）；M-CFG-2（`category()` 把两配置变体归到 `Parse`）⇒ **2 RED**（同上两条）；M-CFG-3（`From` 映射串：`ConfigParse → MissingConfig`）⇒ **1 RED**（`test_mock_config_error_converts_into_uai_error`） |
| 方法（第六組） | B-27（MOD-003 段）の 8 条（M-TOP-1~8）を**1 条ずつ単独施加**（第三組の教训：合并施加は互相掩盖する）；回滚は `edit` 逐字 ＋ SHA256 校验（`topology_features.rs` = `440D1463…C9B2CB`） |
| 結果（第六組・B-27 自做 8 条） | **8 条全部有牙齿**：M-TOP-1（`BottleneckScorer::score` 恒 `0.5`）⇒ **2 RED**（CASE-021 / CASE-022）；M-TOP-2（`BoundarySeamDetector::detect` 恒 `false`）⇒ **1 RED**（CASE-028）；M-TOP-3（边界判定忽略 `EdgeKind::Boundary`）⇒ **2 RED**（CASE-029 / CASE-030）；M-TOP-4（`RegionAdjacencyBuilder` 不去环、输出全部原始邻接）⇒ **1 RED**（CASE-027）；M-TOP-5（`cycle_count` 恒 `0`）⇒ **1 RED**（CASE-026）；M-TOP-6（`ConnectivityAnalyzer` 返回空表 ⇒ 分量恒 `0`）⇒ **1 RED**（CASE-024）；M-TOP-7（区域分析失败不再标记 `evidence_incomplete`）⇒ **1 RED**（CASE-030）；M-TOP-8（`branch_count` 恒 `0`）⇒ **1 RED**（CASE-025）。累計 **10 RED** |
| 第六組の注意点 | ① M-TOP-2 首版写法导致 `EdgeKind` 未使用 ⇒ `-D warnings` 下**编译失败**（拿到的是编译错误而非断言失败），改写为语义相同且可编译的形式后才取得有效证据（第 10 輪 M-FBX-2 同一教训）。② **CASE-023 无对应变异**：该契约断言「字段不存在」，任何新增字段的变异都会让**穷举结构体字面量**编译失败 —— 契约由编译期强制，故不列入变异统计 |
| 方法（第七組） | 第 13 輪（MOD-008 段）の 11 条（M-RC-1~11）を**1 条ずつ単独施加**；回滚は `edit` 逐字 ＋ SHA256 校验（`rig_compiler.rs` = `2CF7B24F…3087E6E` / `error.rs` = `24C63463…C9C7A50`） |
| 結果（第七組・MOD-008 自做 11 条） | **11 条全部有牙齿**：M-RC-1（`PartOf` 辺方向反転）⇒ **1 RED**（CASE-071）；M-RC-2（対称辺を `hub` のみに縮小）⇒ **1 RED**（CASE-071）；M-RC-3（第 2 段が関節型を `Fixed` に固定）⇒ **4 RED**（CASE-072 / 073 / 074 / 079）；M-RC-4（segment 実例で `instance_id` を递增しない）⇒ **2 RED**（CASE-073 唯一性 ＋ CASE-074 輸出器が拒否）；M-RC-5（bone の `source_rule_refs` 守衛を無効化）⇒ **1 RED**（CASE-076 補）；M-RC-6（関節の未知 PART 参照を静默兜底）⇒ **1 RED**（CASE-075）；M-RC-7（skin weight を非正規化）⇒ **1 RED**（CASE-078）；M-RC-8（最近傍排序を反転）⇒ **1 RED**（CASE-078 補）；M-RC-9（`ConstraintExporter` の上限を下限に退化）⇒ **1 RED**（CASE-079）；M-RC-10（`SkeletonExporter` の重複 `instance_id` 守衛を無効化）⇒ **1 RED**；M-RC-11（`From<CompileError>` が `stage` を固定値に）⇒ **1 RED**（`error.rs` UT）。累計 **15 RED** |
| 第七組の注意点 | M-RC-9 の初版（`RangeOfMotion::default_for(JointType::Fixed)`）は `joint_type` が未使用となり `-D warnings` 下で**編譯失敗**（断言失敗ではない）⇒ `joint_type` を使い続ける等価破壊に書き直して有効証拠を取得（第一組 M7 / 第六組 M-TOP-2 と同教訓） |
| 方法（第八組） | 第 14 輪（CASE-080 golden snapshot 段）の 3 条（M-GOLD-1~3）を**1 条ずつ単独施加**；回滚は `edit` 逐字 ＋ SHA256 校验。**2 回施加**：最初は基線更新スイッチ修正前（`rig_compiler.rs` = `2363AFC4…922A8`）、修正後に**最終コード**（`rig_compiler.rs` = `67955E13…F78847`）で全 3 条を再検証 —— 結果同一 |
| 結果（第八組・golden 自做 3 条） | **3 条全部有牙齿**：M-GOLD-1（`default_axis` の ball を `+Z` → `+Y`）⇒ **1 RED**（`test_case_080_golden_snapshot_matches_baseline`）。**他 18 条は緑**（CASE-079 ＋ `covers_all_four_stages` を含む）⇒ 当該生成物の変更を捕まえられるのは **golden のみ**であることを实证；M-GOLD-2（`to_string_pretty` → `to_string`）⇒ **1 RED**（golden）。`byte_deterministic` / `covers_all_four_stages` は緑 ⇒ この 2 条は**整形形式に依存しない**ことが逆に確認された；M-GOLD-3（対称辺 `windows(2)` → `windows(3)`）⇒ **3 RED**（golden ＋ `covers_all_four_stages`（辺 7 ≠ 9）＋ CASE-071）⇒ **计数断言に歯がある**ことの实证。累計 **5 RED** |
| 第八組の注意点 | ① M-GOLD-1 / M-GOLD-2 は「**golden だけが**変紅する」ケースであり、**他テストが緑であること自体が成果**（生成物の意味的ドリフトを既存断言は検出しない ＝ golden を置く理由）。② M-GOLD-3 は逆に「**golden 以外も**変紅する」ケースで、`covers_all_four_stages` の计数断言が独立に歯を持つことを示す。③ 実行時に `link.exe` が `LNK1104`（テスト exe を打开できない）で 2 度失敗 ⇒ 相手プロジェクトの cargo/rustc とは無関係な**瞬時ロック**であり、再実行で成功（テスト結果には影響なし） |
| 方法（第九組） | 第 35 輪（B-66：`uai-cli <cmd> --json` の stdout 汚染）の 1 条（M-OBS-1）を**単独施加**；回滚は `edit` 逐字 ＋ SHA256 校验（`uai-core/src/observability.rs`） |
| 結果（第九組・B-66 自做 1 条） | **1 条有牙齿**：M-OBS-1（`observability::init()` の fmt layer の writer を `stdout` に戻す ⇒ `uai-cli <cmd> --json` の stdout に**ログ行**が混入 ⇒ **JSON 解析失敗**）⇒ **1 RED**（`st_business_scenarios.rs` の `cli_json` helper が stdout を**直接**解析 ⇒ 解析失敗）。**修复前**の実行が失敗の証拠であり、修复後 **7 / 7 通過**（审计 §7.36） |
| 第九組の注意点 | ① 本条は**回帰護欄**であり、`UAI-UT-CASE` の**番号体系の外**（CASE-xxx と 1 対 1 に対応しない）⇒ 「CASE 数」と「変異条数」は**別口径**。② 本組の追加は、**第 35 輪の台账声称**（M-OBS-1 で **53 条**）と**本マトリクスの合計 52 条**との**脱钩**を是正したもの —— 该脱钩は 2026-12-25 第 36 輪に発見（审计 §7.37.13） |
| 方法（第十組） | 第 36 輪（B-73：報告分片の落点錯位 ＋ 旧分片による偽緑）の 2 条（M-REPORT-1 / M-REPORT-2）を**まとめて単独施加**；回滚は `git stash push` で修正セット（スクリプト 3 本 ＋ Rust 3 ファイル ＋ `.gitignore`）を revert、`git stash pop` で復元 |
| 結果（第十組・B-73 自做 2 条） | **2 条有牙齿**：M-REPORT-1（報告目录が**相対**パス ⇒ `cargo test` の子プロセスの CWD は**包根** `uai-tests/` ⇒ 分片が `uai-tests/reports/exit/` へ）⇒ **1 RED**：`cargo test` 自体は **8 passed / 0 failed**（EXIT=0）だが、集約側は仓库根で分片を**見つけられず** ⇒ 「缺失准则分片: EXIT-001~008 ⇒ 记为 fail」× 8 ⇒ `exit_criteria_pass_rate: 0`（CI では `system-test` job が**赤**）。**本地実測**：分片 8 份が `uai-tests/reports/exit/` に**新規作成**され、仓库根は **0** 份。M-REPORT-2（実行前に旧分片を消さない ⇒ **前輪**の分片を読む）⇒ **1 RED**：同じ「分片ゼロ产出」故障（`link.exe` の **LNK1104** 瞬時ロック）下で、**旧分片を消さない**と集約は **0.5 / 0.5 の偽緑**を報告し、**消すと**如实に **0 / 0（赤）** ⇒ 修復に**歯**がある。修复後 **0.5 / 0.5**（审计 §7.37.17） |
| 第十組の注意点 | ① 本組の RED は Rust アサーションではなく**実行器スクリプト**（集約段階）で観測 ⇒ 他組（Rust テスト内の RED）とは**観測点が異なる**。② 本組は**複合変異**（1 回の revert で修正セット全体を戻す）であり、**単独変異ではない** —— ただし**各修正が CI 経路を独立にカバー**することは本地で別途確認済み（脚本绝对化のみ／Rust 側相対路径解释のみの片方 revert では RED にならない）。③ `LNK1104`（テスト exe の**瞬時ロック**、第八組の注意点 ③ と同じ既知事象）が**偶発**して 1 回の試行を kill した ⇒ **再試行**で成功（環境要因と切り分けるため、再試行のたびに LNK1104 の有無をログに記録） |
| 方法（第十一組） | 第 37 輪（B-74：ST / UC 集計の「空報告の绿灯」＋ B-75：バージョン同期門禁）の 2 条（M-GUARD-1 / M-GATE9-1）を**それぞれ単独施加**；M-GUARD-1 は `git stash push` で守衛修正を revert、`git stash pop` で復元；M-GATE9-1 は `uai-tests/Cargo.toml` の `uai-mock-providers` の version 字面量を `0.3.10` → `0.3.8` に戻し、復元後にもう 1 回測定 |
| 結果（第十一組・B-74 / B-75 自做 2 条） | **2 条有牙齿**：M-GUARD-1（ST / UC 集計スクリプトの「缺失分片補 `fail`」守衛を撤廃 ⇒ **0 件の场景**でも `$failed` = 0 ⇒ `if ($failed -gt 0)` が発火しない ⇒ **空報告でも exit 0**）⇒ 変異体は `scenarios: 0 pass: 0 partial: 0 fail: 0` かつ **exit 0 / exit 0** —— まさに **v0.3.8 の CI で ST / UC ステップが緑だった形態**；守衛ありなら **8 fail / 7 fail ＋ exit 1 / exit 1**（机器判定 `M_GUARD_1_OK`）。M-GATE9-1（`uai-tests` の `uai-mock-providers` version 字面量を `0.3.8` に戻す ⇒ caret 需求 `^0.3.8` は **0.3.10** を**受け入れ** ⇒ cargo 解決は成功し `Cargo.lock` も不変 ⇒ **欠陥は静默**）⇒ **1 RED**：第 9 道門禁 `pwsh -File scripts/check_version_sync.ps1` が **exit 1**（`uai-tests\Cargo.toml uai-mock-providers 実際 0.3.8 応为 0.3.10`）；復元後は **exit 0**（`M-GATE9-TEETH_OK`） |
| 第十一組の注意点 | ① 本組の RED は Rust アサーションではなく**門禁スクリプト / 集計スクリプト**（実行段階）で観測 ⇒ 第九組 / 第十組と同じく**観測点が異なる**。② M-GUARD-1 は「**守衛の撤廃**」でありアサーションの書き換えではない ⇒ 本マトリクスの「変異」欄の意味は「**当該修正がなければ何が起きるか**」に拡大している（第九組の回帰護欄・第十組の実行器レベル観測と同じ系列）。③ M-GATE9-1 は **cargo を壊さない変異**（caret 需求のため cargo 解決は成功する）—— まさに**これが機械校验完善的理由**であり、**cargo 側の検証では捕まらない**。④ 本組の実測は **脚本 / 門禁の退出码**で判定 ⇒ Rust テスト総数（431 条）は**変化なし** |
| 方法（第十二組） | 第 38 輪（B-76：第 37 輪の「清単補完」が重複分片検出を無効化）の 1 条（M-DUP-1）を**単独施加**；ST / UC / EXIT の 3 実行器 × 判定値 3 種（`pass` / `partial` / `fail`）＝ **9 組**で、旧版（第 36 輪末）と新版を**同一入力**（重複分片 `ST-AC-01-extra.json` / `ST-UC-01-extra.json` / `EXIT-001-extra.json` を注入）で対比。加えて**帰属定向用例**（重複分片のファイル名を `ST-AC-09-extra.json` にし `scenario_id` は `ST-AC-01` のまま ⇒ ファイル名の**索引ずれ**を検出できる配置） |
| 結果（第十二組・B-76 自做 1 条） | **1 条有牙齿**：M-DUP-1（互異性検査が**補完の後**に置かれたまま ⇒ 補完が**清単から報告を構築**するため `$results` は常に「1 id 1 条」⇒ 検査は**永久に発火しない** ⇒ 重複分片は `$byId` が**最初の 1 つを静默採用**）⇒ 変異体は `pass` 判定で **exit 0（緑）** かつ `acceptance_pass_rate` が **0.625** から **0.75** へ**静默に上昇**（旧版は **exit 1**）。EXIT 実行器も `pass` / `partial` で **exit 0（緑）**（警告のみ）⇒ **3 実行器の口径不一致**を実証。修復後は **9 組すべて赤**（机器判定 `M_DUP_FIX_OK`）＋ 帰属定向用例も**完全一致**（`M_DUP_ATTRIB_OK`）（审计 §7.39） |
| 第十二組の注意点 | ① 本組の RED は Rust アサーションではなく**実行器スクリプト**（集約段階）で観測 ⇒ 第九組 / 第十組 / 第十一組と同じく**観測点が異なる**。② **重複分片のファイル名は必ず集計器のフィルタ（`ST-*.json` / `ST-UC-*.json` / `EXIT-*.json`）に合致させなければならない** —— さもないと**読み込まれず**、テストは「緑」のまま**無効**（本輪のテストスクリプトに「読み込み済み」自検を内蔵）。③ 本組は**第 37 輪の修正自体**を対象とする**回帰検測**であり、既存群と異なり**赤 ⇒ 緑**の向きの変異（守衛の撤廃ではなく**検査位置の訂正**）⇒ 第 37 輪の守衛（B-74）を**そのまま劑すと**本変異が顕在化する。④ 本輪で**自做した第 2 の欠陥**（`$results` と `$resultSources` の**索引ずれ** ⇒ **報告されるファイル名が変わる**）も、本組の**帰属定向用例**で捕捉 ⇒ 自做欠陥 2 件を**同輪で自己訂正**（审计 §7.39.5） |
| 方法（第十三組） | 第 39 輪（§12.7.5 `throughput` 度量の「已算未取」断鎖修復 ＋ KPI 契約校験器）の 1 条（M-KPI-1）を**単独施加**；M-KPI-1a / 1b は**報告 / 度量ファイルの改竄**、M-KPI-1c は**writer（実行器側）の変異**（`partial` を `passed` に計上）—— いずれも**実行器を再実行せず**に `scripts/check_kpi_contract.ps1` を**単独起動**して判定し、還原後に再度測定 |
| 結果（第十三組・§7.5 度量 自做 1 条） | **1 条有牙齿**：M-KPI-1a（ST 報告の `acceptance_pass_rate` を **0.625 → 0.75** に改竄）⇒ **1 RED**（`acceptance_pass_rate 不一致：报告 0.75 vs 明细重算 0.625` ⇒ exit 1）；M-KPI-1b（度量ファイルの `throughput_assets_per_sec` を **99** に改竄）⇒ **1 RED**（`throughput_assets_per_sec 不一致` ⇒ exit 1）；M-KPI-1c（writer が `partial` を `passed` に計上）⇒ **1 RED**（`scenario_passed 报告 8 vs 明细重算 5` ＋ `acceptance_pass_rate 报告 1 vs 明细重算 0.625` ⇒ exit 1）；**基線**と**還原後**は `KPI_CONTRACT_OK`（ST **0.625** ／ UC **0.5714** ／ EXIT **0.5** ＋ **0.5**）。机器判定 `M_KPI_1_OK`（审计 §7.40.5） |
| 第十三組の注意点 | ① 本組の RED は Rust アサーションではなく**校験スクリプト**（報告の**事後**検証）で観測 ⇒ 第九組 / 第十組 / 第十一組 / 第十二組と同じく**観測点が異なる**。② M-KPI-1a / 1b は「**報告 / 度量ファイルの改竄**」、M-KPI-1c は「**writer の変異**」⇒ **2 種の注入点を分ける**ことで「校験器が**実行器の書き込み経路**まで覆盖している」ことを実証（1c が無ければ「人為的に作った壊れた報告を検査できるだけ」に留まる）。③ 本組は**新增した度量（`throughput_assets_per_sec`）の初出**でもある —— 当該字段は**いかなる KPI の計算にも参与しない**（分子分母ともに不変）⇒ 追加しても `acceptance_pass_rate` は **0.625** のまま（KPI 口径の不変性を機械的に確認） |
| 方法（第十四組） | 第 40 輪（第 39 輪が新增した `scripts/check_kpi_contract.ps1` の**字段覆盖缺口**）の 1 条（M-KPI-2）を**単独施加**；報告 JSON の**副本**（`%TEMP%`）を改竄して `check_kpi_contract.ps1` を**単独起動**（実行器は再実行しない）—— 改竄対象は ① 未覆盖字段 `exit_criteria_with_manual_residue`（99 / 3 / 字段削除）、② 存在のみ検証されていた `latency_p50/p95/p99_ms`（EXIT の p95 ／ ST の p50 ／ UC の p99）、③ **対照群**として既に覆盖済みの `exit_criteria_passed`（4 → 5）；基線として**三份の実報告**も測定 |
| 結果（第十四組・B-80 自做 1 条） | **1 条有牙齿**：基線＝三份の実報告すべて `KPI_CONTRACT_OK`（**3/3 緑**、**偽赤なし**）；変異 **7 組すべて赤**（**7/7**）—— `exit_criteria_with_manual_residue` 99 ⇒ `报告 99 vs 明细重算 4`；同 3 ⇒ `报告 3 vs 明细重算 4`；字段削除 ⇒ `报告缺少必备字段`；`latency_p95_ms` 999999.99 ⇒ `报告 999999.99 vs 明细重算 30924.49`；ST `latency_p50_ms` 1.23 ⇒ `报告 1.23 vs 明细重算 12826.76`；UC `latency_p99_ms` 42 ⇒ `报告 42 vs 明细重算 30981.24`；対照群 `exit_criteria_passed` 5 ⇒ `报告 5 vs 明细重算 4`。**修正前**（第 39 輪版）は前三者（残留计数 99 ／ p95 ／ 字段削除）が**いずれも exit 0（偽緑）** ⇒ 缺口が実在したことを実証（审计 §7.41.4） |
| 第十四組の注意点 | ① 本組の RED は Rust アサーションではなく**校験スクリプト**（報告の事後検証）で観測 ⇒ 第九〜第十三組と同じく**観測点が異なる**。② 変異は**報告の副本**にのみ施加（リポジトリのファイルは不変）⇒ 実行器・報告・台帳を汚さない。③ **対照群**（既に覆盖済みの字段）を必ず含める —— 対照群が赤でなければ「全部赤にしただけ」の無意味なテストになる。④ 本組で**初めて**「汇总字段の**全数**重算」を主張できる —— 第 39 輪版は `exit_criteria_with_manual_residue` を**全く**検証せず、遅延分位も**存在のみ**だった ⇒ 第 39 輪の M-KPI-1 は rate ／ passed ／ throughput しか覆盖しておらず、本缺口を**見逃した**。⑤ 本組の「明细重算」値（`30924.49` ／ `12826.76` ／ `30981.24`）は**変異実行時の報告副本**の値であり、耗時は実行ごとに変動する ⇒ 門禁後に復跑した報告の分位値は監査 §7.41.8（EXIT p95 **39327.48** ／ ST p50 **13729.84** ／ UC p99 **38150.64**）を参照（矛盾ではない） |
| 合計 | 第一/二組 13（9／4）＋ 第 8 輪 4（4／0）＋ 第三組 4（4／0）＋ 第四組 6（6／0）＋ 第五組 3（3／0）＋ 第六組 8（8／0）＋ 第七組 11（11／0）＋ 第八組 3（3／0）＋ 第九組 1（1／0）＋ 第十組 2（2／0）＋ 第十一組 2（2／0）＋ 第十二組 1（1／0）＋ 第十三組 1（1／0）＋ 第十四組 1（1／0）＝ **累計 60 条 ＝ 有牙齿 56 ／ 空転 4**（空転 4 条は既に新增断言で閉環済み） |

> 📌 **なぜ重要か**：「実装が内容寻址である」ことと「**断言が**内容寻址を証明している」ことは別物。
> 後者，只能由変異検証が**証拠**を与える —— 本表の `Implemented` 判定は、
> §17.1.2 の変異記録と**対で**読むこと。

### 17.1.3 本節の更新規則

| 局面 | 対応 |
|---|---|
| 設計 ID の追加/削除 | §17 の表と**本節を同時に**更新する |
| 実装状態の変化 | 本節の行と根拠の `path:line` を同時に更新する |
| 状態判定 | `Implemented` は `path:line` ＋ revision が揃う場合のみ。揃わない場合は `Designed` / `Absent` / `Unknown` を使う |
| 断言の有効性 | `Implemented` を書くとき、**当該行为的変異でテストが変紅すること**も確認する（§17.1.2） |

---

## 18. 自审（Self-Review）

对照日本 IPA 共通フレーム基本設計プロセス惯例（システム構成／機能設計／データ設計／インターフェース設計／非機能設計／移行方針／テスト方針的完整性）与需求追踪完整性，检查如下：

| 检查项 | 状态 | 说明 |
|---|---|---|
| 文档管理信息/改订履历/承认体系 | ✅ | §0 |
| 系统构成图与模块一览 | ✅ | §4 |
| 每个模块均可追溯至需求 | ✅ | §4.2 表格右列 |
| 数据设计止步于概念/逻辑模型，未涉及物理表 | ✅ | §6 明确声明范围 |
| 接口设计止步于契约层面，未锁定协议实现 | ✅ | §7 明确声明 |
| 处理流程含正常与失败/降级路径 | ✅ | §8.1/§8.2 |
| 非功能需求逐项有设计层落地 | ✅ | §9 |
| Rust/Python 边界在设计层可执行 | ✅ | §10 |
| 测试方针覆盖核心风险回归用例 | ✅ | §14，尤其 UAI-BD-TEST-002 |
| 需求-设计双向追踪矩阵完整 | ✅ | §17 |
| 是否提前进入详细设计/代码/物理表 | ✅ 未越界 | 全文未出现类图、DDL、实现代码 |

**遗留缺口（留待详细设计阶段解决，非本阶段遗漏）**：具体协议选型（REST vs gRPC）、具体 Vector/Graph Store 产品选型、具体并发/并行调度策略数值参数、具体 Pattern Mining 算法。这些均属于详细设计范畴，在需求与本设计文档中已作为"能力方向 + 待定"显式标注，符合 IPA 基本设计阶段"不过早锁定实现细节"的惯例。

---

*本文档为基本设计阶段产出，禁止作为详细设计或实现依据直接编码；后续须编制详细设计书（含具体接口协议、数据库物理设计、算法细节）后方可进入 PoC 实现。*

---

## 19. IPA 合规补充 (附)


> **说明**: 本节为本文档依据 IPA 共通フレーム2013 (SLCP-JCF2013) 之 `系统方式设计过程 / 软件方式设计过程` 标准补充, 为避免破坏文档间 §N 交叉引用, 追加于文档末尾而非重排全文。


### 19.1 前提条件


> 系统能够实施本文档定义内容所必须满足的前置条件。

- 上游需求定义书 (UAI-REQ-001) v0.3 已承認。
- 本阶段锁定模块划分 (13 个), 不在详细设计阶段重新划分。
- 不锁定具体 crate 库选型, 仅给出能力方向 (UAI-NFR-RUST-002)。

### 19.2 制约条件


> 本文档需在以下制约条件下成立; 违反制约条件可能导致设计失效或需重新审视。

- 基本设计止步于概念/逻辑模型, 不涉及物理表/类图/实现代码 (见 §0 文档状态)。
- 接口设计止步于契约层面, 不锁定协议实现 (REST/gRPC 等)。
- 微服务具体拆分粒度留待 V1+ 部署方案书 (UAI-NFR-DEPLOY-004)。

### 19.4 IPA 标准化自评


| 检查项 | 状态 | 说明 |
|---|---|---|
| 文档管理信息 (改订履历/承認/参照/用語集位置/适用范围) | ✅ | §0 已按 IPA 标准 5 子节重组 |
| 适用 IPA 过程标注 | ✅ | §0 含 `系统方式设计过程 / 软件方式设计过程` 标注 |
| 前提条件·制约条件 | ✅ | §19.1-2 已补充 |
| 假设 (Assumptions) | ⚠ 暂无独立假设小节, 已在 §4.1 前提条件中涵盖 | — |
| 用语集 | ✅ 已含 §16 | 跨文档通用术语见 UAI-REQ-001 §5 |
| 章节顺序对齐 IPA 系统方式设计过程 / 软件方式设计过程 | ⚠ 部分对齐 | 原 §N 编号保留以维持跨文档交叉引用; 详细映射见下 |
| 自评与三级文档交叉审核 | ✅ | 原自评章节保留, 此处补充 IPA 视角 |

**章节顺序映射 (本文档 → IPA 标准)**:

| IPA 标准 | 本文对应 §N | 备注 |
|---|---|---|
| 0 文档管理信息 | §0 | 已按 IPA 5 子节重组 |
| 1 目的 | §1 文档目的 | — |
| 2 对象范围 | §1 (合并到目的) | 实际内容含在 §1 |
| 3 用语定义 | 已含 (见上文映射) | 跨文档通用术语见 UAI-REQ-001 §5 |
| 4 前提·制约 | §19 (本节) | 追加于末尾避免破坏交叉引用 |
| ... (其余章节保持原 §N) | — | 内容已符合 IPA 各过程范畴 |

> **说明**: 为保持跨文档 §N 交叉引用完整性, 本文档未做全文重排, 而是将 IPA 标准化要点以"补充节"形式追加于末尾。下一版本如需全文对齐 IPA 章节顺序, 应同步更新所有跨文档引用。

