# Universal GemArc 5D Design Atlas v9.0 — 设计资料集入口

> ⛔ **SUPERSEDED（已废止，2026-10-22）**
>
> 本资料集采用的 **5D = 借用维度（布局/色彩/交互/工程模型模式/合法复用技术方案）** 口径，
> 已被 **v10.0 口径取代**：v10 的 5D 是**信息表达维度**
> （0D 存在性门禁 → 1D Prompt → 2D 无限画布+专业工程图 → 3D 空间图论 → 4D 动态 Case → 5D 因果实验，
> 外加独立 Prototype 工作区）。
>
> 本套文档**仅作历史保留**，不作为当前设计依据。当前依据 →
> [`../14-gemarc-5d-atlas-v10.0/README.md`](../14-gemarc-5d-atlas-v10.0/README.md)。
> 保留原因：v10 的 `change_control` 禁止"临时的多轮冲突追加"，但历史口径需要可追溯，不得直接删除。

---

> 🔗 **参考链接（置于最顶部）**
>
> | 槽位 | 值 | 状态 |
> |---|---|---|
> | `reference_github_repositories[].url` | `""` | ⏭ 自动跳过 |
> | `project_input.website_url` | `""` | ⏭ 自动跳过 |
> | `additional_reference_urls[]` | `[]` | ⏭ 自动跳过 |
> | `reference_look_and_feel.path` | `""` | ⏭ 自动跳过 |
> | `reference_look_and_feel.url` | `""` | ⏭ 自动跳过 |
> | **合计** | **0 条** | — |
>
> 链接解析、角色分配、证据要求见 [`00-reference/GemArc-5D-Reference-Index.md`](00-reference/GemArc-5D-Reference-Index.md)。

**文档 ID**：`G5D-INV-000` ｜ **版本**：v9.0 ｜ **作成日**：2026-10-21 ｜ **作者**：Mavis

**本资料集目的**：把「Universal GemArc 5D Design Atlas v9.0」这份生成规格（spec）翻译成一套**可执行、可验收、可追溯的设计资料**——5 个维度的抽取规则、卡片样式、边界守卫、输出契约、治理边界、语言矩阵与 QA 报告。

**适用读者**：设计系统负责人、架构师、前端/交互设计、评审委员会、后续执行图集构建（index.html / dist）的人。

---

## 1. 「5D」是什么（定义依据）

本资料集把 **5D = spec 中 `borrow` 清单的 5 个维度**。依据是 spec 原文的借用项恰好为 5 条，逐条对应：

| 维度 ID | 名称 | spec 出处（`borrow`） | 资料 |
|---|---|---|---|
| **D1** | 布局 Layout | `reference_github_repositories.borrow[0]`「布局」 | [`02-dimensions/GemArc-5D-D1-Layout.md`](02-dimensions/GemArc-5D-D1-Layout.md) |
| **D2** | 色彩 Color | `borrow[1]`「色彩」 | [`02-dimensions/GemArc-5D-D2-Color.md`](02-dimensions/GemArc-5D-D2-Color.md) |
| **D3** | 交互 Interaction | `borrow[2]`「交互」 | [`02-dimensions/GemArc-5D-D3-Interaction.md`](02-dimensions/GemArc-5D-D3-Interaction.md) |
| **D4** | 工程模型模式 Engineering Model Pattern | `borrow[3]`「工程模型模式」 | [`02-dimensions/GemArc-5D-D4-Engineering-Model-Pattern.md`](02-dimensions/GemArc-5D-D4-Engineering-Model-Pattern.md) |
| **D5** | 可合法复用的技术方案 Legally Reusable Tech Solution | `borrow[4]`「可合法复用的技术方案」 | [`02-dimensions/GemArc-5D-D5-Technology-Solution.md`](02-dimensions/GemArc-5D-D5-Technology-Solution.md) |

`reference_look_and_feel.borrow` 的 4 项（布局／配色／信息层级／交互方式）不新增维度，而是**归并**到既有维度：布局→D1、配色→D2、交互方式→D3、信息层级→作为 D1 的横切观点（配置顺序 + 强调）处理。

> ⚠️ 这是**口径判定**，不是既有事实。若 Ulysses 期望的 5D 是另一套切法（例如「视觉／交互／架构／数据／运维」），需改口径重出 D1–D5，本判定已登记为未决项 [`BACKLOG.md#B-01`](BACKLOG.md)。

---

## 2. 本次运行状态（先看结论）

| 项目 | 值 |
|---|---|
| 参考链接输入 | **0 条**（全部空字符串／空列表） |
| `project_input.summary` / `user_requirements` | 空 |
| `product_to_design` 九个技术栈槽位 | **全空** |
| 图集运行模式 | **INPUT-PENDING（资料待投入）** |
| 借用卡片产出 | **0 张**（无来源可借，规格要求自动跳过，禁止臆造） |
| 本资料集产出 | **方法与样式规格 15 份**（本目录） |
| 未生成的产物 | `index.html` / `dist/`（构建产物，见 [`04-output`](04-output/GemArc-5D-Atlas-Output-Contract.md) §6） |

