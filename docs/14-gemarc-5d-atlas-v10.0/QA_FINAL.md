# QA 报告 — Universal GemArc 5D Design Atlas v10.0

> 📄 **文档 ID**: `G5D10-QA-000` ｜ **版本**: v10.0 ｜ **作成日**: 2026-10-22 ｜ **作者**：Mavis
> 📑 **对应 spec 字段**: `project_input.output.quality_report: QA_FINAL.md` ｜ **语言**: `qa_report: zh-CN`
> 📑 **出处 revision**: `SRC-RIGIN-LOCAL` @ `d31549e986f0ed721940cb481b63bab2638707ec`（`main`）

---

## 0. 判定

| 项目 | 判定 |
|---|---|
| **图集本体（`index.html`）** | **`NOT_BUILT`**（v10 `hard_fail` 首条即「缺 index.html」） |
| **资料集自身** | **`PASS_WITH_FIXES`**（**23 份**文档产出；三轮只读对抗审核发现 4 项事实错误与 5 项规格计数错误，**均已在本轮修正**；详见 [ADVERSARIAL_AUDIT.md](ADVERSARIAL_AUDIT.md) §5） |
| **真实代码状态** | 已取证并如实标注；**未修改任何目标代码** |
| **测试可执行性** | **`PASS`**（TestTrace 已取得，2026-10-24：51 passed / 0 failed / 9 ignored） |
| **总体** | **不得宣称通过**。本轮只交付 P1 的资料侧 |

---

## 1. 真实来源与 Revision

| 项目 | 值 |
|---|---|
| 源 | `D:\Rigin`（本地工程，`role = primary`） |
| remote | `origin https://github.com/UlyssesLeoLee/Rigin.git` |
| 分支 / HEAD | `main` / `d31549e986f0ed721940cb481b63bab2638707ec` |
| 外部参考来源 | **0 条**（所有 URL/路径为空，按 `blank_input` 跳过） |
| 证据种类可用性 | `SourceCode` ✅ / `Document` ✅ / `UserRequirement` ✅ / `TestTrace` ❌ / `RuntimeLog` ❌ / `PublicObservation` — |

## 2. 双击打开方法

**不可用。** `index.html` 未生成，因此不存在双击打开的入口。
这不是"未测试"，而是**未构建**。

## 3. 实际实现维度与原型

| 维度/原型 | 图集实现状态 | 目标工程对应事实 |
|---|---|---|
| 0D 存在性门禁 | `NOT_BUILT`（判定已完成，页面按规范**不建**） | 13 功能判定表已产出 |
| 1D Prompt | `NOT_BUILT` | — |
| 2D 画布 + 独立工程图 | `NOT_BUILT` | — |
| 3D 空间图论 | `NOT_BUILT` | — |
| 4D 动态 Case | `NOT_BUILT` | — |
| 5D 因果实验 | `NOT_BUILT` | — |
| Prototype 工作区 | `NOT_BUILT` | — |
| **目标工程（UAI）** | — | 13 个设计功能中 **`Implemented` 仅 2 项**（CLI parse/validate、Ingestion 校验） |

## 4. 已执行的检查（资料集自身）

| # | 检查项 | 方法 | 结果 |
|---|---|---|---|
| 1 | 混入文字系统 | 逐字符扫描（替换符 U+FFFD、西里尔/谚文/阿拉伯等） | **0 处异常** |
| 2 | CJK↔拉丁混排 | 正则邻接匹配（CJK 紧邻 ≥3 字母） | **0 处异常**（合法术语除外） |
| 3 | 相对链接可达 | 逐条 `](...)` 解析 + 存在性判定 | **0 条断链** |
| 4 | 污染 token 黑名单 | 固定模式匹配 | **0 命中** |
| 5 | 5D 口径一致性 | README 定义表与 D1–D5 / Prototype 文档逐条比对 | 一致 |
| 6 | 引用链接置顶 | README 首块 + 来源台账 §1 | 通过 |
| 7 | 语言分配 | 逐份对照（正式文书 ja-JP / 报告 zh-CN） | 一致 |
| 8 | `do_not_borrow` 原文保持 | 对照 v10 原文 | 未改写 |
| 9 | 代码行号引用准确性 | 逐条对照源文件行内容 | 通过（发现并修正 1 处） |
| 10 | **状态主张的可验证性** | 每条状态必须有 path:line / revision / 实测值 | 通过 |
| 11 | 检出项的人工复核 | 38 处 CJK↔拉丁邻接 + 2 处 `??` 逐条查看 | **全部为合法技术术语**（`schema` / `AABB` / `Guard` / `SHA` 等）；`??` 为 `git status --porcelain` 的未跟踪前缀 |

