# 对抗复审 (Adversarial Audit)

> 📄 **文档 ID**: `G5D10-ADV-000` ｜ **版本**：v10.0 ｜ **作成日**：2026-10-22 ｜ **作者**：Mavis
> 📑 **方法**：只读取证（`readonly_reviewer: true`）— 本次审计**未修改任何目标代码**
> 📑 **对象**：`SRC-RIGIN-LOCAL` @ `d31549e986f0ed721940cb481b63bab2638707ec`

---

## 0. 判定

| 项目 | 判定 |
|---|---|
| 审查对象 1：目标工程（Rigin） | **发现 8 项**，其中 HIGH 2 / BLOCKER 1 |
| 审查对象 2：本资料集自身 | **发现 2 项**（均已修正或已登记） |
| 审查对象 3：图集本体 | **`NOT_APPLICABLE`**（未构建，无从攻击） |
| 复审循环 | 只读取证 → 修复 → 复审。本轮只做**取证**，修复需另行授権 |

---

## 1. 目标工程发现项

### A-01

| 字段 | 内容 |
|---|---|
| `findingId` | `G5D10-A-01` |
| `severity` | **HIGH** |
| `fileLine` | `uai-core/src/topology.rs:22-62` |
| `reproduction` | 阅读 `#[test]` 函数体；或 `cargo test`（本轮不可执行） |
| `expected` | `UAI-UT-001` CASE 011〜016 所述的曲率/伸长度/厚度/对称性/空间关系断言 |
| `actual` | **6 个函数全部无断言**：5 个函数体为 `{}`，1 个（CASE-011）仅有注释 |
| `impact` | 若按"测试数量"计算覆盖率，这 6 件会虚增通过数；`UAI-UT-001` 的覆盖声明失真 |
| `fixProposal` | 实现业务后补断言；在实现前，把这些用例标为 `NOT_TESTED` 而非"通过" |
| `verificationTest` | 断言存在性静态检查 + 实现后的行为断言 |
| `status` | **PARTIAL FIXED (2026-10-24)**：9 个占位用例全部加 `#[ignore = "业务未实装 (V1+): <feature>; 占位用例不计入覆盖率"]`，`cargo test` 输出由「37 passed / 0 ignored」变为「**29 passed / 9 ignored**」——**不再虚增 passed 分子**。另在 3 个模块加 `MODULE_STATUS` 标记 + **运行中的守卫测试**，强制功能落地时同步状态。**业务断言本身仍未实现**（待 V1+） |

### A-02

| 字段 | 内容 |
|---|---|
| `findingId` | `G5D10-A-02` |
| `severity` | **HIGH** |
| `fileLine` | `uai-core/src/pipeline.rs:25-32`（实现）与 `pipeline.rs:70-79`（测试） |
| `reproduction` | 阅读 `run_pipeline` 函数体 |
| `expected` | UAI-BD-FUNC 各阶段的编排逻辑 |
| `actual` | 函数体恒返回 `Err(UaiError::EmptyMesh { reason: "pipeline not yet implemented (PoC stub)" })`；CASE-018 断言的是**这个错误本身** |
| `impact` | 断言的是"未实现"这一事实。计作业务行为验证会**高估实现度** |
| `fixProposal` | 实现编排；在此之前该用例计为 `NOT_TESTED` |
| `verificationTest` | `run_pipeline` 成功路径断言 |
| `status` | **PARTIAL FIXED (2026-10-24)**：错误语义已修正——`run_pipeline` 不再对**合法输入**返回事实上错误的 `EmptyMesh`，改用**目录已登记但代码缺失**的 `UAI-E-2030 SkeletonGenerationFailed`（`error.rs` 新增变体 + `category()` + `code()` + 对应 UT）。**编排逻辑本身仍未实装**，故该用例仍断言失败路径 |

### A-03

