# 未决项台账 (Backlog)

> 📄 **文档 ID**: `G5D10-BKL-000` ｜ **版本**：v10.0 ｜ **作成日**：2026-10-22 ｜ **作者**：Mavis
> 📑 **依据**：v10 `gap_handling` / `failure_policy`（未决与缺口不得写入正式设计书冒充结论）

**规则**：每条必须有**阻塞对象**与**关闭条件**。关闭时**追加关闭记录**，不删除原条目。

| ID | 未决事项 | 类别 | 阻塞对象 | 优先级 | 关闭条件 | 状态 |
|---|---|---|---|---|---|---|
| **B-01** | **图集本体未构建**：`mandatory_artifacts` **24 項中 21 項が未生成**（`index.html` / `dist/` / `src/` / `models/` 12 份 / `design-system/` / `tests/` / 正式書 ほか） | `ATLAS_FAIL`（実为未构建） | 全部验收旅程 J01–J12 | **高** | 走完 P2 → P6 并产出 24 项必需产物 | 待构建 |
| **B-02** | ~~Rust 工具链未安装~~ → **已关闭 (2026-10-24)**：工具链在 PATH 外固定路径**存在**（cargo/rustc 1.98.0），此前「未安装」的判断**错误**。已取得 TestTrace：51 passed / 0 failed / 9 ignored | — | — | — | **已关闭** |
| **B-03** | **空断言测试虚增覆盖率** → **部分关闭 (2026-10-24)**：9 个占位用例已加 `#[ignore]`，**计入 ignored 而非 passed**（`cargo test` 输出 9 ignored）。**业务断言仍未实现**，待 V1+ | `GAP_SOURCE_DOCUMENT` | 覆盖率口径 | 中 | 业务实现落地后补断言并去掉 `#[ignore]` | **部分关闭** |
| **B-04** | **`run_pipeline` 恒返回 stub 错误**，CASE-018 断言的是"未实现"（[A-02](ADVERSARIAL_AUDIT.md)） → **已关闭 (2026-12-03)**：主自动绑定流水线已端到端实装（`uai-core/src/pipeline.rs:162` `run_pipeline_with`），Ingestion→拓扑→证据→分区→检索→假设→DSL 编译→骨架导出→物理验证→置信度 十段全链路可跑通；`uai-cli/src/main.rs` 新增 `rig` / `export` 子命令；跨 crate 集成测试见 `uai-tests/tests/pipeline_integration.rs` | — | — | — | **已关闭** |
| **B-05** | **`product_to_design` 十一项全空** | `GAP_BUSINESS_DECISION` | 需求契约、设计契约、AI 交接 | **高** | 填入目标技术栈（Rust workspace 已确认，其余待定） | 待投入 |
| **B-06** | **目标模型为空**：`Node`/`Edge` 实例 0 个，1D 的 `nodeEdgeIds` 校验必然 FAIL → **已关闭 (2026-12-19 第 20 轮)**：`docs/14-gemarc-5d-atlas-v10.0/models/architecture.json` 已生成 —— FactGraph **39 Node / 96 Edge**（4 crate ＋ 35 模块；边 ＝ 4 条 crate `depends_on` ＋ 92 条模块 `uses`），全部取自 **HEAD `29af3d1` 已提交内容**（`git show HEAD:<path>`，不读工作树）；`models/evidence.json` **139** 条证据（`path` ＋ 行范围 ＋ `revision`）。独立校验器 `scripts/validate_atlas_architecture.ps1`（与生成器**不同实现**）**15 项全通过**；变异 M-VAL-1~4 **4/4 有牙齿**（悬空边端点 / 悬空 `evidenceIds` / 证据 `revision` 造假 / `domainId` 推测赋值），每次还原后 SHA256 与基线一致。`verification` 全为 `Implemented`（`domainId` 一律 `Unknown`，规格禁推测）；`qualifiedName` 仅在 `pub mod` 链可验证时填写（34 个非空）。**遗留**：1D 仍不可运行 —— `models/prompts.json` 等其余 19 项产物 `NOT_BUILT`（属 **B-01**）；`Evidence` 字段集为本轮自定（**B-39**） | `GAP_SOURCE_DOCUMENT` | 1D/3D/4D/5D 全部 | **高** | 由 `architecture.json` 产出可校验的 Node/Edge 集合 | **已关闭** |
| **B-07** | **追踪矩阵无实现状态列**（[A-05](ADVERSARIAL_AUDIT.md)）→ **部分关闭 (2026-12-19 第 19 轮)**：`17-traceability-matrix.md` **已存在 §17.1「実装状態列」附属判定表**（2026-10-24 追加 / 2026-12-03 第 7 轮回填），**16 行**含判定语 ＋ `path:line` 依据 ＋ §17.1.2 变异证据；A-05 所记「表只有两列、无实现状态或代码位置列」的前提**已不成立**（§17.1 明示不改 §17 既有行）。**未闭环**：§17 主表**本身仍无状态列**，且 §17.1 只覆盖 **4 家族**（FUNC / ERR / API / DATA），**6 家族（ARC / IF / NFR / RUST / RISK / DSL）无实现状态行**；另 §17.1 有 `UAI-BD-FUNC-012` 行而 §17 主表 **23 数据行中 0 命中**该 ID（违反 §17.1.3 双向更新规则），且 §17.1 表头写「設計 ID」却以需求 ID `UAI-API-001〜005` 为键 ⇒ 缺口登记为 **B-36** | `GAP_SOURCE_DOCUMENT` | 需求→代码追踪链 | 中 | 在 `17-traceability-matrix.md` 增列并回填 | **部分关闭** |
| **B-08** | **全仓无实现状态标注**（[A-08](ADVERSARIAL_AUDIT.md)）→ **部分关闭 (2026-12-19 第 19 轮)**：A-08 原记「**全仓 0 命中**」**已不成立** —— 2026-12-19 全文检索 `docs/` 271 `.md`，命中 **16 份 / 30 处**；其中**实际承载状态标注的是 13 份**（`17-traceability-matrix.md` §17.1、`03-detailed-design/UAI-Error-Code-Catalog.md` §6.9、`14-gemarc-5d-atlas-v10.0/00-source/Implementation-Gate-Audit.md` §3、`QA_FINAL.md`、`README.md`、8 份 atlas 维度/原型文档的 `本輪の実装状態：NOT_BUILT`），另 3 份的命中**仅为规则表述或本条/审计自身文本**（`Truth-and-Source-Guard.md` 的「`Observed` と実装状態を混用しない」规则、BACKLOG 的 B-07 / B-08 行、ADVERSARIAL_AUDIT 的 A-05 / A-08 记述）⇒ **不计为标注**。**未闭环**：实际覆盖 **13 / 271 份**，非全仓；且 `Implementation-Gate-Audit.md` §3 的機械可読サマリ**已 stale** ⇒ 登记为 **B-37** | `GAP_SOURCE_DOCUMENT` | 文档可信度 | 中 | 引入状态列或附属判定表 | **部分关闭** |
| **B-09** | **注释与代码漂移** → **已关闭 (2026-10-24)**：4 个 Provider 的 trait 定义与 mock 实现已落地，注释与代码一致（`uai-core/src/providers.rs`、`uai-mock-providers/src/lib.rs`） | — | — | — | **已关闭** |
| **B-10** | **DB Schema 既无实现也无源码** | `GAP_SOURCE_DOCUMENT` | ER 图、数据契约 | 中 | 提供 schema 或确认不需要 | 待决策 |
| **B-11** | **`.github/` CI 配置本轮未读取** → **已关闭 (2026-12-18 第 16 轮)**：唯一 CI 定义 `.github/workflows/ci.yml` 已读；「CI 门禁 5 条」与实配置**逐条一致**（fmt `:24` / clippy `:25` / test `:34` / doc `:35` / release `:44`）；工具链 `dtolnay/rust-toolchain@1.98.0` 与本机实测 `rustc 1.98.0` / `cargo 1.98.0` **一致**。事实已登记到来源台账 `00-source/Source-and-Revision-Ledger.md` **§2.1**（`capture` 7 由 `Unknown` → **`Present`**，台账 v10.0 → v10.1）。读出 2 项缺陷 ⇒ **B-33** / **B-34** | — | — | — | **已关闭** |
| **B-12** | **NFR 目标值未定** | `GAP_BUSINESS_DECISION` | 性能/可用性/安全验收 | 中 | 由 Ulysses 给出目标或指定 TBD 负责人 | 待决策 |
| **B-13** | **运行拓扑未定**（3D 楼宇/楼层投影依据） | `GAP_BUSINESS_DECISION` | 3D 语义层级 | 中 | 确定部署拓扑或允许 `Unknown` 表达 | 待决策 |
| **B-14** | **`docs/` 247 份的逐份版本未核**（现仅抽样 `UAI-BD-001 v0.3`）→ **已关闭 (2026-12-19 第 17 轮)**：`docs/` 全 **271** `.md` 走查，按**归属文档 ID** 聚合 —— **60 种 ID 全部有版本号（缺失 0）**，ID 別最新版本已登记到来源台账 **§2.2**（`capture` 8 由 `Partial` → `Present`，台账 v10.1 → v10.2）。**口径警示**：`docs/01-requirements/` 等为**分章布局**，版本集中在 `00-document-mgmt.md`，章节文件无版本属设计使然；台账 §2.2.1 已注明「60 种（归属 ID）」与「全文扫描 101 种（含引用）」**不可比较**。实测 271 与旧记 247 的差**未特定**（旧扫描范围未记录），旧数字不溯及改写。**遗留**：17 份文件无任何文档 ID ⇒ **B-35** | — | — | — | **已关闭** |
| **B-15** | **认知受容实验未做**（v10 要求至少 3 个任务型实验） | `GAP_SOURCE_DOCUMENT` | P6 验收 | 低 | 图集可用后组织人手实验 | 待实施 |
| **B-16** | **Mock Provider 未实现** → **已关闭 (2026-10-24)**：6 个实现（4 mock + 2 参考实现）落地并附 19 个测试；L9 两个文档链接已修正 | — | — | — | **已关闭** |
| **B-17** | **远程真实状态不可知** → **已关闭 (2026-12-19 第 18 轮)**：网络可用，`git ls-remote --heads origin` 实测 —— 远端 `refs/heads/main` = `d408d7975321a36bb018b4bc83f7f8e9311b03c2`（远端另有 `refs/heads/dev`，**同 SHA**）；本地 `origin/main` 引用与该 SHA **完全一致**（故无需 `fetch`）；本地 `main` = `40242733c4280adcfceec8d1ddd9c487b6a6b3ee`；`origin/main..main` = **18**、`main..origin/main` = **0** ⇒ 本地 `main` **严格领先远端 18 个提交、且无分叉**。原记「领先 12」是 2026-12-17 的实测值，**不溯及改写**。**注：本轮未 `push`**（推送需显式授权） | — | — | — | **已关闭** |
| **B-18** | **2D 流程动画属规格扩展**：v10 原文未要求，实现须服从 `not_deliverable`（预制动画故事板不可交付）| 规格治理 | P2 实现时的验收判据 | 中 | 扩展提案经评审确认，或明确撤回该需求 | 待确认 |
| **B-19** | **Provider 端口的可写方法未实现**：`UAI-Class-Hierarchy-Design` §5.1 的 `VectorProvider::index` / `GraphProvider::upsert` 依赖 V1+ 的 `EvidenceId` / `Vector` / `TopologyGraph` 域类型 | `GAP_BUSINESS_DECISION` | Provider 写侧能力 | 中 | 域类型落地后随端口一并补齐；当前端口**只读**（偏离已登记于 `uai-core/src/providers/mod.rs`） | 待决策 |
| **B-20** | **两份设计文档的抽象层次差异**：`UAI-Class-Hierarchy-Design` §5（trait 层）与 `UAI-MOCK-001` §C.1-§C.3（mock 层）对同一能力给出不同签名 | `GAP_SOURCE_DOCUMENT` | 端口签名的权威性 | 中 | 确认以哪份为准，或发布统一后的合并版；当前实现**分层取用**（trait 名/线程安全/name() 取 §5，签名取 §C）并已在代码与追踪矩阵中登记 | 待确认 |
| **B-21** | **CI 的 lint 门禁在 `main` 上曾为红**：`RUSTFLAGS: -D warnings` + 122 条 `doc_markdown` 警告（未改动文件亦有，证明是既有问题） | 既存缺陷 | 仓库 CI 绿灯 | — | 2026-10-24 已修绿（clippy 警告 0，`cargo fmt --check` 通过）；保留此条以便回溯 | **已关闭** |
| **B-22** | **`MockConfigError → UaiError` 的 `From` 转换缺失**（`UAI-E-5001` / `UAI-E-5021` 在 `uai-mock-providers` 实现，未汇入统一错误通道） | `GAP_BUSINESS_DECISION` | 错误类型归属 / `ErrorCategory::Config` 可达性 | 中 | 确认 mock 配置错误属基础设施层还是域层，并在 `uai-core` 落地 `From` 转换（或在目录 §6.9 明确判定 `Config` 分类为死枚举值并删除） | **已关闭**（2026-12-12 第 11 轮：`UaiError` 增 `MissingConfig` / `ConfigParseError` 两变体，`From<MockConfigError> for UaiError` 落在 `uai-mock-providers`（孤儿规则），`ErrorCategory::Config` 由死枚举值转为可达；变异 M-CFG-1~3 **3/3 有牙齿**） |
| **B-23** | **CLI 缺 `submit` / `status` / `correct` / `batch-submit` 子命令**（MOD-013 完整形态） | 规格治理 | CLI 需求契约覆盖度 | 中 | 落地 run 存储与请求路由层后补齐 4 个子命令（当前已实装 `parse` / `validate` / `rig` / `export`） | **已关闭**（2026-12-11 第 9 轮） |
| **B-24** | **FBX 导出未实装**（CASE-125 期望产出 `skeleton.fbx`；当前 `--format skeleton` 产出 JSON） | 规格扩展 | 导出格式覆盖度 | 低 | 引入 FBX 写库（或确认 JSON 为 PoC 阶段唯一交付格式并登记偏离） | **已关闭**（2026-12-12 第 10 轮：自写 ASCII FBX 7.4 写出器，**零新依赖**；`--format fbx` 缺省产出 `skeleton.fbx`） |
| **B-25** | **`insta` snapshot 黄金测试未落地**（CASE-080）→ **已关闭 (2026-12-18 第 14 轮)**：CASE-080 已闭环 —— 复用既有依赖 `serde_json` 产出 pretty JSON 快照，与入库基线 `tests/fixtures/golden/standard_human_arm.snapshot.json` **字节级比对**（详见审计 §7.15）。**前提更正**：本条及第 13 轮审计所记的「`insta` 未授权」**与事实不符** —— `Cargo.toml:47` 早已声明 `insta = { version = "1", features = ["yaml"] }`，且 `uai-core/Cargo.toml:35` 与 `uai-tests/Cargo.toml:22` 均已把它列为 dev-dependency，只是**全仓 `.rs` 0 处使用**。故原处置「用 `insta` 落快照断言」本**无需新增任何 crate**；本轮未改用它，理由是不引入对一条既未使用 dev-dependency 的实际依赖面，**不是**「`insta` 不可用」 | — | — | — | **已关闭** |
| **B-26** | **3 条结构语法规则不可求值**：`MotionIndependence` / `DeformationContinuity` / `PhysicsOverride`（`uai-core/src/partition.rs` 已显式登记为未实装，权重 0.0 且 `trigger=false`） | `GAP_BUSINESS_DECISION` | 规则集完整度 | 低 | 接入 V1+ 运动 / 形变 / 物理数据后实现评分口径 | 待投入 |
| **B-27** | **规格声称覆盖、但仓库既无实现也无偏离登记的 CASE 段**：MOD-003（CASE-021~030 Topology Feature Engine）、MOD-008（CASE-071~080 Rig Compiler 四段式 + skin weight + golden snapshot）、MOD-013（CASE-121~124/126/128 CLI submit·status·result·correct·batch-submit + Router/Validator）。独立审核实测：相关组件名全仓库 grep **0 命中** | `GAP_SOURCE_DOCUMENT` | 规格覆盖度声明 | **高** | 二选一：① 补实现 ② 由 Ulysses 决定把这些 CASE 移出 MVP 范围并在规格文档中登记偏离（**不得默认已实现**） | **部分关闭**（2026-12-15 第 12 轮：**MOD-003 段已补实现** —— `uai-core/src/topology_features.rs` 五组件 ＋ `extract_topology`，CASE-021~030 全部有实断言，夹具 8 个。2026-12-16 第 13 轮：**MOD-008 段 CASE-071~079 已补实现** —— `uai-core/src/rig_compiler.rs` 四段式编译链 ＋ `SkeletonExporter` / `SkinningRegionEstimator` / `ConstraintExporter`，变异 M-RC-1~11 **11/11 有牙齿**。2026-12-18 第 14 轮：**MOD-008 段 CASE-080 golden snapshot 已补实现** —— 复用既有依赖 `serde_json` 产出 pretty JSON 快照，与入库基线 `tests/fixtures/golden/standard_human_arm.snapshot.json` 字节级比对，变异 M-GOLD-1~3 **3/3 有牙齿**；至此 MOD-008 段 CASE-071~080 **全部**有实断言。**仍未闭环**：MOD-013 段（CASE-121~124 / 126 / 128）—— 2026-12-18 第 15 轮已按 **HEAD 已提交内容**逐条取证（详见审计 §7.16）：CASE-126 **满足**（且有变异证据 M-API-1）、CASE-123 **满足**、CASE-128 **满足但有口径偏离**（规格字面要求覆盖 `UAI-API-001~005`，实现只覆盖 001~004；`UAI-API-005` 为 DCC 预留、需求侧 COULD / Research-V1+、**不在 MVP**）、CASE-121 / 122 / 124 **部分满足**（缺口已拆为 **B-32**）。故本条仍**不得**视为关闭） |
| **B-28** | **`user_id` 脱敏只覆盖"邮箱形态 / 长度 > 32"**（CASE-106 字面只要求邮箱形态 ⇒ 规格符合）；`artist_001` 这类 id 仍**明文**入库 | 规格治理 | 提交者标识的隐私口径 | 中 | 确认口径：全部 id 一律 `user_<hash>`，或保留现状并登记"短 id 不脱敏"的业务理由 | 待决策 |
| **B-29** | **FBX 产物的外部可读性未验证**：`UAI-IT-CASE-068` 期望 `skeleton.fbx`「可被外部工具读取（Maya / Blender）」；第 10 轮只保证 ASCII FBX 7.4 六段文本结构与确定性，**本环境无 DCC 工具，未做导入实测** | 规格治理 | 导出产物互操作性 | 中 | 在有 Maya / Blender 的环境做一次导入实测；若导入失败，按实际报错修写出器（**不得以"结构看起来对"替代实测**） | 待取证 |
| **B-30** | **「区域内部分析失败」缺专用错误码**：第 12 轮 MOD-003 的 `BranchLoopDetector` 在区域无三角形 / 引用未知节点 / 主轴退化时返回错误，当前复用 `UAI-E-9001 InvariantViolation`（语义偏「不变量违反」，且与 `UAI-ERR-002` 的「证据不完整」降级口径不是同一件事） | 规格治理 | 错误码目录完整性 | 低 | 二选一：① 在 `UAI-ERR-001` 新增 2xxx/9xxx 专用码并同步显示格式 ＋ UT；② 确认复用 `UAI-E-9001` 可接受并在目录中登记该复用 | 待决策 |
| **B-31** | **DSL 无 `axis` / `limits` 语法，MOD-008 只能派生缺省值**：`06-dsl-grammar.md` 的 `joint := "JOINT" joint_type` 不含轴与限位（lexer 亦无数字 token），故第 13 轮 `ConstraintExporter` 的 `axis` / `lower_limit` / `upper_limit` 全部**派生**：轴按关节类型查表（hinge/rotational/fixed → `+Y`、ball → `+Z`、slider → `+X`），限位取 `RangeOfMotion::default_for`。CASE-079 的「limits 符合 DSL 标注」子句因此**只能断言「与 `default_for` 一致」**，而非「与 DSL 标注一致」 | 规格治理 | CASE-079 语义保真度 / DSL 表达力 | 中 | 二选一：① 扩展 DSL 语法支持 joint axis/limits（须改 lexer 数字 token ＋ AST ＋ validator ＋ serializer ＋ EBNF 文档 ＋ 新错误码）；② 确认「按关节类型派生缺省」为 MVP 口径并在规格中改写 CASE-079 表述（**不得**继续声称 limits 来自 DSL 标注） | 待决策 |
| **B-32** | **MOD-013 段逐条取证后暴露的断言缺口**（2026-12-18 第 15 轮，按 **HEAD 已提交内容**静态取证，详见审计 §7.16）。① **`result` 子命令在 HEAD 不存在**（规格 CASE-122 前置条件为 `uai status <run_id> / uai result <run_id>`；另一会话在途已新增 `cmd_result` / `query_run`，但**未提交，不得据此判定已实现**）→ **2026-12-20 第 22 轮已落地**：崩溃会话 `mvs_ee916c19` 的这批在途成果经救援（`agent/rescue-wip` → `1bfba58`）并入 `dev`，`uai-cli` 的 `result` 子命令**已入库**（见审计 §7.23.1）；② **CASE-121 请求侧无任何断言** —— `asset_content_ref` / `asset_type=StaticMesh` 由 `main.rs:476-479` ＋ `--type` 缺省 `static_mesh`（`main.rs:103`）实现，但**无测试钉住该缺省**（默认被改成别的值，测试仍绿）；③ CASE-122 六字段**只断言非 null**（`api_cli_integration.rs:241-253`），未断言 `hypotheses` 摘要 / `validation_reports` / `confidence_data` 的形状；④ **CASE-124 规模为 2 个 `.obj`**（规格 10 个），且「不阻塞」无断言；⑤ CASE-121 / 122 / 123 / 124 / 128 **均无变异证据**（仅 CASE-126 有 M-API-1）；⑥ 口径：CASE-128 字面要求覆盖 `UAI-API-001~005`，实现只覆盖 001~004（005 = DCC 预留，COULD / Research-V1+，不在 MVP）；⑦ 本轮取证为**静态阅读 HEAD**，**纯净 HEAD 上的运行结果未取**（工作树含另一会话在途改动，不宜在其上跑）→ **2026-12-20 第 22 轮已取**：合并后的纯净 HEAD `3905c79`（`dirty_entries = 0`）上 5 道门禁**全绿**，其中 ③ test 实测 **355 passed / 0 failed**（见审计 §7.23.4） | 规格治理 | MOD-013 断言有效性 / 规格语义保真度 | 中 | 二选一：① 补实现（`result` 子命令）＋ 补断言（请求字段 / 字段形状 / 10 规模 / 不阻塞）＋ 补变异；② 改写规格把这些子句移出 CASE 字面或降级，并在规格中登记偏离（**不得默认已实现**） | 待决策 |
| **B-33** | **CI 产物上传从未生效**（2026-12-18 第 16 轮读 `.github/workflows/ci.yml` 实证）：`build` job 为 `runs-on: ubuntu-latest`，但 `actions/upload-artifact@v4` 的 `path: target/release/uai-cli.exe`（`:48`）—— Linux 产物名**不带 `.exe`**（`uai-cli/Cargo.toml` 的 `[[bin]] name = "uai-cli"`）⇒ 该文件**必然不存在**；又因 `if-no-files-found: warn`（`:49`），步骤**不失败** ⇒ CI 始终绿，**可交付二进制从未被上传 / 归档**。属「步骤空转却报成功」类失败模式 | 既存缺陷 | 部署与交付事实 | 中 | ① `path` 改为 `target/release/uai-cli`（或 `target/release/uai-cli*`）；② `if-no-files-found` 改 `error`，使其不再静默通过；③ 修后须**实测**产物确实上传（**不得**以「配置看起来对」替代实测）。**已修正（2026-12-18 第 16 轮，本地）**：①② 已落地于 `.github/workflows/ci.yml:45-49`（`path: target/release/uai-cli` ＋ `if-no-files-found: error`；bin 名为 `uai-cli`，见 `uai-cli/Cargo.toml`）。**仍未闭环**：③ **未实测** —— 本机无法触发 GitHub Actions，产物是否真的上传须由一次真实 CI run 证实 | 待取证 |
| **B-34** | **CI 门禁加固项**（第 16 轮同源取证）：① 全部 cargo 调用**无 `--locked`** ⇒ `Cargo.lock` 的整合性不被校验，CI 可能静默更新 lockfile；② **无依赖安全扫描**（无 `cargo audit` / Dependabot 配置）；③ 全 job **无 `timeout-minutes`**；④ **无 release workflow**（仅 `pull_request` / `push` 到 `main` 触发，无 `schedule`、无 tag 发布流） | 规格治理 | 交付与供应链可信度 | 低 | 逐项拍板是否引入：`--locked`（低成本，建议）／`cargo audit`（引入外部工具，需授权）／`timeout-minutes`／release workflow（涉及发布策略） | 待决策 |
| **B-35** | **17 份文件无任何文档 ID，无法纳入 ID 级版本治理**（2026-12-19 第 17 轮走查 `docs/` 全 271 `.md` 实证，详见台账 §2.2.4）：15 份属 `docs/13-gemarc-5d-atlas-v9.0/`（v9 图集，已被 v10 取代）、2 份属 `docs/00-project-mgmt/`（`README.md`、`UAI-Self-Review-2026-08-26.md`） | 规格治理 | 文档 ID 与版本的权威表完整性 | 低 | 二选一：① 给这 17 份补文档 ID 并纳入治理；② 明确标记 v9 图集为「历史版本、不纳入治理范围」并登记偏离（**不得**默默留在无 ID 状态） | 待决策 |
| **B-36** | **§17.1 実装状態表的覆盖缺口与口径不一致**（2026-12-19 第 19 轮机械比对 §17 主表 vs §17.1 实证，详见矩阵 **§17.1.0** 与审计 §7.20）：① §17 主表出现 **9 个设计 ID 家族**，§17.1 只覆盖 **4 个**（FUNC / ERR / API / DATA），**ARC（12 个单值 ID）／IF（IF-001~004 ＋ IF-005）／NFR（001~010）／RUST（001~004）／RISK（001~005）／DSL（001~004）** 无实现状态行；② **逆方向缺口**：§17.1 有 `UAI-BD-FUNC-012` 行，§17 主表 **23 数据行中 0 命中**该 ID ⇒ 违反 §17.1.3「设计 ID 增删须同时更新两表」；③ **键口径不一致**：§17.1 表头为「設計 ID」，但行 `UAI-API-001〜005` 是**需求 ID**，且 §17 主表明示 `UAI-API-005`「本文档未设计具体接口（仅需求侧预留）」⇒ 该行以**无设计 ID 的需求**为键 | 规格治理 | 需求→设计→代码追踪链的完整性 | 中 | 三项分别拍板：① 6 家族是否需要代码级实现状态（架构 / NFR / 风险类是否适用）；② `FUNC-012` 补入 §17 主表还是从 §17.1 移除；③ `UAI-API-001〜005` 行改用需求 ID 列还是拆出 | 待决策 |
| **B-37** | **`Implementation-Gate-Audit.md` §3「実装状態の機械可読サマリ」已 stale**（2026-12-19 第 19 轮取证）：该表出典为 `d31549e`（2026-09-19），其 5 行判定与 HEAD 事实矛盾 —— `幾何・位相特徴抽出` / `グラフ検索` / `LLM Provider` / `パイプライン編排` 记 `Absent`、`RigOutput データ型` 记 `Designed`，而 HEAD 上对应符号**均存在**（`topology.rs::build_topology_graph` / `topology_features.rs::extract_topology` / `retrieval.rs::retrieve` / `hypothesis.rs::generate` / `pipeline.rs::run_pipeline_with` / `rig.rs::export_skeleton`，逐条 `git show HEAD:<path>` 命中）。**注**：`LLM Provider` 在 HEAD 为 `pub trait LlmProvider` ＋ `uai-mock-providers` 的 `MockLlmProvider`（**mock，非生产 LLM 接入**），故**不得**直接改记 `Implemented` | 既存缺陷 | 机器可读实现状态的准确性 | 中 | 二选一：① 在该文档加「HEAD 对照」注记（保留 `d31549e` 快照值**不溯及改写**）并按台账规则升版；② 明确该文档为历史快照、不再作为当前状态来源，并在台账登记偏离 → **已关闭 (2026-12-19 第 21 轮，①② 均落地)**：§3 追加 **HEAD 対照注記**（5 行逐条列出 HEAD 实测符号与 §17.1 判定，**行值一律不改写**）；文档头版本 v10.0 → **v10.1** 并加改订履历；台账 `G5D10-SRC-001` v10.3 → **v10.4**，§2.2.3 的 `G5D10-SRC-003` 行同步为 v10.1 **并登记逸脱**（「§3 是 `d31549e` 历史快照，现行状态一次出典为 §17.1」）。**注**：判定语的**再付与**未做 —— 该表保持历史快照定位，现行状态以 §17.1 为准 | **已关闭** |
| **B-38** | **`G5D10-MDL-001`（§03 正規工学モデル）的实现状态表述已 stale**（2026-12-19 第 20 轮构建 `models/architecture.json` 时按 HEAD 复核）：§3.5 写「上記 10 項目を**満たす実装は存在しない**。`petgraph` は宣言のみで、`use` も型も無い」、§4 写「本リポジトリに**これらの実装は存在しない**。`petgraph` は `uai-mock-providers/src/lib.rs:7` の文書コメントに記載があるのみで、`use` も実装もない」—— 但 HEAD `29af3d1` 上 `uai-mock-providers/src/graph.rs` **确有真实 petgraph 实现**（`PetgraphGraphProvider`，`petgraph::graph::DiGraph` ＋ `impl GraphProvider`，第 58–143 行，附 2 条测试）。**同时**：`uai-core/src/**` 对 petgraph **0 命中**（仅 `Cargo.toml` 声明）⇒ 「core 侧未使用」仍成立，但「全仓无 use/无实现」**不成立**。该文档 §3.5 的「10 项 graph_requirements 是否被满足」需按 HEAD 重新判定（mock crate 的参考实现是否算满足，属口径判断） | 既存缺陷 | 図集模型规格与 HEAD 事实的一致性 | 中 | 二选一：① 按 HEAD 更正 §3.5 / §4 的表述（区分 `uai-core` 未使用 ＋ `uai-mock-providers` 参考实现），并按台账规则升版；② 保留原文但加「HEAD 对照」注记（**旧表述不溯及改写**） → **部分关闭 (2026-12-19 第 21 轮，② 落地)**：§3.5 与 §4 各追加 **HEAD 対照注記**，列出 3 项 HEAD 事实（`graph.rs` 第 58–143 行有实装 `PetgraphGraphProvider` ＋ 2 条测试；`lib.rs:33` 再輸出；`uai-core/src/**` petgraph **0 命中**）并指出旧记的 `lib.rs:7` 在现行版本是**第 11 行**；文档头 v10.0 → **v10.1** ＋ 改订履历；台账 §2.2.3 的 `G5D10-MDL-001` 行同步为 v10.1。**未闭环**：① 全文更正未做；且**「`graph_requirements` 10 項目 / 図クエリ API 11 関数を満たす実装が存在するか」は本轮未判定** —— `PetgraphGraphProvider` 是 mock crate 的参考实现，与 11 函数 API 不是同一物，判定属口径判断，**本轮不赋予判定语** | **部分关闭** |
| **B-39** | **`Evidence` 记录 schema 未定义 ＋ `models/schema.json` 未建**（第 20 轮）：§03 只定义 `Node` / `Edge` 字段，`Evidence` 仅有记录类型名；本轮 `models/evidence.json` 的字段集（`id` / `evidenceKind` / `path` / `startLine` / `endLine` / `revision` / `note` / 可选 `lines`）由生成器**自定**。同时 24 项必需产物中的 `models/schema.json` 仍 `NOT_BUILT`，故两个 JSON **无正式 schema**，校验只能靠 `scripts/validate_atlas_architecture.ps1`（15 项）与生成器约定 | 规格治理 | 模型文件的权威 schema 与可校验性 | 中 | ① 为 `Evidence` 定正式字段集并写入 §03；② 生成 `models/schema.json`（JSON Schema）并让校验器改为按 schema 校验；③ 或明确「脚本即事实来源」并登记偏离 | 待决策 |
| **B-40** | **`Node.verification` 枚举与 `domainId` 必填存在口径冲突**（第 20 轮）：§03 规定 `verification` 取 `Implemented` / `Designed` / `Inferred` / `Absent` 四值，但 §17.1 実装状態列实际使用 `Partial` / `Unknown`，且真值守卫要求「**`Unknown` を `Absent` にしない**」⇒ 四值枚举**无法表达** §17.1 的两种状态；同时 `domainId` 为**必填**且「**推測で割り当てない**」，而 8 域 palette（`G5D10-DS-001` §2.2）**没有任何组件→域的映射来源** ⇒ 本轮 39 个 Node 的 `domainId` 一律 `Unknown`（palette 中 `Unknown` 有专用色，故取该值而非留空）。本轮节点集为**代码结构节点**（crate / 模块），未使用设计 ID 作节点，故 `Partial` / `Unknown` 冲突**尚未触发**，但一旦把 §17.1 设计 ID 纳入 FactGraph 立即触发 | 规格治理 | 模型枚举与必填字段的可实现性 | 中 | ① 扩展 `verification` 枚举以容纳 `Partial` / `Unknown`（须同步 §03 与 §17.1）；② 提供组件→业务域的映射来源（否则 `domainId` 应改为可空或默认 `Unknown`）；两项分别拍板 | 待决策 |
| **B-41** | **生成物 `models/*.json` 是否纳入版本追踪**（第 20 轮）：`G5D10-GOV-001` §5 `generated_policy` 规定「生成された `index.html` / `dist` / `results.json` は**構築産物**とし、**デフォルトで commit しない**／追跡が必要な場合は**明確な公開方針**の下で行う（v10.0 時点は「未実施」）」。本轮产出的 `models/architecture.json`（70,349 B）与 `models/evidence.json`（50,378 B）**均由 `scripts/gen_atlas_architecture.py` 从 HEAD 生成**（确定性已实测：重跑 SHA256 不变），故按默认方针**暂不入库**（`git status` 仍为 `?? docs/14-gemarc-5d-atlas-v10.0/models/`）；入库的只有**生成器与校验器源码**。若要把两个 JSON 纳入追踪，须先给出明确公开方针 | 规格治理 | 生成物的版本追踪方针 | 中 | 二选一：① 明确公开方针（生成物入库 / 只入库脚本并由 CI 重建）；② 维持默认不入库，并在产物契约中登记「以脚本 + 确定性为事实来源」 | 待决策 |
| **B-42** | **`topology::principal_axes` 的特征向量符号任意**（2026-12-20 第 22 轮，main → dev 合并时实证，见审计 §7.23.5）：`uai-core/src/topology.rs` 用 `SymmetricEigen` 求主轴，**特征向量的符号不确定**（`v` 与 `-v` 等价），下游关节轴方向因此**不可复现**。dev 侧的等价修复（`infer_axis`「符号不确定 → 固定为最大分量为正」，D-43 确定性要求）在 main 侧**无等价物**。本轮**未改代码** —— 符号规范化会翻转关节轴方向并牵动 golden 快照基线（CASE-080），属**需单独取证、单独升版**的变更 | 既存缺陷 | 关节轴方向的可复现性 / golden 基线稳定性 | 中 | 单独取证：确认符号规范化口径（最大分量为正 / 点集质心方向为正）并同步重生成 CASE-080 基线，另立一轮完成 | 待修正 |