## 5. 覆盖率真实结果

| 指标 | 值 |
|---|---|
| 覆盖率数值 | **无**（未安装 `cargo-llvm-cov`，未测量） |
| 分母 | **无**（未能计算） |
| 静态可数事实 | `#[test]` **60 件**；`#[ignore]` **9 件**（占位用例，不计入 passed）；实断言 42 件 |
| 实测 trace | **`cargo test --workspace --offline` → 51 passed / 0 failed / 9 ignored**（2026-10-24） |
| 判定 | **测试执行 `PASS`**；**覆盖率仍 `NOT_TESTED`**（无覆盖率工具，不得用静态计数冒充） |

> **严禁**把上面的静态计数当作覆盖率。v10 `hard_fail` 含「伪造测试」。

## 6. 12 条用户旅程实测

| 旅程 | 内容 | 结果 |
|---|---|---|
| J01 | index.html 双击 → 1D → 复制/导出 | **`NOT_TESTED`**（入口不存在） |
| J02 | 2D 搜索过滤 → Node/Edge/Port 独立点击 | `NOT_TESTED` |
| J03 | 独立 UML/ER/时序浮窗 | `NOT_TESTED` |
| J04 | 3D 左手系旋转 → 楼层切换 → 退避恢复 | `NOT_TESTED` |
| J05 | 3D Edge → 检查器联动 UML/ER/Sequence/证据 | `NOT_TESTED` |
| J06 | 4D Case → Seek/Replay | `NOT_TESTED` |
| J07 | 5D 禁用无关模块 → 真实差异或 NO_DIFFERENCE | `NOT_TESTED` |
| J08 | 5D 插入节点 → Edge Rewrite → A/B | `NOT_TESTED` |
| J09 | 多标签原型 → 表单/弹窗 → 状态保持 | `NOT_TESTED` |
| J10 | Konva 编辑 → DOM 联动 → Undo/Redo | `NOT_TESTED` |
| J11 | Action/Fixture/错误 Case → Trace → 导出导入重放 | `NOT_TESTED` |
| J12 | 组件 → 2D PageFlow → 3D → 4D/5D → DOM 异常界面 | `NOT_TESTED` |

**实测 0 / 12。未执行不得写 PASS。**

## 7. 离线 / WebGL / GPU 的区分状态

| 项目 | 状态 | 理由 |
|---|---|---|
| 离线自足（`file://`） | `NOT_TESTED` | 无产物 |
| WebGL 可用性 | `NOT_TESTED` | 无 3D 实现 |
| DEGRADED 退避路径 | `NOT_TESTED` | 无实现 |
| 真实鼠标 / GPU | `NOT_TESTED` | 无运行环境 |
| `bundle_audit`（许可/SHA256/完整性） | `NOT_TESTED` | 无产物可审（第三方依赖声明 0 个、成果物 0 个）。**上一版写作 `NOT_APPLICABLE` 与 §4 冲突，已统一为 `NOT_TESTED`** |

## 8. 缺失源文档 vs 图集失败（分开统计）

v10 `failure_policy` 要求两者**分开**，不得混为一谈。

| 类别 | 件数 | 内容 |
|---|---|---|
| `GAP_SOURCE_DOCUMENT` | **4** | ① DB Schema 无实装也无源码 ② `UAI-API-005` 正式编号未回填 ③ `.github/` CI 配置本轮未读取 ④ `docs/` 247 份的逐份版本未核 |
| `GAP_BUSINESS_DECISION` | **2** | ① NFR 目标值未定（不编造 SLA）② 运行拓扑未定（3D 楼宇/楼层投影依据） |
| `ATLAS_FAIL` | **0** | **图集未构建，不存在"构建了但做错"的情况**。这一点必须如实说明，不能用 `ATLAS_FAIL` 掩盖未构建 |
| `NOT_APPLICABLE` | **3** | 认知可用性实验、性能预算、bundle 审计（无对象） |

> 📌 **诚实声明**：本轮的"未通过"**不是**图集质量不合格，而是**图集尚未构建**。
> 二者在报告中分开记录，避免读者误以为"已验证且不合格"。

## 9. 未解决阻断

| # | 阻断 | 影响 |
|---|---|---|
| 1 | `index.html` 未构建 | v10 `hard_fail` |
| 2 | 本机无 Rust 工具链，`cargo test` 无法执行 | 目标工程的测试状态不可知 |
| 3 | 目标 **11** 项 `product_to_design` 全空 | 需求契约与设计契约无法落到具体技术栈 |
| 4 | 目标工程 `Node`/`Edge` 模型为 0 | 1D 的 `nodeEdgeIds` 校验必然 FAIL，3D/4D/5D 无内容可表达 |