| 字段 | 内容 |
|---|---|
| `findingId` | `G5D10-A-03` |
| `severity` | MEDIUM |
| `fileLine` | `uai-core/src/lib.rs:4` ↔ `uai-core/src/providers.rs:1-9` |
| `reproduction` | 对照两处文本 |
| `expected` | 文档注释所述的类型应存在 |
| `actual` | `lib.rs:4` 记录 `MockLlmProvider`（LLM 推理，YAML 驱动）；`providers.rs` 共 9 行，**只有模块文档注释，无任何 trait 或类型**；`uai-mock-providers/src/lib.rs` 15 行、`pub` 项 0 |
| `impact` | 读者会以为 Provider 抽象已就绪。v10 `implementation_gate` 明确：接口定义/Mock 不构成实现 |
| `fixProposal` | 要么实现 trait，要么把注释降级为"计划" |
| `verificationTest` | `pub` 项存在性扫描 |
| `status` | **FIXED (2026-10-24)**：4 个 trait 已在 `uai-core/src/providers.rs` 定义（域层端口），mock 实现在 `uai-mock-providers/src/lib.rs`（基础设施层）——注释与代码一致 |

### A-04

| 字段 | 内容 |
|---|---|
| `findingId` | `G5D10-A-04` |
| `severity` | MEDIUM |
| `fileLine` | `uai-core/src/lib.rs:7` |
| `reproduction` | 全仓 `petgraph` 出现位置扫描（仅 1 处） |
| `expected` | 图查询提供者已实现 |
| `actual` | `PetgraphGraphProvider` 仅出现在**文档注释**中；无 `use`、无类型、无实现 |
| `impact` | UAI-BD-FUNC-004（向量+图联合检索）实际为 `Absent`，但注释易被误读为已有 |
| `fixProposal` | 实现或修正注释 |
| `verificationTest` | `cargo` 构建 + 查询用例 |
| `status` | **FIXED (2026-10-24)**：`PetgraphGraphProvider` 已实装（真实 petgraph 遍历），`petgraph` 依赖由"仅声明"变为实际使用 |

### A-05

| 字段 | 内容 |
|---|---|
| `findingId` | `G5D10-A-05` |
| `severity` | MEDIUM |
| `fileLine` | `docs/02-basic-design/17-traceability-matrix.md:10-34` |
| `reproduction` | 阅读该表的列定义 |
| `expected` | 需求 → 设计 → **代码** → 测试 的完整追踪 |
| `actual` | 表只有两列：`需求 ID` 与 `对应设计 ID`。**没有"实现状态"或"代码位置"列** |
| `impact` | 追踪链在设计处终止。这正是 v10 `trace_chain` 要求补齐的区段 |
| `fixProposal` | 增列：`implementation` / `path:line` / `evidenceIds`（可参照本资料集 [0D 判定表](00-source/0D-Existence-Assessment.md)） |
| `verificationTest` | 表中每条设计 ID 均有实现状态或显式 TBD |
| `status` | **OPEN** |

### A-06

| 字段 | 内容 |
|---|---|
| `findingId` | `G5D10-A-06` |
| `severity` | LOW |
| `fileLine` | `uai-core/src/skeleton.rs:13-19` |
| `reproduction` | 阅读结构体定义 |
| `expected` | `confidence` 字段有明确计算来源 |
| `actual` | `RigOutput { skeleton_id, joint_count, confidence }` 三个字段**均标注 `(PoC stub)`**，无生成逻辑 |
| `impact` | 数据类型存在易被当作功能存在。按门禁应记 `Designed` |
| `fixProposal` | 实现生成逻辑；在数据字典中标注来源 |
| `verificationTest` | 构造实例并断言字段不变量 |
| `status` | **OPEN** |

### A-07