**关键区分**：本资料集交付的是「图集怎么造」的全部规格，**不是**「已经造好的图集」。因输入为空，本次不产生任何借用卡片；QA 报告的判定是 `INPUT-PENDING`，**不是** `PASS`（见 [`QA_FINAL.md`](QA_FINAL.md)）。

---

## 3. 目录索引

| 序号 | 文件 | 语言 | 内容 |
|---|---|---|---|
| 00 | [`00-reference/GemArc-5D-Reference-Index.md`](00-reference/GemArc-5D-Reference-Index.md) | ja-JP | 参考链接登记、角色分配、解析顺序、证据义务 |
| 01 | [`01-input/GemArc-5D-Input-Profile.md`](01-input/GemArc-5D-Input-Profile.md) | ja-JP | 输入画像、技术栈槽位、空输入时的运行模式判定 |
| 02 | [`02-dimensions/GemArc-5D-D1-Layout.md`](02-dimensions/GemArc-5D-D1-Layout.md) | ja-JP | D1 布局：栅格、密度、信息层级 |
| 02 | [`02-dimensions/GemArc-5D-D2-Color.md`](02-dimensions/GemArc-5D-D2-Color.md) | ja-JP | D2 色彩：语义色板、对比度、明暗主题 |
| 02 | [`02-dimensions/GemArc-5D-D3-Interaction.md`](02-dimensions/GemArc-5D-D3-Interaction.md) | ja-JP | D3 交互：状态机、反馈、可达性 |
| 02 | [`02-dimensions/GemArc-5D-D4-Engineering-Model-Pattern.md`](02-dimensions/GemArc-5D-D4-Engineering-Model-Pattern.md) | ja-JP | D4 工程模型模式：分层、命名、错误与测试模型 |
| 02 | [`02-dimensions/GemArc-5D-D5-Technology-Solution.md`](02-dimensions/GemArc-5D-D5-Technology-Solution.md) | ja-JP | D5 合法复用技术方案：许可证优先、依赖准入 |
| 03 | [`03-guard/GemArc-5D-Borrow-Guard.md`](03-guard/GemArc-5D-Borrow-Guard.md) | ja-JP | 借用边界：禁止借用清单、许可证义务、假设示例标注 |
| 04 | [`04-output/GemArc-5D-Atlas-Output-Contract.md`](04-output/GemArc-5D-Atlas-Output-Contract.md) | ja-JP | 输出契约：目录、入口、版本隔离、离线构建 |
| 05 | [`05-governance/GemArc-5D-Governance-and-Task-Boundary.md`](05-governance/GemArc-5D-Governance-and-Task-Boundary.md) | ja-JP | 任务边界、git 交付、执行环境、治理项 |
| 06 | [`06-i18n/GemArc-5D-Language-Matrix.md`](06-i18n/GemArc-5D-Language-Matrix.md) | ja-JP | 语言矩阵：正式文书 ja-JP、报告 zh-CN、UI zh-CN |
| 90 | [`90-templates/GemArc-5D-Atlas-Card-Templates.md`](90-templates/GemArc-5D-Atlas-Card-Templates.md) | ja-JP | 卡片样式模板（5 维共用头 + 各维专属体） |
| QA | [`QA_FINAL.md`](QA_FINAL.md) | zh-CN | QA 报告（spec `output.report` 指定名） |
| QA | [`BACKLOG.md`](BACKLOG.md) | zh-CN | 未决项台账（`keep_unresolved_in_backlog: true`） |

---

## 4. 阅读顺序

1. **要投料** → [`00-reference`](00-reference/GemArc-5D-Reference-Index.md) + [`01-input`](01-input/GemArc-5D-Input-Profile.md)
2. **要执行抽取** → [`03-guard`](03-guard/GemArc-5D-Borrow-Guard.md)（先读边界）→ D1…D5 → [`90-templates`](90-templates/GemArc-5D-Atlas-Card-Templates.md)
3. **要构建图集产物** → [`04-output`](04-output/GemArc-5D-Atlas-Output-Contract.md) + [`06-i18n`](06-i18n/GemArc-5D-Language-Matrix.md)
4. **要评审** → [`05-governance`](05-governance/GemArc-5D-Governance-and-Task-Boundary.md) + [`QA_FINAL.md`](QA_FINAL.md) + [`BACKLOG.md`](BACKLOG.md)

---

## 5. 本资料集**不**产出什么

- 不产出 `index.html` / `dist/`（spec `task.allow_app_implementation: false`，且本次无来源可渲染）
- 不产出任何目标项目的业务事实、数据库实体、目标 API（spec `do_not_borrow`）
- 不产出 git 分支、commit、push、merge（spec `git_delivery` 四项全 false／空）
- 不产出引用不存在的参考链接（空槽位一律跳过，未决项进 [`BACKLOG.md`](BACKLOG.md)）

> 📌 **与 UAI 文档台账的关系**：本资料集不属于 UAI 项目正式交付物，因此**未**登记进 [`docs/00-project-mgmt/UAI-Documents-Inventory.md`](../00-project-mgmt/UAI-Documents-Inventory.md)（该台账以 `UAI-*` 文档 ID 登记 UAI 成果物）。是否补登记见 [`BACKLOG.md#B-06`](BACKLOG.md)。