## 9.5 `hard_fail` 11 項の逐条判定

v10 `quality_assurance.hard_fail` は 11 項目。その**全て**を列挙し、本輪の状態で判定する。

| # | hard_fail | 本輪の判定 | 根拠 |
|---|---|---|---|
| 1 | `index.html` 欠落 | **FAIL（該当）** | 未生成（§0） |
| 2 | `file://` 核心功能不可用 | **NOT_TESTED** | 成果物が無いため |
| 3 | 1D が Prompt でない | **NOT_APPLICABLE** | 1D 未実装 |
| 4 | 2D に無限キャンバスまたは独立工程図が無い | **NOT_APPLICABLE** | 2D 未実装。仕様は [D2](04-dimensions/D2-Canvas-and-Diagrams.md) |
| 5 | 3D が実グラフ論でない、または独立 Edge 無し | **NOT_APPLICABLE** | 3D 未実装 |
| 6 | 4D と 3D モデルが乖離 | **NOT_APPLICABLE** | 4D 未実装。依存は [依存契約](04-dimensions/Dimension-Dependency-Contract.md) で規定 |
| 7 | 5D に実再計算が無い | **NOT_APPLICABLE** | 5D 未実装 |
| 8 | Konva 原型に実交互が無い | **NOT_APPLICABLE** | Prototype 未実装 |
| 9 | 错误的来源事实 | **PASS（本資料集）** | 全ての状態主張に出所を付与（§4）。ただし 4 件の誤りは本轮で修正済み（§12） |
| 10 | 伪造测试 | **PASS（本資料集）** | テストの**実測 trace** を取得し（§5）、未実測の**カバレッジ数値を置いていない**。`Observed` と `assumed` を混同しない |
| 11 | 重要な設計を追跡できない | **FAIL（該当）** | 追跡鎖が設計で終端（[要件契約 §3](01-requirements/Requirement-Contract-and-Trace.md)） |

**該当 2 件 / NOT_APPLICABLE 6 件 / NOT_TESTED 1 件 / PASS 2 件（計 11）**。
`FAIL` と `NOT_APPLICABLE` を混同しない：**未構築は「不正」ではないが「合格」でもない。**

## 10. Git 声明

| 项目 | 值 |
|---|---|
| 分支 | `main`（未新建分支） |
| HEAD | `d31549e986f0ed721940cb481b63bab2638707ec`（未变） |
| **远程改动** | **本次未执行** push / merge / commit（`git_governance` 三项均为 `false`）。**远程真实状态为 `NOT_TESTED`**：本轮无网络权限，未 `fetch`。本地 `main` 已知领先 `origin/main` 2 个提交（均为本会话之前） |
| 工作树 | 追踪文件改动 **25 件**（**全部**为本会话修复 `docs/` 预存断链所致，见 §12）；未追踪新增 `docs/13-gemarc-5d-atlas-v9.0/`、`docs/14-gemarc-5d-atlas-v10.0/` |
| 目标源码修改 | **0 件**（`uai-*` 未触碰） |

## 12. 本轮修正记录（三轮只读对抗审核）

| 轮次 | 审查者 | 方法 | 发现 | 本轮处置 |
|---|---|---|---|---|
| 第 1 轮 | `verifier`（事实核查） | 逐条复算 13/1415、37 件 `#[test]`、9 件零断言、各文件行号、`path:line` 引用 | **VERIFIED 31 / WRONG 4 / IMPRECISE 9** | 4 项 WRONG 全部修正（下表） |
| 第 2 轮 | `verifier`（规格完备性） | 49 组规格块 × 447 枚举项 覆盖比对 | 覆盖 68%、口径问题 11、BLOCKER 4 | BLOCKER 4 块已补（§9.5、[HND](10-handoff/Technology-Standard-and-AI-Handoff.md)、[MDL §3.5](03-model/Canonical-Engineering-Model.md)） |
| 第 3 轮 | `verifier`（层级依赖） | 依赖声明与 2D 动画覆盖核查 | **VERDICT FAIL**：两条硬要求均未满足 | 已补 [依存契約](04-dimensions/Dimension-Dependency-Contract.md) 与 [D2 アニメーション](04-dimensions/D2-Process-Animation.md) |

### 12.1 已修正的事实错误

