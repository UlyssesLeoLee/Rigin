# Rigin

## Universal Articulation Intelligence（UAI）

Rigin 是 **Universal Articulation Intelligence** 项目的代码与文档仓库。该系统的目标不是又一个模板匹配式的 Auto-Rigging 工具，而是让机器理解任意三维对象由哪些结构组成、这些结构如何连接、哪些部分能够发生相对运动、为什么能够如此运动，并最终将这种理解转换为可执行的 Rig。

核心问题不是"骨头应该放在哪里"，而是：

> 一个三维结构应该如何拆分、如何连接、如何运动？

系统综合 Geometry、Topology、Motion、Semantics、Physics 与历史结构知识，推导出结构证据、结构拆分、关节假设、Universal Rig 表示，并经物理验证闭环形成可自我修正的 Rig 结果；Skeleton 只是最终输出形式之一。

系统核心运行时以 **Rust** 为主，仅在 AI 推理/训练适配层等边界场景按需引入 Python（作为隔离适配层，不承载核心领域逻辑）。

---

## 当前实现状态（诚实声明）

> **本节是本 README 最重要的部分。** 项目文档是按 IPA 阶段完整编制的（需求 → 基本设计 → 详细设计 → PoC），
> 因此**文档里描述的是一个完整系统，而代码目前只实现了其中一小部分**。
> 下面这张表是代码现状，与文档的"完整设计"是两回事 —— 引用能力时请以本节为准。
>
> 权威台账：**[《Universal Articulation Intelligence 实现状态台账》](docs/00-project-mgmt/UAI-Implementation-Status.md)**（`UAI-IMPL-001`）。
> 该台账逐条给出「能力 ⇒ 状态 ⇒ 证据（测试名或 `file:line`）」，并规定**"已实现必实证"**：没有 git / 测试实证的能力不得标记为已实现。

### ✅ 已经能用的（基线 commit `d31549e`）

| 能力 | 说明 | 验证方式 |
|---|---|---|
| OBJ 解析 | 解析 Wavefront OBJ，**仅支持三角面** | `cargo run -p uai-cli -- parse tests/fixtures/cube.obj` |
| 几何计算 | 顶点/三角形计数、AABB（体积/中心/半边长/包含判定） | 同上命令输出 AABB |
| 网格校验 | 检出退化三角面、重复顶点，返回结构化警告 | `cargo run -p uai-cli -- validate tests/fixtures/degenerate.obj` |
| 退化面过滤 | `Mesh::filter_degenerate` 剔除退化面 | `UAI-UT-CASE-205` |
| 统一错误契约 | 8 个错误变体，`code()` / `category()` 可枚举 | `UAI-UT-CASE-208`~`-211` |
| 日志初始化 | `tracing` subscriber 初始化 | `observability::init()` |

### ❌ 还不存在的（文档已设计，代码未实装）

| 能力 | 现状 | 证据 |
|---|---|---|
| Pipeline 编排 | `run_pipeline` 无条件返回 `EmptyMesh` 错误 | `uai-core/src/pipeline.rs:25-32` |
| 拓扑 / 区域划分 | `topology.rs` 无任何 pub 项 | `UAI-Implementation-Status.md` §3 |
| 结构证据生成 | `evidence.rs` 无任何 pub 项 | 同上 |
| 关节假设 / DOF | `joint.rs` 无任何 pub 项 | 同上 |
| 骨架组装 | 只有 3 字段的 `RigOutput` 占位 struct | `uai-core/src/skeleton.rs:12-21` |
| 4 个 Provider trait | `providers.rs` 全文 10 行，0 个 pub 项 | `uai-core/src/providers.rs` |
| 4 个 Mock Provider | `uai-mock-providers` 全文 16 行，0 个 pub 项 | `uai-mock-providers/src/lib.rs` |
| n-gon（四边形面）解析 | 解析器只接受三角面，4 索引面直接报错 | `uai-core/src/mesh.rs:429-438` |

> **关于 `rig` 子命令**：`uai-cli` 当前**只有** `parse` 与 `validate` 两个子命令。
> `rig <path> [--json] [--seed N] [--dihedral-deg D]` 正在由 pipeline lane 开发中，
> **在本轮合入前不可用**。请勿在文档或脚本中依赖它。