---

## 状态汇总

> 📌 **本表由上方逐条状态列汇总而来**（2026-12-03 对抗审查第 7 轮复核）。
> 此前版本写「已关闭 0 件」，而同表下方已列 3 件已关闭 —— 那是**汇总与明细脱钩**
> （同 R7-02 的失败模式）。本轮起，汇总数必须与逐条状态**逐格对得上**。

| 状态 | 件数 | ID |
|---|---|---|
| 待构建 | 1 | B-01 |
| 待修正 | 1 | B-42（本轮新增） |
| 待投入 | 2 | B-05、B-26 |
| 待决策 | 14 | B-10、B-12、B-13、B-19、B-28、B-30、B-31、B-32、B-34、B-35、B-36、B-39、B-40、B-41 |
| 待取证 | 2 | B-29、B-33 |
| 待取证（远程） | 0 | —（B-17 已关闭；本桶清空） |
| 待实施 | 1 | B-15 |
| 待确认 | 2 | B-18、B-20 |
| 部分关闭 | 5 | B-03、B-07、B-08、B-27、B-38 |
| **已关闭** | **14** | B-02、B-04、B-06、B-09、B-11、B-14、B-16、B-17、B-21、B-22、B-23、B-24、B-25、B-37 |
| **合计** | **42** | B-01 ~ B-42 |