| 字段 | 内容 |
|---|---|
| `findingId` | `G5D10-A-07` |
| `severity` | **BLOCKER（对验证流程）** |
| `fileLine` | `rust-toolchain.toml`（`channel = "1.98"`）／本机 `PATH`／`~/.cargo/bin` |
| `reproduction` | `cargo --version` / `cargo test --workspace --offline` |
| `expected` | 工具链固定且可用，测试可执行 |
| `actual` | **本条判断当时为误判**。版本确实固定（`channel = "1.98"`）且**工具链实际存在**：`C:\Users\leo19\AppData\Local\Codex\cargo-1.99.0\bin\{cargo,rustc}.exe`（1.98.0），只是**未注册到 PATH**。据此，本资料集此前把全部测试结论标为 `NOT_TESTED`（并写成"工具链未安装"）——**该结论错误** |
| `impact` | 曾导致本资料集**系统性低报**目标工程的测试可验证性：真实可跑的测试被标为不可跑 |
| `fixProposal` | 以绝对路径调用工具链取得 TestTrace；本资料集全部相关表述已更正 |
| `verificationTest` | `cargo --version` 输出 + `cargo test` 通过记录 |
| `status` | **CORRECTED (2026-10-24)**：本条由「BLOCKER」降级为**误判并已撤回**。TestTrace 已取得：**51 passed / 0 failed / 9 ignored**（`CARGO_HOME=E:\DevCache\cargo`，构建输出 `E:\DevCache\cargo\target`，未污染仓库） |

### A-08

| 字段 | 内容 |
|---|---|
| `findingId` | `G5D10-A-08` |
| `severity` | MEDIUM |
| `fileLine` | `docs/01-requirements/`（`UAI-*` 需求集）与 `docs/02-basic-design/05-function-design.md:12-101` |
| `reproduction` | 全仓检索 `implementation` / `実装状態` 列 |
| `expected` | 需求或设计侧存在实现状态标注 |
| `actual` | **全仓 0 命中**。13 个功能只有设计描述，无实现状态 |
| `impact` | 任何读者都无法从现有文档判断"已实现多少"。v10 要求的状态轴在文档侧完全缺失 |
| `fixProposal` | 在追踪矩阵增列（见 A-05），或引入本资料集的 0D 判定表作为附属文档 |
| `verificationTest` | 存在实现状态列且取值合法 |
| `status` | **OPEN** |

### A-09

| 字段 | 内容 |
|---|---|
| `findingId` | `G5D10-A-09` |
| `severity` | MEDIUM |
| `fileLine` | `uai-mock-providers/src/lib.rs:3-9` |
| `reproduction` | 阅读该文件全部 15 行 |
| `expected` | 文档注释所述的 4 个 Provider 与其文档链接有效 |
| `actual` | 注释声明 `MockLlmProvider`(L4) / `MockPhysicsProvider`(L5) / `InMemoryVectorProvider`(L6) / `PetgraphGraphProvider`(L7) **全部无实现**（文件到 L15 即止，仅一行 `// PoC 阶段: 占位模块`）；**L9 的两个文档链接均失效**：`../UAI-Mock-Test-Project-Design.md` 与 `../UAI-Technology-Selection.md` 在 `uai-mock-providers/` 下不存在 |
| `impact` | 一处把「注释声明」放大成「4 个 Provider 已就绪」，一处是**目标源码内的断链** |
| `fixProposal` | 实现 4 个 Provider 或降级注释；把两个文档链接改为正确的仓库相对路径 |
| `verificationTest` | `pub` 项存在性扫描 + 链接可达性扫描 |
| `status` | **FIXED (2026-10-24)**：6 个实现落地（`MockLlmProvider` / `MockPhysicsProvider` / `MockVectorStore` / `MockGraphStore` + 参考实现 `InMemoryVectorProvider` / `PetgraphGraphProvider`），契约依 `UAI-MOCK-001` §C.1-§C.3，附 **19 个测试**；L9 两个文档链接已修正为 `../../docs/...`。`petgraph` 依赖由"仅声明"变为**实际使用** |

### A-10

| 字段 | 内容 |
|---|---|
| `findingId` | `G5D10-A-10` |
| `severity` | HIGH（针对**本资料集自身**） |
| `fileLine` | `00-source/Source-and-Revision-Ledger.md` §1.1、`QA_FINAL.md` §10、`08-governance` §2 |
| `reproduction` | 对照交付态的 `git status --porcelain` 与文档中的声明 |
| `expected` | 声明与实测一致 |
| `actual` | 三处一致声明「追踪文件改动 **0 件**」；交付态实测为 **25 件 `M`**（本会话修复 `docs/` 断链所致），且 §1.1 用该错误前提论证「上書きは発生していない」 |
| `impact` | **典型的「报告与事实脱钩」**：结论方向虽仍成立，但论证前提在交付时已不成立 |
| `fixProposal` | 已修正为 25 件并标明成因；新增「远程状态 `NOT_TESTED`」条目（无 `fetch` 权限） |
| `verificationTest` | 每次交付前以 `git status --porcelain` 重新实测并回写 |
| `status` | **FIXED** |