### PoC 退出准则：未达成

`uai-core/src/lib.rs` 写明"AC-01（结构证据生成）通过即视为 PoC 阶段退出"。
`evidence.rs` 目前没有任何生产代码，**AC-01 未达成**。该退出准则描述的是目标，不是现状。

---

## 构建与测试

### ⚠️ 本机 `CARGO_HOME` 注意事项

本仓库的 Rust 工具链**不在系统 `PATH` 上**。在非交互式 shell（CI 脚本、agent 环境）中，
`cargo` / `rustc` 默认不可见，必须先补 `PATH`：

```powershell
$env:PATH="E:\DevCache\cargo\bin;$env:PATH"
```

已验证的工具链基线（与 `rust-toolchain.toml` 的 `channel = "1.98"` 一致）：

| 组件 | 版本 |
|---|---|
| `cargo` | 1.98.0 (797e8a9bc 2026-08-05) |
| `rustc` | 1.98.0 (88d9e12ae 2026-08-18) |
| toolchain | `1.98-x86_64-pc-windows-msvc` |

### 常用命令

```bash
# 编译整个 workspace
cargo build --workspace

# 跑全部测试（34 个 uai-core 单测 + 30 个跨 crate 集成测试）
cargo test --workspace --no-fail-fast

# 只跑跨 crate 集成测试
cargo test -p uai-tests

# 门禁：CI 以 warnings-as-errors 运行 clippy 与 rustfmt
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

> **测试夹具路径约定**：`cargo test` 把测试进程的 CWD 设为**包根目录**（`uai-tests/`），
> 而夹具在 **workspace 根**的 `tests/fixtures/`。因此测试中用 `../tests/fixtures/<name>` 解析。
> 该约定由 `UAI-UT-CASE-203` 显式断言，不是假设。

### 已知 CI 问题（⚠️ 门禁当前为红）

1. **工具链分裂**：`.github/workflows/ci.yml` 的 3 个 job（lint / test / build）全部 pin 在
   `dtolnay/rust-toolchain@1.89.0`，与本仓锁定的 1.98 冲突（`ci.yml:20` / `:32` / `:42`）。
   登记为 `RGS-SPEC-P0P1-FIX.md` G-02。

2. **clippy 门禁在基线即为红**（2026-10-02 实测，基线 `d31549e`）：
   ```
   cargo clippy --workspace --all-targets --all-features -- -D warnings
   → could not compile `uai-core` (lib)      due to 37 previous errors
   → could not compile `uai-core` (lib test) due to 101 previous errors
   exit = 101
   ```
   绝大多数命中在 `uai-core` 的**测试模块**内（`doc_markdown` / `unreadable_literal` /
   `uninlined_format_args` / `match_same_arms` / `cast_precision_loss` 等）。
   由于 `--all-targets` 会连带 lint 路径依赖，**只要 `uai-core` 红，workspace 门禁就红**。

   `uai-tests` 自身已通过该门禁（`--no-deps` 隔离验证 exit=0）。详见
   [实现状态台账 §5.10](docs/00-project-mgmt/UAI-Implementation-Status.md)。

> 提交代码前请至少保证**自己改动的 crate** 门禁为绿：
> `cargo clippy -p <你的crate> --all-targets --no-deps -- -D warnings`

---

## 仓库结构

```
rigin/
├── uai-core/            ← 核心领域逻辑 (mesh / error / pipeline / topology / ...)
├── uai-mock-providers/  ← Mock Provider 实现（当前为空壳，见上文）
├── uai-cli/             ← CLI (parse / validate)
├── uai-tests/           ← 跨 crate 集成测试
├── tests/fixtures/      ← OBJ 测试夹具
├── docs/                ← IPA 阶段化文档树（见下）
└── RGS-SPEC-P0P1-FIX.md ← P0/P1 闭环报告 + 已知缺口台账 (§5)
```

## 项目文档

本项目遵循「需求定义 → 基本设计 → 详细设计 → PoC / 实装」的阶段化流程，文档结构**严格遵照日本 IPA（情報処理推進機構）共通フレーム2013 (SLCP-JCF2013) 编制**，每份文档均含：

- **文档管理信息 (§0)**: 改订履历 / 承認体系 / 参照文档 / 用語集位置 / 适用范围（5 子节标准）
- **目的 (§1)** / **对象范围 (§2)** / **用语定义 (§3)** / **前提条件·制約条件 (§4)**
- 主体内容按各过程成果物标准章节组织（依文档类型不同）
- **追踪矩阵** (需求 ↔ 设计 ↔ 实现 / UC / KPI / 风险)
- **自评 + IPA 合规补充**（末尾，含 IPA 自评表与章节顺序映射）

每份文档同时保留原 §N 编号以维持跨文档交叉引用；新插入的 IPA 必要小节（前/制约/仮设/IPA 自评）以「补充」形式追加于文档末尾，避免破坏既有的 §N 引用链。

| 阶段 | 文档 | 说明 |
|---|---|---|
| 需求定义 | [《Universal Articulation Intelligence 需求定义书》](docs/01-requirements/UAI-Requirements-Definition.md) | 定义需求边界、用户场景、功能/非功能需求、数据/接口需求、验收标准、风险与约束，并附需求成熟度自审 |
| 基本设计 | [《Universal Articulation Intelligence 基本设计书》](docs/02-basic-design/UAI-Basic-Design.md) | 定义系统构成、模块划分与职责、数据概念模型、外部接口契约、核心处理流程与非功能设计方针 |
| 详细设计 | [《Universal Articulation Intelligence 详细设计书》](docs/03-detailed-design/UAI-Detailed-Design.md) | 定义模块内部构造、字段级数据结构、字段级接口契约、处理时序、算法设计方针、错误码体系，并包含面向常规 3D 软件的通用 DCC / RPA 式集成层设计 |

### 详细设计子阶段文档 (Phase 42-52)

详细设计书的 11 个子阶段（42-52）已拆分为 6 份独立子文档，便于 PoC 实施时按子阶段参考。

| 文档 | 子阶段 | 用途 | 大小 |
|---|---|---|---|
| [《程序结构设计》](docs/03-detailed-design/UAI-Program-Structure-Design.md) (`UAI-PROG-001`) | 42 | 13 模块依赖 + 调用图 + 生命周期 | 12.2KB |
| [《类层次设计》](docs/03-detailed-design/UAI-Class-Hierarchy-Design.md) (`UAI-CLASS-001`) | 44 | 类型继承 + Provider trait + 不变量 | 17.5KB |
| [《逻辑设计》](docs/03-detailed-design/UAI-Logic-Design.md) (`UAI-LOGIC-001`) | 45 | 15 个核心算法伪代码 + 复杂度 | 20.2KB |
| [《API 详细设计》](docs/03-detailed-design/UAI-API-Reference.md) (`UAI-API-001`) | 46 | Rust trait 签名 + 使用示例 | 13.8KB |
| [《DB 详细设计》](docs/03-detailed-design/UAI-DB-Detailed-Design.md) (`UAI-DB-001`) | 47 | 内存表示 + 序列化 + 索引 | 13.3KB |
| [《日志设计》](docs/03-detailed-design/UAI-Log-Design.md) (`UAI-LOG-001`) | 51 | 日志级别 + JSON 格式 + tracing 配置 | 11.1KB |

四份正式设计文档之间以唯一编号（`UAI-FR-*` / `UAI-BD-*` / `UAI-DD-*` 等）互相追踪，详见各文档末尾的追踪矩阵章节。

### 技术选型文档

为补足需求定义 §32 与基本设计 §10 中给出的技术约束（Rust 为主要语言、跨引擎嵌入、性能预算等），提供一份独立、可执行的技术选型基线：覆盖核心语言、运行时、几何/拓扑/数学库、物理 Provider、知识库 Provider、HTTP/RPC、并行、测试工具链、CI/CD、文档与依赖治理，共 10 个技术组，配套 6 项 ADR 与 R-TECH-01~06 风险登记。

| 文档 | 范围 | 关键产物 |
|---|---|---|
| [《Universal Articulation Intelligence 技术选型书》](docs/02-basic-design/UAI-Technology-Selection.md) (`UAI-TECH-001`) | 10 个技术组 + 6 项 ADR + 6 项风险 + Cargo.lock 策略 | 21 章节, ADR-001~006 |

### 实施前 QA 清单

PoC 启动（`cargo new`）前的最后关卡 — 由实施方（AI Coding Agent / 工程师）把所有"未想清楚"的事项显式列出，按状态分类、附默认值、关联上游设计文档。**P 项未归零禁止动工**。

| 文档 | 状态分布 | 用途 |
|---|---|---|
| [《实施前 QA 清单》](docs/04-poc-plan/UAI-Pre-Implementation-QA.md) (`UAI-PREIMPL-QA-001`) | 50 项：16 P（待确认）+ 34 D（默认采用）+ 0 ✓ | 阻塞项 triage、默认值复核、PoC 范围收口 |

### 项目工作流总览

把 IPA 共通フレーム2013 (SLCP-JCF2013) 的 **15 大阶段 / 150 子阶段**作为单一参考基线，映射到 UAI 项目的 11 份文档。回答三个核心问题：**现在在哪一阶段、下一步做什么、哪份 UAI 文档定义了细节**。

| 文档 | 覆盖范围 | 关键产物 |
|---|---|---|
| [《项目工作流总览》](docs/00-project-mgmt/UAI-Project-Workflow.md) (`UAI-WORKFLOW-001`) | 150 子阶段 + PoC P1–P9 路径 + 阶段门禁 + 跨阶段追踪 | 26 章节, 157 阶段行, ✅/🟡/⏳ 三态覆盖 |

### 综合管理文档（横切）

项目级元文档：跨阶段贯穿，提供单一视图、规范、追踪、变更管理、流程模板。

| 文档 | 用途 | 状态 |
|---|---|---|
| **[《实现状态台账》](docs/00-project-mgmt/UAI-Implementation-Status.md) (`UAI-IMPL-001`)** | **能力 ⇒ 状态 ⇒ 证据 唯一真源；"已实现必实证" 判定规则；9 个空测试 / pipeline 桩 / CI 分裂等 9 项虚高声明** | ✅ 权威源 |
| [《架构决策记录》](docs/02-basic-design/UAI-Architecture-Decision-Records.md) (`UAI-ADR-001`) | 6 项已锁定 ADR + 新增模板 | ✅ |
| [《风险登记册》](docs/00-project-mgmt/UAI-Risk-Register.md) (`UAI-RISK-001`) | 整合 10 份文档 30 条风险 | ✅ |
| [《数据字典》](docs/03-detailed-design/UAI-Data-Dictionary.md) (`UAI-DICT-001`) | 8 大类 30 个核心类型 + 字段级定义 | ✅ |
| [《错误码目录》](docs/03-detailed-design/UAI-Error-Code-Catalog.md) (`UAI-ERR-001`) | 30+ 错误码 / 6 大类 / 恢复策略 | ✅ |
| [《编码规范》](docs/04-poc-plan/UAI-Coding-Standards.md) (`UAI-CODE-001`) | Rust 编码规范 9 类 30+ 规则 + CI 门禁 | ✅ |
| [《CI/CD 流水线规格》](docs/04-poc-plan/UAI-CI-CD-Pipeline.md) (`UAI-CICD-001`) | 4 触发器 + 8 阶段 + 完整 YAML | ✅ |
| [《品质管理计划》](docs/00-project-mgmt/UAI-Quality-Plan.md) (`UAI-QA-001`) | 阶段门禁 + 缺陷管理 + 评审流程 | ✅ |
| [《变更日志》](docs/00-project-mgmt/UAI-Changelog.md) (`UAI-CHANGELOG-001`) | Keep a Changelog 规范 + SemVer | ✅ |
| [《文档总目录》](docs/00-project-mgmt/UAI-Documents-Inventory.md) (`UAI-INV-001`) | 31 份文档元数据索引 | ✅ |
| [《状态报告模板》](docs/00-project-mgmt/UAI-Status-Report-Template.md) (`UAI-STATUS-001`) | 周报/月报/阶段/事件报告 | ✅ 模板 |
| [《会议纪要模板》](docs/00-project-mgmt/UAI-Meeting-Minutes-Template.md) (`UAI-MEETING-001`) | 评审/决策/进度/月度/临时会议 | ✅ 模板 |
| [《复盘报告模板》](docs/00-project-mgmt/UAI-Retrospective-Template.md) (`UAI-RETRO-001`) | 迭代/阶段/项目/事件复盘 | ✅ 模板 |
| [《变更与课题管理》](docs/00-project-mgmt/UAI-Change-and-Issue-Log.md) (`UAI-CHANGE-001`) | 变更申请 + 课题管理 (GitHub Issues 集成) | ✅ 模板 |
| [《项目章程》](docs/00-project-mgmt/UAI-Project-Charter.md) (`UAI-CHARTER-001`) | V1+ 客户方项目章程模板 | ⏳ V1+ |
| [《UAT 计划》](docs/00-project-mgmt/UAI-UAT-Plan.md) (`UAI-UAT-001`) | V1+ 用户验收测试计划 | ⏳ V1+ |
| [《项目终结报告》](docs/00-project-mgmt/UAI-Project-Closure-Report.md) (`UAI-CLOSURE-001`) | V1+ 项目终结报告模板 | ⏳ V1+ |
| [《运用操作手册》](docs/05-deployment/UAI-Operations-Runbook.md) (`UAI-OPS-001`) | V1+ 运维手册骨架 | ⏳ V1+ |
| [《迁移计划》](docs/11-migration/UAI-Migration-Plan.md) (`UAI-MIG-001`) | V1+ 迁移计划骨架 | ⏳ V1+ |
| [《维护计划》](docs/12-maintenance/UAI-Maintenance-Plan.md) (`UAI-MNT-001`) | V1+ 维护计划骨架 | ⏳ V1+ |

### PoC 配套文档

三份需求/设计文档确定了系统的完整目标，但直接实现全部 MVP 范围成本过高。以下三份文档定义了一个**范围更小、可最快跑通的"最小闭环"**：核心 Rust 领域逻辑为真实实现，LLM/Physics/Vector/Graph 四类外部依赖全部替换为可配置的 Mock，用于尽早验证架构假设（尤其是 Provider 抽象契约与"Bottleneck ≠ Joint"等核心设计约束），再逐步替换为真实实现。

| 文档 | 说明 |
|---|---|
| [《PoC 最小闭环开发计划书》](docs/04-poc-plan/UAI-PoC-Development-Plan.md) | 定义最小闭环范围、工作分解结构（WBS）、里程碑、退出准则 |
| [《部署方案书》](docs/05-deployment/UAI-Deployment-Plan.md) | 定义 PoC/MVP 阶段的运行环境、进程拓扑、配置管理、构建发布与运维方针 |
| [《UAI Mock 测试项目设计书》](docs/06-mock-testing/UAI-Mock-Test-Project-Design.md) | 定义验证最小闭环所需的 Mock Provider 与测试资产集的需求/基本设计/详细设计 |

### 测试设计文档

三份独立测试设计书按测试金字塔组织，覆盖 V1+ 全范围（含 13 个核心模块 + DCC 集成层 + V1+ 扩展），章节结构严格对齐 IPA `テストプロセス` (4.7/4.8)。

| 文档 | 范围 | 用例规模 |
|---|---|---|
| [《单元测试设计书》](docs/07-ut-test-design/UAI-Unit-Test-Design.md) (`UAI-UT-001`) | 模块内部函数/结构体测试，13 个核心模块 + V1+ 扩展 | 170 条 (UAI-UT-CASE-001~170) |
| [《集成测试设计书》](docs/08-it-test-design/UAI-Integration-Test-Design.md) (`UAI-IT-001`) | 12 个模块间集成点 + Provider 切换 + 错误传播 + 知识库集成 | 92 条 (UAI-IT-CASE-001~092) |
| [《系统测试设计书》](docs/09-st-test-design/UAI-System-Test-Design.md) (`UAI-ST-001`) | 端到端业务场景 + AC-01~08 验收 + 性能/安全/兼容性/可用性 | 38 场景 (含多 Step) |

## 文档阅读顺序

1. 先读《需求定义书》了解系统要解决的问题、边界与验收标准。
2. 再读《基本设计书》了解系统如何在模块层面组织以满足这些需求。
3. 接着读《技术选型书》了解语言、运行时、关键库、Provider、测试工具链与 CI/CD 的具体选型与 ADR 依据（属"系统方式设计 4.3 (技术选定补充)"）。
4. 再读《详细设计书》了解每个模块的内部构造、数据结构与处理细节，以及通用 DCC 集成层的设计方向。
5. 最后读 PoC 配套文档（开发计划 → 部署方案 → Mock 测试项目设计），了解如何以最小成本验证上述设计。
6. 验证阶段配套阅读三份测试设计书（单元 → 集成 → 系统），覆盖 V1+ 全范围的测试用例集。

## 文档目录结构

> 为便于按 §N 精确定位和引用，每份文档**同时保留**了完整的单文件原文，并按章节拆分为独立 md 文件。两个层级互相对应，原文作为单一来源（PDF 导出、跨文档全文检索），拆分文件作为导航与编辑入口。**所有 24 份原文已按 IPA 阶段归类到对应子文件夹**（如 `docs/01-requirements/UAI-Requirements-Definition.md`），与同名拆分文件共存。

```
docs/
├── 00-project-mgmt/         ← 横切：工作流 / 风险 / QA / Changelog / Inventory / Pre-impl-QA
│                                （5 份 UAI 文档 + README 索引）
├── 01-requirements/         ← 需求定义（1 主 + 49 拆分 + README）
├── 02-basic-design/         ← 基本设计（3 主: BD + TECH + ADR + 49 拆分 + README）
│   └── 20-technology-selection/  ← 技术选型拆分子目录（22 个 md）
├── 03-detailed-design/      ← 详细设计 (9 主: DD + DICT + ERR + 6 子阶段 + 16 拆分 + README)
├── 04-poc-plan/             ← PoC 计划 + 实施准备（4 主: POC + CODE + CICD + PREIMPL-QA + 11 拆分 + README）
├── 05-deployment/           ← 部署 + 运用（2 主: DEPLOY + OPS + 10 拆分 + README）
├── 06-mock-testing/         ← Mock 测试项目（1 主 + 6 拆分 + README）
├── 07-ut-test-design/       ← 单元测试设计（1 主 + 16 拆分 + README）
├── 08-it-test-design/       ← 集成测试设计（1 主 + 16 拆分 + README）
├── 09-st-test-design/       ← 系统测试设计（1 主 + 16 拆分 + README）
├── 11-migration/            ← 迁移计划（V1+ 骨架 + README）
└── 12-maintenance/          ← 维护计划（V1+ 骨架 + README）
```

> **总览**: 24 份 UAI 文档 / 12 个子文件夹 / ~200 个拆分文件 / ~660KB。详见 `docs/00-project-mgmt/UAI-Documents-Inventory.md`。

每个子目录的 `README.md` 是该阶段的文档清单（含 UAI 文档 + 拆分文件 + IPA 阶段映射）。每个拆分文件的头部包含「来源文档 / 上一节 / 下一节」导航，可在文件间串联阅读。

拆分由 `scripts/split_docs.py` 与 `scripts/generate_index.py` 一键生成（幂等，可重跑）。如需在原文上修订后重新拆分：

```bash
python scripts/split_docs.py        # 重新按 ## 拆分
python scripts/generate_index.py    # 重新生成各目录 README 索引
```

## 项目状态

**当前处于 PoC 实装早期（2026-10-02）**。

- ✅ **文档阶段已完成**：需求定义 → 基本设计 → 详细设计 → PoC 计划 → 部署方案 → Mock 测试设计，
  24 份 UAI 原文 + ~200 份拆分文件，遵循 IPA 共通フレーム2013 (SLCP-JCF2013)。
- ✅ **代码已开工**：Rust workspace 5 crate 全部存在并可编译；
  `mesh`（OBJ 解析 / 几何 / 校验 / 过滤）与 `error`（8 变体统一错误契约）为**真实实现并有测试覆盖**；
  测试合计 64 项（`uai-core` 34 + `uai-tests` 30）全绿。
- ⚠️ **核心算法尚未实装**：`topology` / `evidence` / `joint` / `skeleton` / `pipeline` / `providers`
  当前均为空壳或桩，pipeline 编排与 4 个 Provider 正在开发。
- ⚠️ **已知缺口 13 项**，见 [`RGS-SPEC-P0P1-FIX.md` §5](RGS-SPEC-P0P1-FIX.md) 与
  [实现状态台账](docs/00-project-mgmt/UAI-Implementation-Status.md)。

> **请勿引用旧版描述**："尚未进入代码实现阶段"的说法已失效。
> 判定任何能力是否可用，一律以本文「当前实现状态」一节和实现状态台账为准。