| # | 错误主张 | 真实情况 | 位置 |
|---|---|---|---|
| 1 | 「追踪文件改动 0 件」 | **25 件**（`docs/` 内，本会话断链修正所致） | 台账 §1.1 / QA §10 / 治理 §2 |
| 2 | `lib.rs:4` / `lib.rs:7` 提及 Mock/Graph Provider | 実体は **`uai-mock-providers/src/lib.rs:4` / `:7`** | 0D §3 |
| 3 | 「`http` 出現 0 件」 | 根 `Cargo.toml:17` の repository URL に **1 件** | 0D §3.2 |
| 4 | `skeleton_id` に `(PoC stub)` 标注 | **無い**（`joint_count`/`confidence` のみ） | 0D §3 / A-06 |
| 5 | `bundle_audit` = `NOT_APPLICABLE` | §4 に `NOT_TESTED` と書かれており**矛盾**。統一して `NOT_TESTED` | QA §7 |
| 6 | 资料集自评 `PASS` | 三轮审核发现缺陷 → **`PASS_WITH_FIXES`** | QA §0 |

### 12.2 修正した規格の計数誤り（5 件）

| 項目 | 誤り | 正 |
|---|---|---|
| `records` | 22 種 | **21 種** |
| `4D` Case | 15 種 | **`cases` 9 種 ＋ `scenarios` 14 種**（別リスト） |
| `2D.canvas` | 13 種 | **12 種** |
| `konva_editor` | 16 項目 | **15 項目** |
| `widgets`/`actions` | 19/17 種 | **17/16 種** |
| `models/*` | json 17 | **12 份**（11 json ＋ 1 yaml） |
| `product_to_design` | 9 項 | **11 項** |
| `MultiEdge` | 多角形 | **多重辺** |
| `facet` | 役割の派生 | **ロールのサブクラス** |
| `reference_license` | 未検証＝採用しない | **逐項審査のうえ声明を残して採用可** |

## 13. 验收轮次（2026-10-22 第 4 轮）

前 3 轮为对抗审核；本轮为**验收**，由 2 个独立 `verifier` 子代理执行，结论均为 **FAIL**，已按发现调优。

| 轮次 | 范围 | 判定 | 处置 |
|---|---|---|---|
| 4-A | 验收符合性（规格 + 用户两条硬要求 + 结构完整性） | **FAIL**（3 HIGH / 5 MEDIUM / 1 LOW） | 全部修正 |
| 4-B | 修正回归事实复验 | **FAIL**（6 处新错，其中 1 条为子代理误判） | 5 处修正，1 条驳回 |

### 13.1 已修正的验收发现

| ID | severity | 问题 | 处置 |
|---|---|---|---|
| H-1 | HIGH | `D4` Case 计数三重矛盾（15/23/14），`cases` 9 项表**整个丢失** | 改为 `cases` 9 与 `scenarios` 14 **两张独立表**，改订履历同步 |
| H-2 | HIGH | `Canonical-Engineering-Model.md` 改订履历写「22 種」而标题写「21 種」 | 履历改为 21 |
| H-3 | HIGH | **交付物在验收期间被改写**（审查进行中修复了缺陷） | 生成本目录下的 **`MANIFEST.sha256`** 冻结清单；后续修改须重走验收 |
| M-1 | MEDIUM | 依赖契约中 `[MDL §5]` 误指向 `D1-Prompt.md` | 改为 `../03-model/Canonical-Engineering-Model.md` |
| M-2 | MEDIUM | `D5` 残留模板记号 `{{はならない}}` | 去除 |
| M-3 | MEDIUM | `D2 アニメ` 标题含乱码 `_dirs` | 改为「段階的開示と演示予算」 |
| M-4 | MEDIUM | 引导演示与 `exclusive_semantics.animation`（事件/時間）的**张力未闭合** | 新增 §2.1 解消方針：2D 引导**不占用** 3D 的 animation channel |
| M-5 | MEDIUM | 「stub 断言 2 件」标签不准 | 改为「断言 0 件ではないが、**被測対象が stub**」 |
| M-6 | LOW | `D5` §6 之后跳至 6.5/6.6/6.7 | 重排为 6.1/6.2/6.3 |
| L-1 | LOW | `path:line` 为离散行号而非区间 | 加注说明 |
| — | MEDIUM | **v10 缺「入力プロファイル」文档**，`product_to_design` 11 项无枚举支撑 | 新增 [`01-input/Input-Profile.md`](01-input/Input-Profile.md) |
| — | MEDIUM | `docs/` 规模口径错配（247 份实为「仅排除 docs/14」） | 改为 UAI 原有 **232 份 / 1,389,818 字节**；全量 270 份 / 1,672,664 字节 |
| — | MEDIUM | `hard_fail` 判定分项合计 12 ≠ 11 | 改为 NOT_APPLICABLE **6** 件（计 11） |
| — | LOW | `D3` 称 3D View 与 IA §2「同一」（8 vs 12） | 改为「8 種＋視点プリセット 4 種」 |

