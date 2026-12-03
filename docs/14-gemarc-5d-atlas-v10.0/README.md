# Universal GemArc 5D Design Atlas v10.0 — 设计资料集入口

> 🔗 **参考链接（置于最顶部）**
>
> | 槽位 | 值 | 状态 |
> |---|---|---|
> | `reference_github_repositories[].url` | `""` | ⏭ 自动跳过 |
> | `project_input.website_url` | `""` | ⏭ 自动跳过 |
> | `project_input.target_git_repositories[]` | `[]` | ⏭ 自动跳过 |
> | `project_input.files_and_designs[]` | `[]` | ⏭ 自动跳过 |
> | `additional_reference_urls[]` | `[]` | ⏭ 自动跳过 |
> | `reference_look_and_feel.path` / `.url` | `""` / `""` | ⏭ 自动跳过 |
> | **外部参考合计** | **0 条** | — |
>
> 本轮**唯一真实来源**是本地工程 `D:\Rigin`（本工作区），已按角色读取并逐条取证 →
> [`00-source/Source-and-Revision-Ledger.md`](00-source/Source-and-Revision-Ledger.md)

**文档 ID**：`G5D10-INV-000` ｜ **版本**：v10.0 ｜ **作成日**：2026-10-22 ｜ **作者**：Mavis

**本资料集目的**：把 Universal GemArc 5D Design Atlas v10.0 规格翻译成**可执行、可审查的设计资料**，并且**每一句状态描述都对应真实取证**（源码路径+行号、revision、文档版本），不把设计意图写成实现事实。

---

## 0. 结论先行

| 项目 | 真实状态 | 依据 |
|---|---|---|
| 图集本体 `index.html` | **NOT_BUILT** | 本轮未构建；v10 `hard_fail` 首条即「缺 index.html」 |
| 外部参考来源 | **0 条** | 所有 URL/路径为空字符串，按规则跳过 |
| 真实目标工程 | **Rigin / UAI**（Rust workspace） | `origin https://github.com/UlyssesLeoLee/Rigin.git` |
| 取证 revision | `d31549e986f0ed721940cb481b63bab2638707ec`（`main`） | §来源台账 |
| 代码规模真值 | **13 个 .rs / 2808 行**（`uai-core` 1777 行占 63.3%） | 排除 `.target-baseline` 构建产物后统计（2026-10-24 调优后） |
| 设计规模真值 | **UAI 原有 232 份 md / 1,389,818 字节 / 72 个 UAI 文档 ID** | `docs/` 排除 `docs/13-`、`docs/14-` 实测；`docs/` 全量 **270 份 / 1,672,664 字节** |
| 13 个设计功能中真正落地的 | **2 项**（FUNC-012 CLI、FUNC-013 Ingestion） | [0D 判定表](00-source/0D-Existence-Assessment.md) |
| 测试可执行性 | **PASS（TestTrace 已取得）** | `cargo 1.98.0` 在 PATH 外固定路径；`cargo test --workspace --offline` → **51 passed / 0 failed / 9 ignored** |
| 测试函数真实性 | 51 个 `#[test]`；9 个占位用例已标 `#[ignore]`，**不再虚增 passed 分子** | [实现门禁审计](00-source/Implementation-Gate-Audit.md) |
| 本资料集规模 | **23 份文档** | 本目录实测 |
| 维度依赖 | **1D→2D→3D→4D→5D 单向链**，5/5 维度已声明上游 | [依赖契约](04-dimensions/Dimension-Dependency-Contract.md) |
| 2D 流程动画 | **规格已定义（扩展项）**，实现状态 `NOT_BUILT` | [D2 流程动画](04-dimensions/D2-Process-Animation.md) |

> 📌 **本资料集不声称任何图集功能已实现。** 它交付的是 v10 的设计规格 + Rigin 的真实状态底账。
> 详见 [`QA_FINAL.md`](QA_FINAL.md)（判定 `NOT_BUILT`）与 [`ADVERSARIAL_AUDIT.md`](ADVERSARIAL_AUDIT.md)。

---

## 1. 「5D」定义（v10 口径，已取代 v9 口径）

v10 的 5D 是**信息表达维度**，不是「借用维度」。定义如下：