**本轮（2026-12-20 第 22 轮）**：崩溃会话 `mvs_ee916c19`（`compaction_failed`）的孤儿成果救援 ＋ main → dev 合并（详见审计 §7.23）。**B-32** 行更新：**①** `result` 子命令（随救援成果入 `dev`，`agent/rescue-wip` → `1bfba58`）与 **⑦** 纯净 HEAD 运行结果（`HEAD = 3905c79`，`dirty_entries = 0`，5 道门禁全绿，③ test **355 passed / 0 failed**）**已落地**；**②③④⑤⑥ 仍在**，本轮**未赋予**其余各条新的判定语，B-32 状态仍为 **待决策**。
**本轮新增 1 件**：**B-42**（`topology::principal_axes` 的 `SymmetricEigen` 特征向量**符号任意** ⇒ 关节轴方向不可复现；dev 侧 `infer_axis` 的符号固定修复在 main 侧**无等价物**）—— 本轮**未改代码**（会翻转关节轴方向并牵动 CASE-080 golden 基线，须**单独取证、单独升版**），**待修正**。
汇总随之更新：`待修正` 0 → **1**、`合计` 41 → **42**；其余 9 个桶**逐格不变**（已用脚本按逐条状态列重算，与汇总表逐格对齐：`待构建` 1 / `待投入` 2 / `待决策` 14 / `待取证` 2 / `待取证（远程）` 0 / `待实施` 1 / `待确认` 2 / `部分关闭` 5 / `已关闭` 14，合计 **42**）。
**本轮无关闭**（「关闭记录」表**不变**，仍 **14 行**，ID 集合与「已关闭」桶一致）。**本轮有代码变更**（合并 ＋ dev 10 月修复移植 ＋ 门禁修复）；**§17.1.2 变异统计不变**（**52 条 ＝ 有牙齿 48 ／ 空转 4**）。