## 2. 本资料集自身的审查

| 字段 | A-S1 |
|---|---|
| `findingId` | `G5D10-A-S1` |
| `severity` | LOW |
| `fileLine` | `00-source/0D-Existence-Assessment.md:98` |
| `reproduction` | 初次写入后扫描字符系统 |
| `expected` | 无混入字符 |
| `actual` | 行内混入谚文字符，导致"コード対応"被破坏 |
| `impact` | 证据行可读性受损（判定本身不受影响） |
| `fixProposal` | 已按行号修正 |
| `verificationTest` | 字符系统扫描 0 命中 |
| `status` | **FIXED** |

| 字段 | A-S2 |
|---|---|
| `findingId` | `G5D10-A-S2` |
| `severity` | MEDIUM |
| `fileLine` | 全部文档 |
| `reproduction` | 对照 v10 原文与本资料集的状态主张 |
| `expected` | 每条状态都有 path:line 或实测值支撑 |
| `actual` | 编写过程中出现多处"应为日文却混入中文或英文残词"的行（如「断言対象が stub Lol」） |
| `impact` | 文档可信度；严重时会让读者误读规则 |
| `fixProposal` | 建立机器化自检（字符系统 / 链接 / 污染 token），逐轮修补 |
| `verificationTest` | 自检脚本 4 类检查全绿 |
| `status` | **FIXED**（机制已建立） |

## 3. v10 规定的 13 项图集攻击面

图集未构建，**以下均为 `NOT_APPLICABLE`**，但**记入 P2 起的各フェーズ**作为必测项。

| # | 攻击面 | 状态 | 归属フェーズ |
|---|---|---|---|
| 1 | 参考仓库事实污染 | `NOT_APPLICABLE` | P1（证据导入时） |
| 2 | 只有构建配置误标 Implemented | `NOT_APPLICABLE` | P1（**已在本资料集主动防守**：见 [门禁审计](00-source/Implementation-Gate-Audit.md)） |
| 3 | 2D 重复监听 | `NOT_APPLICABLE` | P2 |
| 4 | 图窗类型误用 | `NOT_APPLICABLE` | P2 |
| 5 | 左手系失配 | `NOT_APPLICABLE` | P3 |
| 6 | 无 WebGL 伪装 3D | `NOT_APPLICABLE` | P3 |
| 7 | 无关模块出现假分歧 | `NOT_APPLICABLE` | P4/P5 |
| 8 | 新节点只是摆件 | `NOT_APPLICABLE` | P5 |
| 9 | 旧 Edge 没被重写 | `NOT_APPLICABLE` | P5 |
| 10 | Konva 只存图没有 Action | `NOT_APPLICABLE` | P5 |
| 11 | `file://` 网络隐性依赖 | `NOT_APPLICABLE` | P2 |
| 12 | 窄屏因果检查器消失 | `NOT_APPLICABLE` | P5 |
| 13 | 未执行测试被写为 PASS | **`已在本轮主动防守`** | 全フェーズ |

## 4. 复审结论

| 结论项 | 值 |
|---|---|
| HIGH 未解决 | **2 件**（A-01、A-02） |
| BLOCKER | **1 件**（A-07，需环境授権） |
| v10 `review_loop` 判定 | 「仍有 HIGH 问题不得整体判为通过」→ **不得判定目标工程测试状态为通过** |
| 本资料集自身 | 无未解决的 HIGH（2 件自审均已 FIXED） |

## 5. 三轮只读对抗复审（2026-10-22）

除本文件的自审外，另派出 **3 个 `verifier` 子代理**做独立只读对抗审核，均未修改任何文件。

