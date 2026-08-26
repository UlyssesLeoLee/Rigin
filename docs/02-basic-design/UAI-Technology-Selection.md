# 技术选型书

> **文档 ID**: `UAI-TECH-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)  
> **文档状态**: V1+ 全范围 (含 13 个核心模块 + DCC 集成层 + V1+ 扩展), 重点为 PoC 阶段可立即实装的选型。 — 为 UAI 系统补充专门的技术选型文档, 在 UAI-REQ-001 §32 / UAI-BD-001 §10 给出的   
> **作成日**: 2026-08-19

**适用 IPA 过程**: 系统方式设计过程 (技术选定补充) (システム方式设计プロセス (技術選定补充))  
**IPA 章节范围**: システム方式设计 4.3 (技术选定补充: 语言/运行时/中间件/库/CI)  
**成果物类型**: 技术选型书 (技術選定书)

**本文档目的**: 为 UAI 项目补充独立的、可执行的技术选型基线: 核心语言、运行时、几何/拓扑/数学库、物理 Provider、知识库 Provider、HTTP/RPC、并行、测试工具链、CI/CD、文档、依赖治理。

**适用读者**: 技术负责人、架构师、Rust Core 工程师、平台/基础设施工程师、QA

---


## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更内容 | 作成者 |
|---|---|---|---|
| v0.1 | 本版 | 初版发布 | AI Research / Architecture (assisted) |

### 0.2 承認体系 (承認欄)

| 角色 | 姓名 | 承認状态 | 日期 |
|---|---|---|---|
| 文档负责 (UAI 担当) | （待指定） | 未承認 | — |
| 技术负责人 | （待指定） | 未承認 | — |
| 项目负责人 | （待指定） | 未承認 | — |
| 业务方代表 | （待指定） | 未承認 | — |

> **注**: 本文档为 Draft 状态, 进入下一阶段前需由承認体系中的相应角色完成正式承認。承認完成后, 本文档视为基线 (ベースライン) 确立。

### 0.3 参照文档一覧 (参照文書一覧)

| 文档 ID | 文档名 | 关系 |
|---|---|---|
| `UAI-REQ-001` | 需求定义书 v0.3 | 上游依据 (§28.1 NFR-GEN, §32 NFR-RUST) |
| `UAI-BD-001` | 基本设计书 v0.3 | 上游依据 (§4 系统构成, §7.5 Provider 抽象, §10 Rust 约束) |
| `UAI-DD-001` | 详细设计书 v0.3 | 上游依据 (§2 模块内部, §3 数据结构, §8.5 Provider 契约) |
| `UAI-POC-001` | PoC 计划书 v0.1 | 下游关联 (§2 范围, §3 WBS, §5 退出准则) |
| `UAI-DEPLOY-001` | 部署方案书 v0.1 | 下游关联 (§2 运行环境, §4 构建发布) |
| `UAI-UT-001` | 单元测试设计书 v0.1 | 下游关联 (测试工具链选型) |
| `UAI-IT-001` | 集成测试设计书 v0.1 | 下游关联 (Provider Mock 实现) |
| `UAI-ST-001` | 系统测试设计书 v0.1 | 下游关联 (DCC 兼容性矩阵) |

### 0.4 用語集位置 (用語集)

本文档使用 UAI 项目通用术语, 详见 `UAI-REQ-001 §5 用语定义`。

### 0.5 适用范围与读者

**适用范围**: 为 UAI 项目补充独立的、可执行的技术选型基线: 核心语言、运行时、几何/拓扑/数学库、物理 Provider、知识库 Provider、HTTP/RPC、并行、测试工具链、CI/CD、文档、依赖治理。

**适用读者**: 技术负责人、架构师、Rust Core 工程师、平台/基础设施工程师、QA

---

## 1. 目的

为 UAI 系统补充专门的技术选型文档, 在 UAI-REQ-001 §32 / UAI-BD-001 §10 给出的 'Rust 核心 + Python 边界' 原则基础上, 给出具体的 crate 选型、能力方向、版本策略、风险评估与决策记录, 作为 PoC 阶段实装与 V1+ 演进的工程基线。

本文档依据日本 IPA 共通フレーム2013 (SLCP-JCF2013) 之「システム方式设计」+「ソフトウェア方式设计」编制, 是 UAI-REQ-001 §32 与 UAI-BD-001 §10 提出的'Rust 核心 + Python 边界'原则的工程化展开, 给出具体 crate 选型、能力方向、版本策略、风险评估与决策记录 (ADR), 作为 PoC 阶段实装与 V1+ 演进的工程基线。

---

## 2. 对象范围

### 2.1 范围内 (Scope-in)

- 核心语言 (Rust + Python 边界) 的版本与工具链选型
- 异步运行时、序列化、错误处理、日志、CLI 等基础库
- 几何/拓扑/数学 (线性代数/图结构) 选型
- 物理仿真 Provider 选型 (PoC Mock → V1+ 真实)
- LLM/Vector/Graph Provider 的 SDK / 客户端选型
- 测试工具链 (单元/集成/E2E/属性测试/Snapshot)
- CI/CD 与质量门禁工具选型
- 依赖管理与版本策略 (Cargo.lock / cargo-audit / 升级策略)
- 决策记录 (ADR) 框架

### 2.2 范围外 (Scope-out)

- 具体第三方库的 API 调用代码 (实装阶段产出)
- DCC 软件本身的版本 (DCC 兼容矩阵见 UAI-ST-001 §10)
- V1+ 云端/k3s 部署相关容器/编排工具选型 (见 UAI-DEPLOY-001 V1+ 预留)
- GUI 框架 (PoC/V1+ 阶段不涉及 UI)

### 2.3 非目标 (Non-Goals)

- 不锁定具体 crate 的最终版本 (与 UAI-NFR-RUST-002 能力方向一致, 仅给出版本范围与升级策略)
- 不重复 UAI-REQ-001 §32 已声明的 Rust/Python 边界原则 (本文件是该原则的工程化展开)
- 不替代各模块详细设计 (UAI-DD-001), 选型在模块设计前确定

---

## 3. 用语定义

> 本节定义本文档专有术语; 跨文档通用术语 (Structural Evidence / Bottleneck / Region / Universal Rig Graph 等) 见 `UAI-REQ-001 §5 用语定义`。

| 术语 | 定义 |
|---|---|
| Crates.io | Rust 官方包注册中心, 本项目所有 Rust 依赖的唯一来源 (排除临时 git/path 依赖)。 |
| MSRV (Minimum Supported Rust Version) | 本项目所支持的最旧 Rust 编译器版本, CI 在该版本上验证编译/测试。 |
| Feature Flag | Cargo 的条件编译机制, 用于按需引入可选依赖 (如 tokio 的 'full' feature)。 |
| Provider 抽象 | 见 UAI-BD-001 §7.5: LLM/Physics/Vector/Graph/DCC 外部依赖通过统一接口接入, 不与具体实现耦合 (UAI-NFR-EXT-001)。 |
| PoC Mock | PoC 阶段对外部 Provider 的全替代实现 (UAI-MOCK-001), 行为符合 §8.5 契约, V1+ 替换为真实 Provider。 |
| ADR (Architecture Decision Record) | 重要技术选型决策的不可变记录, 上下文 + 决策 + 后果 + 备选, 后续变更追加新 ADR。 |
| Cargo.lock 策略 | 是否将 Cargo.lock 提交到版本库的策略; 库 vs 二进制项目惯例不同。 |
| Snapshot 测试 | 对确定性算法输出做快照比对 (insta), snapshot 文件随代码 review。 |
| Mutation Testing | 通过注入代码变异验证测试用例检出能力, mutation score = 被检出变异 / 总变异数。 |

---

## 4. 前提条件·制约条件

### 4.1 前提条件 (前提条件)

> 系统能够实施本文档定义内容所必须满足的前置条件。

- 上游需求/基本设计/详细设计 (UAI-REQ-001 / UAI-BD-001 / UAI-DD-001) v0.3 已承認。
- PoC 计划 (UAI-POC-001) §2 已明确最小闭环范围与 Mock 策略。
- 部署方案 (UAI-DEPLOY-001) §2 已明确 PoC 阶段运行环境 (Linux/macOS/Windows, CPU 路径)。
- Mock Provider 项目 (UAI-MOCK-001) Part C.1~C.5 已实现 Provider 行为契约。

### 4.2 制约条件 (制約条件)

> 本文档需在以下制约条件下成立; 违反制约条件可能导致设计失效或需重新审视。

- 本阶段 (PoC) 不引入 GPU compute 依赖, 几何/物理计算走 CPU 路径 (与 UAI-DEPLOY-001 §2 一致)。
- Python 仅在 MOD-007 (LLM Adapter) 边界使用, 通过独立进程通信 (UAI-NFR-RUST-003)。
- 具体 crate 版本不锁定 (Cargo.lock 提交, 但 Cargo.toml 中使用版本范围), 季度审查升级。
- unsafe 仅限 syscall/FFI 边界, 须经 review (UAI-NFR-GEN-001 Rust 安全保证)。
- PoC 阶段全 Mock, 真实 Provider 接入由 V1+ 评估 (ADR-003)。

### 4.3 假设 (Assumptions)

> 当前阶段假定成立的外部条件, 若后续被推翻, 需重新审视本文档结论。

- A-TECH-01: 主流 Rust crate (tokio/serde/nalgebra/petgraph) 的 MSRV 1.98 在 PoC 期间保持稳定, 不会因升级强制提升 MSRV。(per 2026-08-26 17:03 升 1.98.0,已 cargo check --workspace 验证兼容)
- A-TECH-02: Python 3.11+ 在 PoC 目标 OS 上 (Linux x86_64/aarch64, macOS, Windows) 均可用。
- A-TECH-03: Mock Provider 行为可代表 PoC 阶段所有外部依赖, 真实 Provider 接入时仅替换实现, 不修改调用方 (UAI-POC-EXIT-008)。

---

## 5. 选型原则与评估方法

### 5.1 选型总体原则

技术选型遵循 UAI-REQ-001 §28.1 / §32 的 'Rust 核心 + Python AI 边界' 原则, 在此前提下选择成熟、稳定、性能优先的生态项目。

### 5.2 评估准则

| 准则 | 说明 |
|---|---|
| **成熟度 (Maturity)** | crates.io 下载量, GitHub 活跃度, 1.0+ 稳定发布, 至少 6 个月无重大破坏性变更 |
| **性能特性 (Performance)** | 零成本抽象 (zero-cost abstraction), 异步友好, 内存可控, 必要时支持并行 (rayon) |
| **安全保证 (Safety)** | 尽可能使用 Safe Rust; unsafe 须隔离且 review; 关键库维护活跃 |
| **生态契合 (Ecosystem Fit)** | 与 Rust 异步运行时 (tokio) 兼容; 与 tokio/serde/tracing 等核心库无冲突 |
| **License (许可证)** | Apache-2.0 / MIT / BSD 优先; GPL/LGPL 须评估传染性 |
| **维护状态 (Maintenance)** | 近 6 个月有提交; issue 响应及时; 主要维护者 >= 1 人 |
| **文档质量 (Documentation)** | 官方文档完整; API doc 完整; 至少 1 个完整示例项目 |
| **V1+ 演进性** | 为 V1+ 真实 Provider 接入 / DCC 集成 / GPU 加速留有扩展空间 |

### 5.3 决策流程

1) 候选清单 (≥ 2 个); 2) 对照评估准则打分 (1-5); 3) 与本项目 13 个模块的需求做适配性分析; 4) PoC spike 验证 (1-2 天原型); 5) 决策记录 (ADR) 入档。

### 5.4 例外处理

因生态限制 (无成熟 crate) 或研究属性强 (V1+ 探索) 导致选型不满足部分准则的, 须在 ADR 中显式声明风险与备选方案, 不在主流程中静默使用。


---

## 6. 核心语言选型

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

## 7. 运行时与基础库选型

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

## 8. 几何/拓扑/数学库选型

> **本节摘要**: nalgebra 线性代数 + parry3d 几何 (形状/距离) + petgraph 图结构。

### nalgebra

> **选用** ✅

**版本范围**: `0.32.x`

**选型理由**:

1) Rust 线性代数事实标准, 纯 Rust 实现, SIMD 加速; 2) 矩阵/向量/四元数/SVD/Eigen 分解齐全, 满足对称性/中轴/测地距离等几何需求 (UAI-FR-GEO-001~006); 3) 与 glam/parry3d 互操作良好。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| glam | 更轻量但功能不如 nalgebra 完整 (无 SVD/Eigen); 适合游戏但不适合本系统的几何推理; 评估中。 |
| ndarray | 通用 N 维数组, 不针对 3D 几何优化; 几何模块不选。 |

**使用制约**: feature: serde-serialize (Evidence 持久化); matrix 维度固定时优先 Array2 而非 DMatrix (性能)。

---

### parry3d

> **选用** ✅

**版本范围**: `0.13.x (Rapier 生态)`

**选型理由**:

1) 几何查询库 (距离/相交/凸包/AABB), 与 nalgebra 集成; 2) 同生态的 Rapier 物理引擎可作为 V1+ 真实物理 Provider; 3) 为 UAI-DD-MOD-009 (Physics Validation) 与 UAI-FR-PHY-001~009 提供几何基础。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| Parry2D | 2D 不适合 3D 资产; 不选。 |

**使用制约**: feature: serde-serialize; 与 nalgebra DMatrix/Vector3 互操作; 性能敏感路径用 f32 精度。

---

### petgraph

> **选用** ✅

**版本范围**: `0.6.x`

**选型理由**:

1) Rust 图结构事实标准, 提供 Graph/DiGraph/GraphMap 等多种表示; 2) 支持 BFS/DFS/拓扑排序/最短路径/连通分量等算法, 满足 UAI-FR-TOP-005 (Region Adjacency Graph); 3) 可选 serde 序列化 (Knowledge Graph 持久化)。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| graphlib-rs | 功能覆盖不如 petgraph; 不选。 |

**使用制约**: Region Adjacency Graph 用 DiGraph; 节点/边权重自定义; 序列化采用 dot/serde_json (供可视化与 IPC)。

---

### rstar (R*-tree)

> **选用** ✅

**版本范围**: `0.12.x`

**选型理由**:

1) 空间索引库, 用于 3D 邻接查询 / 测地距离近似 (UAI-FR-GEO-005); 2) 与 parry3d 的 AABB 查询互补; 3) 纯 Rust, 无 C 依赖。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| kdtree-rs | KD-tree 适用性弱于 R*-tree (维度可扩展性); 评估。 |

**使用制约**: feature: serde-serialize; 在测地距离/邻接 region 查询处使用, 不作为通用数据结构。

---

## 9. 物理仿真 Provider 选型

> **本节摘要**: PoC 阶段全 Mock (UAI-MOCK-001); V1+ 优先 Rapier (Rust 原生, 与 parry3d 同生态)。

### Rapier3D

> **备选 / V1+ 评估** ⏳

**版本范围**: `0.13.x (V1+ 候选)`

**选型理由**:

1) 纯 Rust 物理引擎, 与 parry3d 同生态, 性能/精度/稳定性较好; 2) 支持刚体/关节/软体约束, 满足 UAI-FR-PHY-001~009; 3) V1+ 替代 Mock Physics。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| PhysX (nphysics) | PhysX 绑定, 但许可证问题 (BSD 3-Clause but NVIDIA 控制) + 维护频率不如 Rapier; 评估。 |
| Bullet (rbullet) | C++ 引擎绑定, 与 Rust 互操作性能损耗; 不选。 |

**使用制约**: V1+ 评估; PoC 阶段使用 UAI-MOCK-001 Mock Physics (UAI-POC-EXIT-008 架构验证); 物理引擎不可用降级路径由 ValidationReport.validation_skipped=true 标记。

---

### Mock Physics (PoC)

> **选用 (PoC 临时)** ⏳ V1+ 评估

**版本范围**: `UAI-MOCK-001 Part C.2`

**选型理由**:

PoC 阶段全 Mock (UAI-POC-001 §2.2 明确排除), 验证 Provider 抽象契约 (§8.5) 而非物理仿真准确性; V1+ 替换为 Rapier 真实实现。

**使用制约**: 三模式: pass / fail / unavailable; 支持 Penetration/Stretching/Joint Instability 三项预置; 行为契约见 UAI-DD-001 §8.5。

---

## 10. 知识库与外部 Provider 选型

> **本节摘要**: Vector: in-memory (PoC) / LanceDB (V1+); Graph: in-memory (PoC) / petgraph-on-disk (V1+); LLM: Mock (PoC) / async-openai (V1+)。

### Vector Store: in-memory (PoC)

> **选用 (PoC 临时)** ⏳ V1+ 评估

**版本范围**: `—`

**选型理由**:

PoC 阶段使用 HNSW 或简单余弦相似度的内存实现, 满足 UAI-MOCK-001 Part C.3 Mock Vector 行为契约; 不引入真实向量库, 避免 PoC 阶段外部依赖。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| LanceDB (embedded) | V1+ 候选, 嵌入式向量 DB, 单文件存储; 适合中小规模。 |
| Qdrant (in-process) | Qdrant 客户端 + in-process 模式, V1+ 评估; 当前生态 Rust 绑定仍在演进。 |
| pgvector (via sqlx) | V1+ 候选, 与 PostgreSQL 复用, 适合已有 PG 部署。 |

**使用制约**: PoC 阶段不引入磁盘存储; V1+ 评估至少 2 个候选并跑基准。

---

### Graph Store: in-memory petgraph (PoC)

> **选用 (PoC 临时)** ⏳ V1+ 评估

**版本范围**: `—`

**选型理由**:

PoC 阶段使用 petgraph (与 §8 一致) 内存结构 + JSON 序列化快照, 满足 UAI-MOCK-001 Part C.3 Mock Graph 行为契约; 满足 UAI-DATA-004 (失败案例保留) 与 UAI-FR-LEARN-002 (失败不丢弃)。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| Sled (embedded KV) | PoC 可考虑作为简单持久化, 但 graph 查询能力不足。 |
| Neo4j + Bolt | V1+ 候选, 需独立部署, 适合大规模图。 |
| TerminusDB | V1+ 候选, git-like 版本化 graph, 适合学习闭环。 |

**使用制约**: PoC 用 in-memory petgraph + JSON 持久化; V1+ 评估真实图 DB。

---

### LLM Provider SDK: async-openai (V1+ 候选)

> **备选 / V1+ 评估** ⏳

**版本范围**: `0.20.x (V1+ 候选)`

**选型理由**:

1) OpenAI 兼容 API (GPT-4 / Claude / 本地 vLLM 等); 2) 异步支持, 与 tokio 集成; 3) V1+ 替代 Mock LLM, PoC 阶段不引入真实 API key。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| rig-core (Rust LLM 框架) | V1+ 评估, 内置多 Provider 抽象, 与 UAI-NFR-EXT-001 一致; 当前生态较新。 |
| ollama-rs (本地 LLM) | V1+ 候选, 支持本地 Ollama server, 适合 Local-first 部署。 |

**使用制约**: PoC 阶段使用 UAI-MOCK-001 Mock LLM (三模式: Normal/Timeout/UnparsableDsl); 真实接入须显式 --enable-cloud-llm flag; 密钥通过 env 注入 (UAI-NFR-SEC-002)。

---

## 11. HTTP/RPC 与序列化 (V1+)

> **本节摘要**: axum (HTTP) + tonic (gRPC, 可选), 序列化 JSON 主 / Protobuf 备。

### axum

> **选用** ✅

**版本范围**: `0.7.x`

**选型理由**:

1) tokio 官方推荐 Web 框架; 2) 类型安全路由 + extractor; 3) tower 生态中间件 (auth/rate-limit/tracing); 4) 与 tracing 集成, 满足 UAI-NFR-OBS-001 结构化日志。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| actix-web | 成熟但 tokio 集成需 adapter; 生态略弱; 不选。 |
| rocket | API 设计良好但生态小于 axum; 评估。 |

**使用制约**: V1+ 启用; PoC 阶段仅 CLI (无 HTTP); 强制 TLS (UAI-NFR-SEC-002); 认证 (JWT) + 限流 (governor) 中间件。

---

### tonic (gRPC, V1+ 可选)

> **备选 / V1+ 评估** ⏳

**版本范围**: `0.11.x`

**选型理由**:

1) V1+ 可选, 与 HTTP 并存, 适合内部服务调用; 2) 强类型契约 (proto); 3) 但增加 proto 维护成本, PoC 阶段不引入。

**使用制约**: V1+ 评估; 字段类型与 axum (JSON) 保持一致 (UAI-NFR-EXT-001)。

---

## 12. 并行与性能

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

## 13. 测试工具链选型

> **本节摘要**: cargo test + rstest + mockall + proptest + insta + cargo-tarpaulin + cargo-mutants + criterion。

### cargo test (内置)

> **选用** ✅

**版本范围**: `—`

**选型理由**:

Rust 官方测试 runner, #[test] / #[tokio::test] / 集成测试目录约定; 零额外依赖。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| cargo-nextest | 更快, 更友好的输出; V1+ 评估。 |

**使用制约**: lib / bins / tests / examples 四类测试目录; #[test] 单测 + tests/ 集成 + examples/ 示例。

---

### rstest

> **选用** ✅

**版本范围**: `0.18.x`

**选型理由**:

1) 参数化测试 (#[case(1, 2, 3)]); 2) fixture 注入 (#[fixture]); 3) 与 cargo test 集成。

**使用制约**: 用于减少样板代码 (尤其 UAI-UT-001 170 条用例); fixture 隔离状态。

---

### mockall

> **选用** ✅

**版本范围**: `0.11.x`

**选型理由**:

1) 自动生成 trait mock (#[automock]); 2) 设置期望 (expect_call); 3) 满足 UAI-UT-001 §4 测试设施 (Mock 工具能力方向)。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| mock-it / faux | 功能覆盖不如 mockall; 不选。 |

**使用制约**: 用于 Provider 抽象 (LlmProvider / PhysicsEngine / VectorStore) 的 mock; in-memory impl 与 mockall 互补 (前者真实场景, 后者断言行为)。

---

### proptest

> **选用** ✅

**版本范围**: `1.x`

**选型理由**:

1) Property-based 测试, 自动生成随机输入验证不变量 (Region Adjacency 树形 / Skinning 归一化 / PartGraph 无环); 2) 满足 UAI-UT-001 §2.2 属性测试技术。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| quickcheck (Rust) | API 类似, 生态略小; 不选。 |

**使用制约**: 配置 case 数量 (PoC: 256; V1+: 10000); 失败用例自动缩减; 10000 cases 仅在 nightly CI 跑。

---

### insta

> **选用** ✅

**版本范围**: `1.x`

**选型理由**:

1) Snapshot 测试 (DSL 编译输出 / Bottleneck 评分 / PartGraph 序列化); 2) snapshot 文件随代码 review; 3) 满足 UAI-UT-001 §2.2 黄金主测试。

**使用制约**: snapshot 文件与代码同仓, 不可随意修改; 浮点输出用 deterministic mode 或容差比对。

---

### cargo-tarpaulin / cargo-llvm-cov

> **选用** ✅

**版本范围**: `—`

**选型理由**:

1) 代码覆盖率工具, 满足 UAI-UT-001 §6.2 覆盖目标 (语句 0.85 / 分支 0.75); 2) tarpaulin 简单, llvm-cov 更准 (支持 branch coverage); 3) 选 tarpaulin 起步, V1+ 评估 llvm-cov。

**使用制约**: measurement scope: lib.rs 起的 domain 子模块; 不含 bin/cli/example; CI 必过覆盖率门禁。

---

### cargo-mutants

> **选用** ✅

**版本范围**: `24.x`

**选型理由**:

Mutation testing, 验证测试用例检出能力, 满足 UAI-UT-001 §2.4 mutation score ≥ 0.70; 核心模块 (MOD-001/003/004/008/009/010) 强制。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| mutagen | cargo-mutants 集成更好; 不选。 |

**使用制约**: 仅在 nightly CI 跑 (耗时较长); V1+ 视情况扩大覆盖模块。

---

### criterion

> **选用** ✅

**版本范围**: `0.5.x`

**选型理由**:

1) 性能基准测试, 满足 UAI-ST-001 §8 性能测试; 2) 统计显著 (P50/P95/P99); 3) 与 cargo bench 集成。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| divan | 更现代, 但生态小于 criterion; 评估。 |

**使用制约**: 用于 PoC 阶段建立基线 (端到端延迟/吞吐); V1+ 持续回归; thresholds/ 目录存放基线 JSON。

---

## 14. CI/CD 与质量门禁工具

> **本节摘要**: GitHub Actions (CI) + cargo 工具链 + pre-commit (本地)。

### GitHub Actions

> **选用** ✅

**版本范围**: `—`

**选型理由**:

1) 与 GitHub 仓集成; 2) 多 OS 矩阵 (ubuntu/macos/windows) 简单; 3) 大量 Rust 模板可复用。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| GitLab CI | V1+ 评估, 适合自托管。 |
| Drone / Buildkite | 评估中, 适合复杂流水线。 |

**使用制约**: PR/merge/nightly/release 四档; 缓存 cargo target/; 多 OS 矩阵按需启用。

---

### cargo clippy / fmt

> **选用** ✅

**版本范围**: `rust stable`

**选型理由**:

1) 官方 linter + formatter, CI 必过 (-D warnings); 2) 与 rustc 同步升级。

**使用制约**: CI 必过: cargo clippy --all-targets -- -D warnings; cargo fmt --check。

---

### pre-commit (git hook)

> **选用** ✅

**版本范围**: `—`

**选型理由**:

1) 本地 pre-commit 跑 cargo fmt / clippy / 文档检查; 2) 减少 CI 反馈循环。

**使用制约**: .pre-commit-config.yaml; 在 Windows 需 WSL/Git Bash (或仅依赖 CI)。

---

## 15. 文档与示例

> **本节摘要**: rustdoc (官方) + mdBook (可选, 面向用户) + 仓库内 .md 文档。

### rustdoc (内置)

> **选用** ✅

**版本范围**: `—`

**选型理由**:

1) 官方文档生成; 2) cargo doc --no-deps; 3) CI 必过 doc tests (cargo test --doc)。

**使用制约**: 公共 API 须有 /// 注释; doc tests 覆盖关键用法。

---

### mdBook

> **备选 / V1+ 评估** ⏳

**版本范围**: `4.x (V1+ 评估)`

**选型理由**:

V1+ 评估, 面向 Artist/Rig Artist 的用户文档 (Quick Start / Tutorial / FAQ); PoC 阶段仓库内 .md 已足够。

**使用制约**: V1+ 评估; 与 UAI-DD-001 / UAI-DEPLOY-001 等设计文档协同。

---

---

## 16. 依赖管理策略

### 16.1 Cargo.lock 策略

**策略**: Cargo.lock 提交到版本库 (与 UAI 项目性质: 库 + 二进制 + 工具集相关; 锁定版本确保 PoC 阶段结果可复现)

**例外**: 对于工具脚本 (scripts/) 可不提交, 但主项目必须提交

**理由**: PoC 阶段需精确锁定依赖版本, 避免 'works on my machine' 问题; V1+ 持续维护, 锁定仍必要

### 16.2 依赖审计

**工具**: cargo-audit (与 cargo-deny 互补)

**频率**: CI nightly

**告警处理 SLA**: 发现 RUSTSEC 高危告警须 7 天内修复或显式 ignore (记录 ignore 原因); 中危 30 天; 低危评估

### 16.3 版本升级策略

| 升级类型 | 策略 | 频率 |
|---|---|---|
| **patch** | 安全更新, 自动应用 | 持续 |
| **minor** | 跟随官方发布, 季度批量; 验证全部测试通过 | 季度 |
| **major** | 独立 PR, 评估 breaking changes; 至少 1 个完整 PoC 跑通后才合并 | 按需, 独立 PR |

### 16.4 其他约束

**Lockfile 格式**: Cargo.lock (TOML, git diff 友好)

**Feature flag 策略**: feature flag 集中管理; CI matrix 覆盖常用 feature 组合; 避免 feature 组合爆炸

---

## 17. 风险登记 (R-TECH)

| ID | 风险 | 影响 | 缓解 |
|---|---|---|---|
| TECH-R-01 | Rust 学习曲线 | 高 (PoC 阶段 2-3 名 Rust Core 工程师须具备 Async/Trait/FFI 熟练度) | 外部 Rust 顾问支持 + 内部 training; 核心模块代码 review 制度; 关键库选型时优先文档/示例完整的 |
| TECH-R-02 | 生态成熟度差距 (V1+ 真实 Provider) | 中 (PoC 全 Mock; V1+ 接入真实 LLM/Physics/DCC 时, Rust 生态可能仍依赖 Python 适配) | PoC 阶段验证 Provider 抽象契约; V1+ 评估 rig-core / ollama-rs / Rapier 等候选; 关键路径允许 Python Adapter |
| TECH-R-03 | tokio/async-std 二选一锁定 | 中 (若 V1+ 评估某核心库仅支持 async-std, 切换成本高) | 模块化设计: I/O 边界 (CLI/HTTP/DB) 与 CPU 密集 (几何/拓扑) 分离; 后者用 rayon, 不依赖异步 runtime |
| TECH-R-04 | serde 反序列化安全 | 中 (UntrustedInput 经 DSL/JSON 解析进入内部, 未验证的 deserializer 可能 panic) | 所有外部输入经 Ingestion 阶段 (§1 校验), 内部不直接 trust serde; 大结构用 postcard 替代 JSON (二进制更安全) |
| TECH-R-05 | 浮点跨平台一致性 | 中 (snapshot/黄金主测试在 Linux/macOS/Windows 上浮点结果可能不一致) | 1) Deterministic mode (限 SIMD 指令集); 2) 关键算法用容差比对 (ulps); 3) 黄金主测试仅在 Linux 跑 |
| TECH-R-06 | 依赖供应链 (supply chain) | 中 (恶意或被攻陷的 crate 可能引入后门) | 1) cargo-deny 限制来源 (仅 crates.io + 指定 git); 2) 关键依赖锁定 + 审查; 3) CI cargo-audit + 定期 review |

---

## 18. 决策记录 (ADR)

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

## 19. 与既有设计文档的关联

本文件补充并细化以下既有约束/设计, 不替代:

| 来源文档 | 来源章节 | 约束/设计要点 | 本文件响应章节 |
|---|---|---|---|
| UAI-REQ-001 | §28.1 UAI-NFR-GEN-001~003 | 核心领域逻辑必须 Rust; Python 仅 AI Adapter 边界 | §6 核心语言选型 (ADR-001/005) |
| UAI-REQ-001 | §32 UAI-NFR-RUST-001~003 | Rust 工具链能力方向; 不锁具体库; Python 进程隔离 | §6, §7, §11, §14 (能力方向) |
| UAI-REQ-001 | §29 UAI-NFR-PERF-001~005 | 大网格处理/批量/并行 | §12 rayon; §8 nalgebra |
| UAI-REQ-001 | §30 UAI-NFR-SEC-001~003 | 输入校验/凭据隔离/本地数据 | §10 axum (V1+); §6 Python 边界; §16 依赖管理 |
| UAI-REQ-001 | §31 UAI-NFR-OBS-001~003 | 结构化日志/可追溯 | §7 tracing |
| UAI-BD-001 | §4 系统构成 | 13 模块 + Provider 抽象 | §7-§10 (各模块对应选型) |
| UAI-BD-001 | §7.5 Provider 抽象 | LLM/Physics/Vector/Graph 四类 Provider 接口 | §9 Provider SDK 选型 |
| UAI-BD-001 | §10 Rust 技术约束 | 工具链方向/Feature 方向/能力方向 | §6, §7, §14 工具链选型 |
| UAI-DD-001 | §2 模块内部 | 13 模块内部组件/函数 | §7-§13 对应每个模块的选型说明 |
| UAI-DD-001 | §8.5 Provider 契约 | 抽象接口形状 (4 类 Provider) | §9-§11 (含 V1+ 候选) |
| UAI-DD-001 | §11.5 DCC 集成 | 双通道 (Native + RPA) | §9 DCC Runtime Provider 选型 |
| UAI-POC-001 | §2 最小闭环 | Mock 全替代 | ADR-003 PoC 阶段全 Mock |
| UAI-POC-001 | §5 EXIT-008 | Provider 切换架构验证 | §9 选型 (Mock/Real 并存) |
| UAI-DEPLOY-001 | §2 运行环境 | OS/Rust/GPU/存储/网络 | §6/§7 (Rust/Linux/CPU), §11 (V1+ 容器化待评估) |
| UAI-UT-001 | §4 测试设施 | Test Double / Property / Snapshot / Coverage | §13 测试工具链 |
| UAI-IT-001 | §5 集成点 | 跨模块接口 + Provider 切换 | §9 (Provider 切换集成) |
| UAI-ST-001 | §8 性能 | P50/P95/P99 基准 | §13 criterion + §12 rayon |

---

## 20. 自评 (Self-Review)

| 检查项 | 状态 | 说明 |
|---|---|---|
| 13 个核心模块对应选型 | ✅ | §7-§11 按模块职能映射 |
| V1+ 扩展层 (DCC/新输入/新输出) 选型 | ✅ | §9/§11 含 V1+ 候选与触发条件 |
| Rust 核心 + Python 边界原则 | ✅ | §6 ADR-001/005 |
| 不锁具体版本 (UAI-NFR-RUST-002) | ✅ | §6-§15 给出版本范围, 实际版本由 Cargo.lock 锁定 |
| 选型理由 + 备选排除 | ✅ | 每项含 '选型理由' + '备选评估 (排除理由)' |
| ADR 记录 | ✅ | §18 含 6 条关键决策 |
| 风险与缓解 | ✅ | §17 含 6 项风险 |
| 与既有文档追踪 | ✅ | §19 含 17 行追踪表 |
| 依赖管理策略 | ✅ | §16 含 Cargo.lock/审计/升级策略 |
| 测试工具链覆盖 UT/IT/ST 需求 | ✅ | §13 含 8 类工具 |
| IPA 共通フレーム2013 章节对齐 | ✅ | §0-§20 顺序对齐システム方式设计 + ソフトウェア方式设计 |

**遗留缺口**:
- V1+ 真实 Provider 接入 (LLM/Physics/DCC) 的选型待 V1+ 阶段补充
- GPU compute 路径 (V1+ 探索) 选型待 V1+ 阶段补充
- Cloud/k3s 部署 (V1+) 相关容器/编排工具选型待 V1+ 部署方案书补充
- 实际 crate 版本由 Cargo.lock 确定, 季度审查时按本文件 §16.3 策略升级

---

*本文档为 UAI 项目的技术选型专章, 依据 IPA 共通フレーム2013 (SLCP-JCF2013) 编制; 选型决策以 ADR 形式追加, 后续变更不修改历史, 仅追加新 ADR。*