> ⚠️ **汇总更正（2026-12-15 第 12 轮）**：此前汇总的「待决策」行**漏计 B-28**
> （逐条状态列写 `待决策`，汇总未列）—— 属「汇总与明细脱钩」的同类失败模式，
> 本轮按逐条状态列重算：`待决策` 6 件，`合计` 由 27 更正为 **30**（含本轮新增 B-30）。

**本轮（2026-12-19 第 21 轮）关闭 1 件**：**B-37**（`Implementation-Gate-Audit.md` §3 機械可読サマリ stale）—— ①② 两分支**均**落地：§3 追加 **HEAD 対照注記**（5 行逐条列 HEAD 实测符号 ＋ §17.1 判定，**行值一律不改写**）；文档 v10.0 → **v10.1** ＋ 改订履历；台账 `G5D10-SRC-001` v10.3 → **v10.4**，§2.2.3 的 `G5D10-SRC-003` 行同步 v10.1 **并登记逸脱**（§3 为 `d31549e` 历史快照，现行一次出典为 §17.1）。**未做**：判定语的再付与（该表保持历史快照定位）。
**本轮部分关闭 1 件**：**B-38**（§03 的 petgraph / 図クエリ API 表述 stale）—— §3.5 与 §4 各追加 **HEAD 対照注記**，列出 3 项 HEAD 事实（`graph.rs` 第 58–143 行有实装 `PetgraphGraphProvider` ＋ 2 条测试；`lib.rs:33` 再輸出；`uai-core/src/**` petgraph **0 命中**）并指出旧记 `lib.rs:7` 在现行版本是**第 11 行**；`G5D10-MDL-001` v10.0 → **v10.1** ＋ 改订履历；台账 §2.2.3 同步。**未闭环**：① 全文更正未做；且「`graph_requirements` 10 項目 / 図クエリ API 11 関数を満たす実装が存在するか」**本轮未判定** —— `PetgraphGraphProvider` 是 mock crate 的参考实现，与 11 函数 API 不是同一物，判定属口径判断，**本轮不赋予判定语**。
**本轮口径**：只走**保守分支**（保留旧值 ＋ 追加注记 ＋ 升版 ＋ 台账同步），**不改写任何历史值、不赋予新判定语**；① 全文更正仍可选。
汇总随之更新：`待修正` 2 → **0**（本桶清空）、`部分关闭` 4 → **5**、`已关闭` 13 → **14**、`合计` 维持 **41**（已用脚本按逐条状态列重算，与汇总表逐格对齐）。
**本轮无代码变更、无新增变异**（§17.1.2 仍 **52 条 ＝ 有牙齿 48 ／ 空转 4**；模型校验变异 **4 条**不变）。
**上一轮（2026-12-19 第 20 轮）关闭 1 件**：**B-06**（目标模型为空）—— `docs/14-gemarc-5d-atlas-v10.0/models/architecture.json` 已生成：FactGraph **39 Node / 96 Edge**（4 crate ＋ 35 模块；4 条 crate `depends_on` ＋ 92 条模块 `uses`），全部取自 **HEAD `29af3d1` 已提交内容**（`git show HEAD:<path>`，**不读工作树**）；`models/evidence.json` **139** 条证据（`path` ＋ 行范围 ＋ `revision`）。生成器 `scripts/gen_atlas_architecture.py`，独立校验器 `scripts/validate_atlas_architecture.ps1`（**与生成器不同实现**）**15 项全通过**；变异 M-VAL-1~4 **4/4 有牙齿**，每次还原后 SHA256 与基线一致。`verification` 全 `Implemented`；`domainId` 一律 `Unknown`（规格禁推测）；`qualifiedName` 仅在 `pub mod` 链可验证时填写（34 个非空）。
**上一轮新增 4 件**：**B-38**（§03 的 petgraph / 図クエリ API 表述与 HEAD 矛盾 —— `uai-mock-providers/src/graph.rs` 有真实 `PetgraphGraphProvider`，而 `uai-core/src/**` 仍 0 命中，**待修正**）；**B-39**（`Evidence` schema 未定义 ＋ `models/schema.json` 未建，字段集由生成器自定，**待决策**）；**B-40**（`Node.verification` 四值枚举无法表达 §17.1 的 `Partial` / `Unknown`；`domainId` 必填却无映射来源，**待决策**）；**B-41**（生成物 `models/*.json` 是否纳入版本追踪 —— `generated_policy` 默认**不入库**，本轮据此只入库脚本，**待决策**）。
**上一轮同步 2 份文档版本**：`G5D10-DEL-001` v10.0 → **v10.1**（24 项达成 3 → **5**；`hard_fail`「`index.html` 欠落」**仍成立**）；`G5D10-SRC-001` v10.2 → **v10.3**（§2.2.3 的 `G5D10-DEL-001` 行同步为 v10.1，其余行**不溯及改写**）。
**上一轮另修 1 处工具缺陷**：校验器首版把 `git show` 的**数组**输出直接用于正则与 `-match`，导致 `qualified-name` 检查**全量误报**（34 条）；已改为 `-join "`n"` 后 **15/15 通过**，并修掉诊断信息里 `$i:revision` 被 PowerShell 当作**作用域变量**的格式化 bug（复验后诊断精确到 `条目:证据ID:revision=…`）。
汇总随之更新：`待构建` 2 → **1**、`待修正` 1 → **2**、`待决策` 11 → **14**、`已关闭` 12 → **13**、`合计` 37 → **41**（已用脚本按逐条状态列重算，与汇总表逐格对齐）。
**上一轮无 Rust 代码变更**（产物为 2 个 JSON ＋ 2 个脚本 ＋ 文档）。**入库范围**：生成器 `scripts/gen_atlas_architecture.py`、校验器 `scripts/validate_atlas_architecture.ps1`、4 份文档；**两个 JSON 按 `generated_policy` 默认不入库**（见 B-41，`git status` 仍为 `??`）。变异累计：模型校验 **4 条（4/4 有牙齿）**，§17.1.2 的产品变异统计不变（**52 条 ＝ 有牙齿 48 ／ 空转 4**）。
**上一轮（2026-12-19 第 19 轮）部分关闭 2 件**：**B-07**（`17-traceability-matrix.md` §17.1「実装状態列」附属判定表**已存在** —— 16 行含判定语 ＋ `path:line` 依据 ＋ §17.1.2 变异证据；A-05「表只有两列、无实现状态或代码位置列」的前提**已不成立**；未闭环部分为覆盖缺口 ⇒ **B-36**）与 **B-08**（A-08「**全仓 0 命中**」**已不成立** —— `docs/` 271 `.md` 检索命中 **16 份 / 30 处**，其中**实际承载状态标注 13 份**；未闭环部分为覆盖 13 / 271 ＋ `Implementation-Gate-Audit.md` §3 stale ⇒ **B-37**）。
**上一轮新增 2 件**：**B-36**（§17.1 覆盖 4 / 9 家族 ＋ `FUNC-012` 逆方向缺口 ＋ `UAI-API-001〜005` 键口径不一致，**待决策**）；**B-37**（`Implementation-Gate-Audit.md` §3 機械可読サマリ stale —— 出典 `d31549e` 2026-09-19，5 行与 HEAD 矛盾，**待修正**）。
**上一轮另更正 1 处 stale 事实**：矩阵 §17.1 `UAI-BD-FUNC-002` 行仍写「**未閉環**：CASE-080 golden snapshot（需 `insta`，未授權）⇒ B-25」，与**同文件** §17.1.2 第八组及本表 B-25 关闭记录矛盾 ⇒ 已更正并注明依据（审计 §7.15）。
汇总随之更新：`待修正` 2 → **1**（B-07 / B-08 转出、B-37 转入）、`部分关闭` 2 → **4**、`待决策` 10 → **11**、`合计` 35 → **37**（已用脚本按逐条状态列重算，与汇总表逐格对齐）。
**上一轮无关闭**（「关闭记录」表当时不变，仍 **12 行**）。**上一轮无代码变更、无新增变异。**
**上一轮（2026-12-19 第 18 轮）关闭 1 件**：**B-17**（网络可用，`git ls-remote --heads origin` 实测远端 `main` = `d408d797…03c2`；本地 `origin/main` 引用与之一致；本地 `main` 严格领先 **18** 个提交且 `main..origin/main` = **0** 无分叉 ⇒ 远端真实状态已核实）。**该轮未 `push`**（推送需显式授权）。
汇总随之更新：`待取证（远程）` 1 → **0**（本桶清空）、`已关闭` 11 → **12**、`合计` 维持 **35**（逐条状态列与汇总表逐格对齐）。
**上一轮另补齐「关闭记录」表 5 行**（B-22 / B-25 / B-11 / B-14 / B-17）：该表自第 10 轮（B-24）之后未再追加，
与「已关闭 12」脱钩；补入后关闭记录 **12 行**，ID 集合与逐条状态列的「已关闭」桶**完全一致**。
**上一轮（2026-12-19 第 17 轮）关闭 1 件**：**B-14**（`docs/` 全 271 `.md` 走查，归属文档 ID **60 种全部有版本号、缺失 0**；ID 別最新版本登记到来源台账 §2.2，`capture` 8 由 `Partial` → `Present`，台账 v10.1 → v10.2）。
**上一轮新增 1 件**：**B-35**（17 份文件无任何文档 ID —— 15 份属 v9 图集、2 份属 `00-project-mgmt`，无法纳入 ID 级版本治理）。
汇总随之更新（第 17 轮）：`待取证` 3 → **2**、`待决策` 9 → **10**、`已关闭` 10 → **11**、`合计` 34 → **35**（逐条状态列与汇总表逐格对齐）。
**上一轮（2026-12-18 第 16 轮）关闭 1 件**：**B-11**（`.github/workflows/ci.yml` 读毕并登记到来源台账 §2.1；`capture` 7 由 `Unknown` → `Present`）。
**上一轮新增 2 件**：**B-33**（CI 产物上传从未生效，`ubuntu-latest` + `uai-cli.exe` + `if-no-files-found: warn` ⇒ 空转却报绿）；**B-34**（CI 加固项：`--locked` / 安全扫描 / `timeout-minutes` / release workflow）。
**上一轮修正 1 件（未关闭）**：B-33 的 ①② 已落地（`path: target/release/uai-cli` ＋ `if-no-files-found: error`），但 ③「产物确实上传」**本机无法实测** ⇒ B-33 状态由 `待修正` 转为 **`待取证`**，**不得**记为已关闭。
汇总随之更新（第 16 轮）：`待决策` 8 → **9**、`待取证` 3 → **2** → 再 **3**（B-33 转入）、`已关闭` 9 → **10**、`合计` 32 → **34**（逐条状态列与汇总表逐格对齐）。
**上一轮（2026-12-18 第 15 轮）新增 1 件**：**B-32**（MOD-013 段按 HEAD 逐条取证后暴露的断言缺口：`result` 子命令缺失、CASE-121 请求字段无断言、CASE-122 字段仅断言非 null、CASE-124 规模 2≠10 且「不阻塞」无断言、五条 CASE 无变异证据、CASE-128 的 `UAI-API-005` 口径差、纯净 HEAD 运行证据未取）。
**本轮部分关闭 1 件（取证推进）**：B-27 的 **MOD-013 段已取证** —— CASE-126 / 123 满足，CASE-128 满足但有口径偏离，CASE-121 / 122 / 124 部分满足 ⇒ B-27 仍为「部分关闭」。
汇总随之更新：`待决策` 7 → **8** 件，`合计` 31 → **32**（逐条状态列与汇总表逐格对齐）。
**上一轮（2026-12-18 第 14 轮）关闭 1 件**：**B-25**（CASE-080 golden snapshot 以既有 `serde_json` 落地，字节级比对入库基线；并更正「`insta` 未授权」这一与事实不符的前提）。
**上一轮部分关闭 1 件（推进）**：B-27 的 **MOD-008 段 CASE-080 已补实现** ⇒ MOD-008 段 CASE-071~080 全部有实断言；B-27 因 MOD-013 段未取证仍为「部分关闭」。
汇总随之更新（第 14 轮）：`待取证` 4 → **3** 件，`已关闭` 8 → **9** 件，`合计` 维持 **31**。
**上一轮（2026-12-16 第 13 轮）部分关闭 1 件（推进）**：B-27 的 **MOD-008 段 CASE-071~079 已补实现**（`uai-core/src/rig_compiler.rs`）；CASE-080 golden 仍依赖 B-25，故 B-27 仍为「部分关闭」。
**上一轮新增 1 件**：B-31（DSL 无 `axis` / `limits` 语法 ⇒ `ConstraintExporter` 只能派生缺省值）。
汇总随之更新（第 13 轮）：`待决策` 6 → **7** 件，`合计` 30 → **31**（逐条状态列与汇总表逐格对齐）。
**上一轮（2026-12-15 第 12 轮）部分关闭 1 件**：B-27（MOD-003 段 CASE-021~030 补实现）。
**上一轮新增 1 件**：B-30（区域内部分析失败缺专用错误码，当前复用 `UAI-E-9001`）。
**2026-12-12 第 11 轮关闭 1 件**：B-22（`MockConfigError → UaiError` 的 `From` 转换）。
**2026-12-12 第 10 轮关闭 1 件**：B-24（自写 ASCII FBX 7.4 导出）。
**2026-12-11 第 9 轮关闭 1 件**：B-23（MOD-013 域层 ＋ CLI 四子命令）。
**2026-12-03 关闭 1 件**：B-04（`run_pipeline` 恒返回 stub 错误 → 端到端实装）。
其余 4 件已关闭（B-02 / B-09 / B-16 / B-21）是此前轮次关闭的，此处**不重复计入本轮**。
本轮**未擅自关闭**任何其他条目：B-03 仅作「部分关闭」登记，其业务断言仍待 V1+。