| 轮次 | 审查对象 | 结论 | 关键产出 |
|---|---|---|---|
| 1 | 事实层（取证文档） | **VERDICT: FAIL** | `VERIFIED 31 / WRONG 4 / IMPRECISE 9`。核心量化（13 文件 1415 行、37 件测试、9 件零断言、各 `path:line`）全部复算通过；错误集中在**工作树状态陈述**与**两处引用路径** |
| 2 | 规格翻译层 | **VERDICT: FAIL** | 覆盖 **68%**（447 枚举项中 285 项）；口径问题 11；**BLOCKER 4**；内部矛盾 8 |
| 3 | 层级依赖与 2D 动画 | **VERDICT: FAIL** | 两条硬要求均未满足；且查明**规格原文亦未要求 2D 动画**（属规格扩展），并锁定 `not_deliverable`「预制动画故事板」为最关键约束 |

### 5.1 复审驱动的新增产物

| 产物 | 驱动轮次 | 说明 |
|---|---|---|
| [D-001 维度依存契約](04-dimensions/Dimension-Dependency-Contract.md) | 第 3 轮 | 1D→2D→3D→4D→5D 单向链 + `BLOCKED`/`DEGRADED` 行为 |
| [A-001 D2 プロセスアニメーション](04-dimensions/D2-Process-Animation.md) | 第 3 轮 | **规格扩展**；`not_deliverable` 约束下的模型驱动演示 |
| [H-001 技術標準と AI 交接](10-handoff/Technology-Standard-and-AI-Handoff.md) | 第 2 轮 | 补 `priority` / `role_separation` / `technology_standard` / `formal_design_and_handoff` |
| MDL §3.5 `graph_requirements` 10 項 | 第 2 轮 | 补 BLOCKER 遗漏 |
| QA §9.5 `hard_fail` 11 項の逐条判定 | 第 2 轮 | 补 BLOCKER 遗漏 |

### 5.2 仍为 OPEN 的发现

| ID | severity | 内容 |
|---|---|---|
| `G5D10-A-01` | HIGH | `topology.rs:22-62` 6 件空断言 |
| `G5D10-A-02` | HIGH | `pipeline.rs:25-32` 恒返回 stub 错误 |
| `G5D10-A-03` / `A-04` | MEDIUM | 注释与实现漂移（Provider / GraphProvider） |
| `G5D10-A-05` / `A-08` | MEDIUM | 无「实现状态」列、全仓无状态标注 |
| `G5D10-A-07` | BLOCKER | Rust 工具链未安装 |
| `G5D10-A-09` | MEDIUM | `uai-mock-providers` 4 个 Provider 全无实现 + 2 个失效文档链接 |

> 📌 仍有 **2 件 HIGH** 未解决，按 v10 `review_loop`「仍有 HIGH 问题不得整体判为通过」，
> **目标工程的测试与实现度不得判定为通过**。

## 5.5 第 6 轮：代码改动的对抗式审核（2026-10-24）

审核对象：`uai-*` 的未提交改动（13 → 18 个文件）。派出 3 个只读 `verifier` 子代理，
攻击面分别为**行为正确性**、**规格符合性**、**回归影响面与文档同步**。

| 轮次 | 判定 | 备注 |
|---|---|---|
| 6-A 行为正确性 | **不通过** | 发现 2 个 HIGH（假绿 / 端口与 §5 硬冲突） |
| 6-B 规格符合性 | **进程丢失** | 因本机 C 盘一度仅剩 0.4GB 触发 ENOSPC 而被杀；已合并进 6-C 补派 |
| 6-C 回归与文档同步 | **不通过**（ENOSPC 中断） | 死前留下关键线索：`cargo fmt --check` 失败、MANIFEST 哈希失配、CI 用 `-D warnings` |

### 5.5.1 发现与处置