| 维度 | 名称 | 定义 | 导航形态 |
|---|---|---|---|
| **0D** | 存在性门禁 | 有／无／未知判定 | **无独立页面**，只做门禁与标记 |
| **1D** | Prompt 空间 | 提示词而非图；生成/编辑/校验/复制/导出/版本差分/证据链接 | 独立工作区 |
| **2D** | 全元素无限画布 + 专业工程图 | 需求、屏幕、模块、服务、数据、边、事件、Case、证据、任务；14 种 UML/ER/BPMN 等独立图窗 | 无限画布 + 可拆浮动图窗 |
| **3D** | 空间图论 | System→Building→Floor→Room→Node/Edge 的真实三维工程图论空间 | Three.js 场景 + 检查器 |
| **4D** | 动态 Case | 同一 3D 上以逻辑时间驱动 Normal/Abnormal/Retry/Compensation 等 Case | 同一场景 + 底部时间轴 |
| **5D** | 因果实验 | 干预模块/规则/延迟/重试/注入故障/插入元素，A/B 分支与首次分歧解释 | 同一 3D + 同步分屏 / 分支时间轴 |
| **Prototype** | 多标签原型工作区 | Konva.js 编辑 + 真实 DOM 可操作预览 | **独立工作区，不是第六维** |

**View 独立性**：Logical / Development / Process / Deployment / Data / Security / Operations 等 View 与 1D–5D 表达维度**正交**，不构成新维度。

> ⚠️ **v9 口径（布局/色彩/交互/工程模型/技术方案）已废止**，仅作历史保留 →
> [`../13-gemarc-5d-atlas-v9.0/`](../13-gemarc-5d-atlas-v9.0/README.md)（顶部已标 SUPERSEDED）。

---

## 2. 目录索引

| 序号 | 文件 | 语言 | 内容 |
|---|---|---|---|
| 00 | [`00-source/Source-and-Revision-Ledger.md`](00-source/Source-and-Revision-Ledger.md) | ja-JP | 真实来源登记、revision、工作树、capture 清单、证据种类可用性 |
| 00 | [`00-source/0D-Existence-Assessment.md`](00-source/0D-Existence-Assessment.md) | ja-JP | 13 个设计功能逐项存在性判定（Present/Absent/Unknown）+ 取证 |
| 00 | [`00-source/Implementation-Gate-Audit.md`](00-source/Implementation-Gate-Audit.md) | ja-JP | Implemented/Designed/Inferred/Absent 门禁审计、测试真实性、工具链缺失 |
| 01 | [`01-input/Input-Profile.md`](01-input/Input-Profile.md) | ja-JP | 输入画像：`project_input` 与 `product_to_design` **11 项**、空输入时的运行模式判定 |
| 01 | [`01-requirements/Requirement-Contract-and-Trace.md`](01-requirements/Requirement-Contract-and-Trace.md) | ja-JP | requirement_contract 字段、trace_chain、与 UAI-REQ-001 的真实衔接 |
| 02 | [`02-ia/Information-Placement-Matrix.md`](02-ia/Information-Placement-Matrix.md) | ja-JP | 信息放置矩阵（v10 真源矩阵的文档侧） |
| 03 | [`03-model/Canonical-Engineering-Model.md`](03-model/Canonical-Engineering-Model.md) | ja-JP | 22 类记录、Node/Edge 字段、图查询 API、7 个分离模型 |
| 04 | [`04-dimensions/D1-Prompt.md`](04-dimensions/D1-Prompt.md) | ja-JP | 1D 规格、Schema、动作、校验规则 |
| 04 | [`04-dimensions/D2-Canvas-and-Diagrams.md`](04-dimensions/D2-Canvas-and-Diagrams.md) | ja-JP | 无限画布 + 14 图种语义与渲染分派 |
| 04 | [`04-dimensions/D3-Spatial-Graph.md`](04-dimensions/D3-Spatial-Graph.md) | ja-JP | 左手系坐标、语义层级、宝石形状、标签与拾取 |
| 04 | [`04-dimensions/D4-Dynamic-Cases.md`](04-dimensions/D4-Dynamic-Cases.md) | ja-JP | 离散事件引擎、`cases` 9 种与 `scenarios` 14 种、确定性要求 |
| 04 | [`04-dimensions/D5-Causal-Lab.md`](04-dimensions/D5-Causal-Lab.md) | ja-JP | 干预操作、分支执行、因果解释字段 |
| 04 | [`04-dimensions/Dimension-Dependency-Contract.md`](04-dimensions/Dimension-Dependency-Contract.md) | ja-JP | **维度依赖契约**：1D→2D→3D→4D→5D 单向链、上游未成立时的 `BLOCKED`/`DEGRADED` 行为 |
| 04 | [`04-dimensions/D2-Process-Animation.md`](04-dimensions/D2-Process-Animation.md) | ja-JP | **2D 流程动画**（规格扩展）：模型驱动演示脚本、分层披露、认知负荷指标、Reduced Motion 等价文本 |
| 05 | [`05-prototype/Prototype-Workbench.md`](05-prototype/Prototype-Workbench.md) | ja-JP | Konva 编辑器 + 真实 DOM 预览 + Action DSL |
| 06 | [`06-truth/Truth-and-Source-Guard.md`](06-truth/Truth-and-Source-Guard.md) | ja-JP | do_not_borrow、implementation_gate、安全、Hypothetical 标注 |
| 07 | [`07-delivery/Artifact-Contract-and-Build-Phases.md`](07-delivery/Artifact-Contract-and-Build-Phases.md) | ja-JP | 必需产物清单、便携 HTML 约束、P1–P6 阶段 |
| 08 | [`08-governance/Task-Scope-and-Git-Governance.md`](08-governance/Task-Scope-and-Git-Governance.md) | ja-JP | task_scope、git_governance、未授权行为清单 |
| 09 | [`09-design-system/Design-System-Contract.md`](09-design-system/Design-System-Contract.md) | ja-JP | 设计令牌、布局契约、动效、无障碍、响应式目标 |
| 10 | [`10-handoff/Technology-Standard-and-AI-Handoff.md`](10-handoff/Technology-Standard-and-AI-Handoff.md) | ja-JP | `priority` P0–P5、角色分离、`technology_standard`（16 库 + 4 冲突规则）、IPA 正式设计 18 类、交接契约 20 类、`ai_handoff` |
| QA | [`QA_FINAL.md`](QA_FINAL.md) | zh-CN | 真实 QA 判定（含 NOT_TESTED / BLOCKED / GAP 分类） |
| QA | [`ADVERSARIAL_AUDIT.md`](ADVERSARIAL_AUDIT.md) | zh-CN | 只读对抗复审：v10 13 项攻击面 + 本资料集自身缺陷 |
| QA | [`BACKLOG.md`](BACKLOG.md) | zh-CN | 未决项台账 |