## 关闭记录（逐条追加）

| 关闭日 | ID | 关闭依据 |
|---|---|---|
| 2026-10-24 | B-02 | 工具链在 PATH 外固定路径**存在**（cargo/rustc 1.98.0）；取得 TestTrace：51 passed / 0 failed / 9 ignored |
| 2026-10-24 | B-09 | 4 个 Provider 的 trait 定义与 mock 实现已落地，注释与代码一致（`uai-core/src/providers/`、`uai-mock-providers/src/lib.rs`） |
| 2026-10-24 | B-16 | 6 个实现（4 mock + 2 参考实现）落地并附 19 个测试；L9 两个文档链接已修正 |
| 2026-10-24 | B-21 | clippy 警告 0，`cargo fmt --check` 通过（CI 等价门禁实测） |
| 2026-12-03 | **B-04** | 主自动绑定流水线端到端实装：`uai-core/src/pipeline.rs:162` `run_pipeline_with`；10 段链路贯通；`uai-cli` 新增 `rig` / `export`；跨 crate 集成测试 `uai-tests/tests/pipeline_integration.rs`；门禁见 [ADVERSARIAL_AUDIT.md](ADVERSARIAL_AUDIT.md) §7.5 |
| 2026-12-11 | **B-23** | MOD-013 域层 `uai-core/src/api.rs`（校验器 / 1:1 路由 / run 存储）＋ `uai-cli` 四子命令 `submit` / `status` / `correct` / `batch-submit` ＋ 12 条端到端回归；`UAI-E-1021` 由「未实装」转已实装（目录 v0.6）；变异 M-API-1~4 **4/4 有牙齿**（逐条隔离，见 §7.10.2）；5 条门禁全绿（§7.10.4） |
| 2026-12-12 | **B-24** | 自写 ASCII FBX 7.4 写出器 `uai-core/src/fbx.rs`（**零新依赖**）＋ 8 条单元测试；`uai-cli` `--format fbx`（缺省产出 `skeleton.fbx`）＋ 3 条端到端回归；变异 M-FBX-1~6 **6/6 有牙齿**（逐条隔离，见 §7.11.2）；5 条门禁全绿（§7.11.4）。**注**：`UAI-IT-CASE-068` 的「可被 Maya / Blender 读取」**未实测** ⇒ 新增 B-29 |
| 2026-12-12 | **B-22** | `UaiError` 增 `MissingConfig` / `ConfigParseError` 两变体，`From<MockConfigError> for UaiError` 落在 `uai-mock-providers`（孤儿规则），`ErrorCategory::Config` 由死枚举值转为可达；变异 M-CFG-1~3 **3/3 有牙齿**；见 [ADVERSARIAL_AUDIT.md](ADVERSARIAL_AUDIT.md) §7.12 |
| 2026-12-18 | **B-25** | CASE-080 golden snapshot 落地 —— 复用既有依赖 `serde_json` 产出 pretty JSON 快照，与入库基线 `tests/fixtures/golden/standard_human_arm.snapshot.json` **字节级比对**；变异 M-GOLD-1~3 **3/3 有牙齿**；并更正「`insta` 未授权」这一与事实不符的前提（`Cargo.toml:47` 早已声明）；见 §7.15 |
| 2026-12-18 | **B-11** | 唯一 CI 定义 `.github/workflows/ci.yml` 读毕：「CI 门禁 5 条」与实配置**逐条一致**、工具链 `1.98.0` 无漂移；事实登记到来源台账 §2.1（`capture` 7 `Unknown` → `Present`，台账 v10.0 → v10.1）；读出 2 项缺陷 ⇒ B-33 / B-34；见 §7.17 |
| 2026-12-19 | **B-14** | `docs/` 全 **271** `.md` 走查，按**归属文档 ID** 聚合 —— **60 种 ID 全部有版本号（缺失 0）**；登记到来源台账 §2.2（`capture` 8 `Partial` → `Present`，台账 v10.1 → v10.2）；遗留 17 份无 ID 文件 ⇒ B-35；见 §7.18 |
| 2026-12-19 | **B-17** | 网络可用，`git ls-remote --heads origin` 实测远端 `main` = `d408d797…03c2`（远端 `dev` 同 SHA），本地 `origin/main` 引用与之一致；本地 `main` **严格领先 18 个提交**、`main..origin/main` = **0**（无分叉）⇒ 远端真实状态已核实；**本轮未 `push`**；见 §7.19 |
| 2026-12-19 | **B-06** | `models/architecture.json` 生成 —— FactGraph **39 Node / 96 Edge**（4 crate ＋ 35 模块；4 `depends_on` ＋ 92 `uses`），全部取自 HEAD `29af3d1`（`git show HEAD:<path>`，不读工作树）；`models/evidence.json` **139** 条证据（`path` ＋ 行范围 ＋ `revision`）。生成器 `scripts/gen_atlas_architecture.py`；独立校验器 `scripts/validate_atlas_architecture.ps1` **15 项全通过**；变异 M-VAL-1~4 **4/4 有牙齿**（悬空边端点 / 悬空 `evidenceIds` / 证据 `revision` 造假 / `domainId` 推测赋值），每次还原后 SHA256 与基线一致。见 §7.21 |
| 2026-12-19 | **B-37** | `Implementation-Gate-Audit.md` §3 機械可読サマリ stale 的**保守处置**：§3 追加 HEAD 対照注記（5 行逐条列 HEAD `29af3d1` 实测符号 ＋ §17.1 判定，**行值一律不改写**）；文档 v10.0 → **v10.1** ＋ 改订履历；台账 `G5D10-SRC-001` v10.3 → **v10.4**，§2.2.3 的 `G5D10-SRC-003` 行同步 v10.1 **并登记逸脱**（§3 为 `d31549e` 历史快照，现行一次出典为 §17.1）。判定语的再付与**未做**。见 §7.22 |

> ⚠️ **本表补齐（2026-12-19 第 18 轮）**：本表自第 10 轮（B-24）之后**未再追加**，与「已关闭 12」的汇总脱钩
> （同 R7-02「汇总与明细脱钩」的失败模式，但方向相反：汇总已计、关闭记录未记）。本轮按各条**实际关闭轮次**
> 补入 B-22 / B-25 / B-11 / B-14 / B-17 五行；各行关闭依据均取自本文件逐条状态列与审计 §7.12 / §7.15 /
> §7.17 / §7.18 / §7.19，**未新增任何未取证结论**；既有 6 行**不溯及改写**。

## 关联文档

- [QA_FINAL.md](QA_FINAL.md)
- [ADVERSARIAL_AUDIT.md](ADVERSARIAL_AUDIT.md)