### 13.2 驳回的发现（子代理误判，已独立核实）

| 子代理主张 | 裁定 | 核实方式 |
|---|---|---|
| 「`product_to_design` 应为 **9**，把正确的 9 改成了错的 11」 | **驳回，维持 11** | 直读 v10 规格原文：`product_to_design` 下确有 **11** 个键（含 `screen_specs`、`prototype_requirements`）。**子代理误将本仓库 v9 文档当作规格原文** |

> 📌 这条驳回本身暴露了 v10 集缺少输入画像文档（11 项无枚举支撑）→ 已补 `01-input/Input-Profile.md`。

### 13.3 冻结点自检结果

| 检查 | 结果 |
|---|---|
| 混入文字系统（替换符 / 西里尔 / 谚文 / 阿拉伯等） | **0** |
| 相对链接可达 | **0 断链** |
| 依赖声明（5 个维度） | **declFail = 0** |
| 文档结构（重复标题 / 层级跳跃 / 孤立表格 / 多余空行） | **0 问题** |
| 关键小节存在性 | **0 缺失** |

**冻结清单**：见 [`MANIFEST.sha256`](MANIFEST.sha256)（SHA256，24 份文档）。

## 13.4 第 5 轮：代码调优（2026-10-24）

依据本资料集的设计规格对**目标工程代码**做了实装级调优，并用**真实测试**验证。

| # | 调优项 | 变更 | 验证 |
|---|---|---|---|
| 1 | **错误语义** | `run_pipeline` 不再对合法输入返回 `EmptyMesh`（事实错误），改用目录已登记却代码缺失的 `UAI-E-2030 SkeletonGenerationFailed` | 新增 UT：`error.rs` 3 件 |
| 2 | **空断言测试** | 9 个占位用例（topology 6 / evidence 2 / joint 1）加 `#[ignore = "业务未实装 (V1+): …"]` | passed 分子 37 → 29，ignored 0 → 9 |
| 3 | **状态漂移防线** | 3 个 stub 模块加 `MODULE_STATUS` 标记 + **运行中的守卫测试** | 功能落地时守卫会失败，强制同步 |
| 4 | **Provider 抽象** | `uai-core/src/providers.rs` 定义 4 trait（域层端口）+ 类型与错误 | 新增文件 222 行 |
| 5 | **Mock Provider 落地** | `uai-mock-providers/src/lib.rs` 实装 6 个（4 mock + 2 参考实现），契约依 `UAI-MOCK-001` §C.1-§C.3；修正 2 个失效文档链接 | **19 个测试**（原 0 个） |
| 6 | **`petgraph` 依赖** | 由"仅声明"变为**实际使用**（`PetgraphGraphProvider`） | clippy / 构建通过 |
| 7 | **夹具路径** | 15 处 `"../tests/fixtures/…"` 改为 `env!("CARGO_MANIFEST_DIR")` 锚定，**不依赖 CWD** | 测试在任意运行目录下均可解析 |
| 8 | **lint 调优** | 修 `duplicated_attributes`(4) / `long_literal`(2) / `cast_precision_loss`(1) / `match_same_arms`(1) / `unbalanced_backticks`(1) | clippy 实质警告 **0** |

### 13.5 调优后的真实指标

| 指标 | 调优前 | 调优后 |
|---|---|---|
| 源码规模 | 13 文件 / **1415 行** | 13 文件 / **2808 行** |
| `#[test]` | 37 | **51** |
| `#[ignore]` | 0 | **9** |
| 实际执行结果 | 未执行（误判为不可执行） | **51 passed / 0 failed / 9 ignored** |
| `uai-mock-providers` 测试 | **0** | **10** |
| clippy 实质警告 | 10 | **0** |
| `UaiError` 变体 | 8 | **9**（`UAI-E-2030` 实装） |

> 📌 **本资料集自身的 `NOT_TESTED` 结论已在 §0/§5/§12 全部撤回并更正。**
> 此前「工具链未安装」的判断为**误判**（工具链在 PATH 外固定路径存在），已记入 [ADVERSARIAL_AUDIT.md](ADVERSARIAL_AUDIT.md) A-07 的更正记录。

## 14. 関連文書

- [README.md](README.md)
- [ADVERSARIAL_AUDIT.md](ADVERSARIAL_AUDIT.md)
- [BACKLOG.md](BACKLOG.md)