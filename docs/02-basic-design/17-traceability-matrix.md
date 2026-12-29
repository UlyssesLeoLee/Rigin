# §17. 需求-设计追踪矩阵（Requirement-to-Design Traceability Matrix）

> 📄 **来源**: `UAI-BD-001 §17` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [16-terms](16-terms.md) | ➡️ 下一节: [18-self-review](18-self-review.md)

---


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