---

## 3. 本轮**未**产出（明示）

| v10 必需产物 | 状态 | 原因 |
|---|---|---|
| `index.html` | **NOT_BUILT** | 本轮范围为资料升版 + 取证；未进入 P2 编码 |
| `dist/index.html` | **NOT_BUILT** | 同上 |
| `src/`、`models/` 12 份（11 json + 1 yaml）、`design-system/*` | **NOT_BUILT** | 同上 |
| `tests/e2e/`、`tests/unit/` | **NOT_BUILT** | 本机无 Rust 工具链；且 P2 前无图集可测 |
| `docs/ja-JP/`（IPA 正式书） | **NOT_BUILT** | 本资料集为设计规格侧，正式书随图集产出 |
| `AI_IMPLEMENTATION_HANDOFF.md` | **NOT_BUILT** | 依赖模型实体，模型未建 |

---

## 4. 阅读顺序

1. **想确认真相** → [来源台账](00-source/Source-and-Revision-Ledger.md) → [0D 判定](00-source/0D-Existence-Assessment.md) → [门禁审计](00-source/Implementation-Gate-Audit.md)
2. **想评审设计** → [信息放置](02-ia/Information-Placement-Matrix.md) → [工程模型](03-model/Canonical-Engineering-Model.md) → D1…D5 → [原型工作区](05-prototype/Prototype-Workbench.md)
3. **想开工实现** → [依赖契约](04-dimensions/Dimension-Dependency-Contract.md) → [产物契约](07-delivery/Artifact-Contract-and-Build-Phases.md) → [技术标准与交接](10-handoff/Technology-Standard-and-AI-Handoff.md) → [任务边界](08-governance/Task-Scope-and-Git-Governance.md) → [真值守卫](06-truth/Truth-and-Source-Guard.md)
4. **想验收** → [QA_FINAL](QA_FINAL.md) → [对抗复审](ADVERSARIAL_AUDIT.md) → [BACKLOG](BACKLOG.md)