| ID | severity | 问题 | 处置 |
|---|---|---|---|
| F-01 | **HIGH** | `ScenarioConfig` 无 `deny_unknown_fields` → YAML 字段拼错被**静默忽略**；`preset_overall_pass` 缺省 `true` → "默认健康" | 已加 `#[serde(deny_unknown_fields)]`（含顶层）+ 缺省改为**保守 false**（未声明即未通过）+ 2 个回归测试 |
| F-02 | **HIGH** | 端口层引用 `UAI-Class-Hierarchy-Design §5` 但**四处不符**：trait 名 / 无 `Send + Sync` / 无 `name()` / 无共享基类；可写方法缺失 | trait 名改为 §5 的 `VectorProvider`/`GraphProvider`；补 `Send + Sync` 与 `name()`；**修正错误引用**；可写方法的偏离**显式登记**（§`providers/mod.rs` + 追踪矩阵 + BACKLOG） |
| F-03 | MEDIUM | 非有限查询向量 → NaN 分数**静默外泄**给调用方且破坏排序 | `InMemoryVectorProvider` 拒绝非有限查询向量、过滤非有限条目与分数；`MockVectorStore` 过滤非有限分数 |
| F-04 | MEDIUM | `LlmError`/`PhysicsError` 无 `From` → `UaiError`，`ErrorCategory::Provider` **永不可达** | 新增 5 个 3xxx 变体到 `UaiError`（3010/3011/3012/3020/3021）+ `From` 转换（满足 `UAI-Coding-Standards` §5.4 MUST） |
| F-05 | LOW | `UAI-E-1020 JsonParseError` 被复用于 **YAML** 解析 | 新增 `UAI-E-5021 ConfigParseError` 并登记目录；不再复用 1020 |
| F-06 | LOW | 3 处**恒真断言**：petgraph 确定性（纯函数两次必等）、状态标记常量自比、`0xdeadbeff` 死分支 | 确定性改为**排序不变量**断言；状态标记改为 `"stub: "` 前缀**哨兵**；死分支删除 |
| F-07 | LOW | `uai-cli` 声明 `uai-mock-providers` 依赖但**零使用**（既存问题） | 移除该依赖，并在 `Cargo.toml` 注明依据 |
| F-08 | LOW | 目录布局不符 `UAI-Coding-Standards`（MUST）：应拆 `providers/{mod,llm,physics,vector,graph}.rs` 与 mock 的 4 文件 + `fixtures/` | **已按 MUST 拆分**，YAML 资产移入 `uai-mock-providers/src/fixtures/` |
| F-09 | LOW | 追踪矩阵写 mock 测试 10 件，实测 11 | 已更正（后续随重构更新为 19） |
| F-10 | LOW | `mode=Timeout` 的**阻塞语义无断言**（删掉 sleep 测试仍通过） | 补 `elapsed >= timeout_ms` 断言 |

### 5.5.2 审核过程中暴露的仓库级问题（非本次引入）

| # | 问题 | 处置 |
|---|---|---|
| 1 | **CI 的 lint 门禁在 `main` 上本就是红的**：`RUSTFLAGS: -D warnings` + `clippy -- -D warnings`，而全仓有 **122** 条 `doc_markdown` 警告（**未被我改动的文件**如 `uai-cli/src/main.rs`、`skeleton.rs` 也有 → 证明是既有问题） | **全部修绿**（116 条自动 + 6 条手工），现 clippy 警告 **0** |
| 2 | `cargo fmt --check` 失败（`mesh.rs` 等） | `cargo fmt --all` 修复，门禁通过 |
| 3 | 我的批量修复脚本按**字节列**解释 rustc span，在含中文的行上错位，把 `PoC` 改成 `` `PoC`C` ``（27 行受损） | 全部逐行修正并复验（残留 0） |
| 4 | C 盘一度仅剩 0.4GB，导致 2 个审核子代理被 ENOSPC 杀死 | 磁盘已恢复（73GB 空闲）；受影响轮次已补派 |

### 5.5.3 修复后的 CI 等价门禁（实测）

| 门禁（与 `.github/workflows/ci.yml` 逐条对应） | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **PASS** |
| `cargo clippy --all-targets --all-features -- -D warnings` | **PASS** |
| `cargo test --all-features --no-fail-fast` | **PASS** |
| `cargo test --doc` | **PASS** |
| `cargo build --release --workspace` | **PASS** |

## 6. 关联文档

- [G5D10-SRC-003 実装ゲート監査](00-source/Implementation-Gate-Audit.md)
- [BACKLOG.md](BACKLOG.md) — 上述 OPEN 项的去向