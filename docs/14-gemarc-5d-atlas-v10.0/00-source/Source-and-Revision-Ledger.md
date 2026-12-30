# §00-1. 出典台帳 (Source and Revision Ledger)

> 📄 **文档 ID**: `G5D10-SRC-001` ｜ **版本**: v10.30 ｜ **作成日**: 2026-10-22（v10.0）／ 最終改訂 2026-12-29 ｜ **作者**: Mavis
> 📑 **所属**: Universal GemArc 5D Design Atlas v10.0 设计资料集
> ⬅️ [README](../README.md) ｜ ➡️ [0D 存在性判定](0D-Existence-Assessment.md)

---

## 0.1 改訂履歴

| 版本 | 日付 | 変更内容 | 作成者 |
|---|---|---|---|
| v10.0 | 2026-10-22 | 初版発行。Rigin を唯一の primary 出典として登録し、v10 `capture` 8 項の達成状況を判定 | Mavis |
| v10.1 | 2026-12-18 | `capture` 7（デプロイ設定）を **Unknown → Present** に更新：`.github/workflows/ci.yml` を読了し CI 事実を §2.1 に登記（BACKLOG **B-11** の処置「読了して出典台帳に登記」を実行）。併せて CI 欠陥を **B-33** / **B-34** として登録。**他の capture 項は v10.0 時点のまま**（遡及改変しない） | Mavis |
| v10.2 | 2026-12-19 | `capture` 8（設計ファイル版）を **Partial → Present** に更新：`docs/` 全 **271** `.md` を走査し、帰属文書 ID **60** 種の版本台帳を **§2.2** に登記（BACKLOG **B-14** の処置「批量提取版本并登记」を実行）。**ID を持たない 17 ファイル**を **B-35** として登録。**「60 種」と「全文走査 101 種」は別口径**であり比較禁止である旨を §2.2.1 に明記 | Mavis |
| v10.3 | 2026-12-19 | 第 20 輪：`G5D10-DEL-001`（産物契約）が **v10.0 → v10.1** に上がったため §2.2.3 の該当行を同期。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.4 | 2026-12-19 | 第 21 輪：`G5D10-MDL-001`（§03 正規工学モデル）と `G5D10-SRC-003`（実装ゲート監査）が **v10.0 → v10.1** に上がったため §2.2.3 の 2 行を同期。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.5 | 2026-12-20 | 第 22 輪：崩潰会話 `mvs_ee916c19` の孤児成果救援 ＋ main → dev 合并（監査 §7.23）。**§2.2.3 は同期対象なし**（本輪で版本が上がったのは本台帳のみ。第 21 / 22 輪の先例に従い、自身行は書き戻さない）。**§2.1（CI 事実）は本輪未更新** —— 合併で `.github/workflows/ci.yml` は **3-job 版 → 6-job 版**（`lint` / `test` / `docs` / `msrv` / `windows` / `build`、觸発 `main`+`dev`、`concurrency` 追加）に差し替わり、§2.1 の登記と**不整合**となった（監査 §7.23.5 に既知の stale 境界として登記。再走査はしていない／遡及改変しない） | Mavis |
| v10.6 | 2026-12-20 | 第 23 輪：**0.2.0 リリース**（監査 §7.24）。**§2.1 に HEAD 対照注記を 1 ブロック追記** —— 2026-12-18 の登記（3 job / 觸発 `main` のみ）は**行値を残したまま**、同日時点の HEAD 実測（`ci.yml` = **6 job**：`lint` / `test` / `docs` / `msrv` / `windows` / `build`、觸発 `main`+`dev`、`concurrency` グループ追加）＋ 新規 `.github/workflows/release.yml`（`v*` tag 觸発）を追記し、第 22 輪で登記した stale 境界を解消した。**§2.2.3 は同期対象なし**（本輪で版本が上がったのは本台帳のみ。自身行は書き戻さない）。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.7 | 2026-12-20 | 第 24 輪：**商品級品質**（監査 §7.25）。退出準則 `UAI-POC-EXIT-001~008` の逐条取证（§7.25.2）と 8 項目の実装（§7.25.3）を登記 —— CASE-121/122/124 の断言強化（B-32 ②③④）、EXIT-001 の全 18 夹具走査、EXIT-003 の Mock LLM 超時降級、EXIT-006 の stage 5 如実化、B-42 の符号規範化。**未閉合の設計級缺口**（EXIT-002 局部軸丢失 / EXIT-004 物理検証が排序の後に且つ主仮説のみ / EXIT-008 provider 切替口なし / ST 実行器なし / KPI 度量・兼容矩陣なし / 覆盖率ツールなし）は §7.25.4 に逐条登記し、**新しい判定語は付与していない**。**§2.2.3 は同期対象なし**（本輪で版本が上がったのは本台帳のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` はいずれも版本 v10.0 のまま。自身行は書き戻さない）。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.8 | 2026-12-20 | 第 25 輪：**EXIT-008**（監査 §7.26）。Provider「仅配置切换」装配层を登記 —— 域层 `ProviderProfile`（配置档）＋ `ProviderRegistry`（装配契约）＋ `PipelineProviders::from_profile`（唯一装配入口）、基础设施层 `BackendRegistry`（mock 场景 ＋ 真实本地参考实现）。新增测试 **20 条**：`provider_swap.rs` **8 条**（IT-026/026b/037/050 ＋ 核心不变性 ＋ 错误路径 ＋ 空配置 ＋ 错端口）＋ `mock_contract.rs` **8 条**（`UAI-MOCK-001` §C.1~§C.3 逐条契约断言）＋ `profile.rs` **4 条**单测。**未閉合部分**（真实 Provider 侧：`GPT4All` / `Rapier` 不在依赖树内 ⇒ 新增外部依赖须授权；CLI 侧配置入口：无生产 Provider 实现可注册）登记为 **B-44 / B-45**（待决策，见監査 §7.26.4）。**門禁体系の補完**：本地門禁スクリプト `scripts/run_ci_gates.ps1` に**第 6 道門禁**（`cargo doc --no-deps --workspace` ＋ `RUSTDOCFLAGS="-D warnings"`）を**追加**（CI の `docs` job に対応）—— 従来の 5 道は `cargo test --doc` までで CI `docs` job を**カバーしていなかった**（`ci.yml` の注記は「第 4 道」と書われていたが**事実不符**）。この空白が **既知の既存欠陥**（`uai-core/src/api.rs` の公開構造体 `RunStore` が非公開 `const RUNS_FILE` をリンク ⇒ `rustdoc::private-intra-doc-links` ⇒ **CI `docs` job が失敗**）を隠していた。**本輪で修正**（`api.rs` は**本輪未変更**＝**既存欠陥**）。**§2.2.3 は同期対象なし**（本輪で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` はいずれも版本 v10.0 のまま。自身行は書き戻さない）。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.9 | 2026-12-21 | 第 26 轮：**EXIT-004**（审计 §7.27）。「Mock Physics 返回『验证失败』时，能观察到假设置信度相应降低（排序变化）」闭合 —— 域层新增**置信度折扣 ＋ 重排**（`uai-core/src/confidence.rs` `demote_vetoed_hypothesis`）与**候选循环**（`uai-core/src/pipeline.rs` `run_candidate_loop`）：物理**否决**某候选 ⇒ 该候选置信度按物理得分折扣、重新排名、**不被采用**；存在未被否决的候选时采用后者；**全部**候选被否决时**仍产出 rig**（`UAI-E-3020` 口径**未变**），并把「该 rig 未通过物理验证」写进告警。mock 资产新增 `physics_pass` 对照场景（**schema 不变，仅加资产**）。新增测试 **8 条**（域层 6 ＋ 集成 1 ＋ mock 契约 1）。`PipelineOutput.validations` 口径由「只有主假设那一条」改为「**逐候选**一条」，相应更新 **4 处**既有断言（逐条说明见审计 §7.27.4）。**未闭合部分**（mock 物理契约无 per-candidate 维度：`UAI-MOCK-001` §C.2 的预置是**场景级**，同一场景内无法区分候选 ⇒ 契约扩展属**规格变更**）登记为 **B-46**（待决策，见审计 §7.27.5）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` 与 `ADVERSARIAL_AUDIT.md` 均维持版本 v10.0，自身行不回改）。**他行は第 17 轮の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.10 | 2026-12-22 | 第 27 轮：**EXIT-002**（审计 §7.28）。「至少 1 个『高 Bottleneck 但非关节』反例资产，其最终 Confidence 明显低于真实关节案例」闭合 —— 关节置信度由「瓶颈强度」改为**瓶颈证据 × 关节性证据**的联合判定（`UAI-FR-TOP-006` ★强约束）：新增节点属性 `GraphNode::crease_angle`（相邻面法向最大夹角＝**折角**，角度量纲、不随网格尺度变化）＋ `JointEvidence { bottleneck_score, articulation_score, confidence }`；关节性证据为 0 ⇒ 置信度恒为 0 **且该节点不进入候选集**；关节轴改**局部** 2-环邻域 PCA（§4.11；旧链取全局主轴 ⇒ 多关节/局部转向结构无意义）；规则驱动假设置信度由**硬编码 0.5** 改为「所引用关节候选的最大联合置信度」；`rule_evidence` 口径改为「规则解释覆盖率 × 规则侧支撑强度」。新增反例资产对：FIX-004 哑铃（既有）＋ **FIX-005 铰接双段**（新增，`counterexamples/FIX-005_hinged_two_segment.obj`，176 顶点 / 320 三角形；PowerShell 确定性生成器，重跑 SHA256 一致；**绕序自洽 0 缺陷**）＋ `fixtures.toml` 成对登记。**本轮的两处判据方案被实测证伪并如实登记**（邻域两半质心夹角：光滑闭壳上 77° 噪声主导；邻域非贯通度：光滑曲面上饱和 ⇒ 反例仍拿 0.649 / 正例 0.750，差值仅 0.10 < 0.3）。**语义变更 5 处**（含 §4.5 的 `min_degree` 改为自适应下限 `min(4, 图的中位结构度数)`、§4.5 未定义的「位置分量」自行定义为局部收缩率、5 处既有断言的口径调整）逐条说明见审计 §7.28.5，**规格原文未改写**。**未闭合部分**（折角判据不识别平滑分叉 ⇒ 分支型关节漏检；锐边一律成候选 ⇒ Grammar/Motion/Physics 侧证据仍缺；§4.5 两阈值在表面网格图上的口径对齐属规格变更）登记为 **B-47 / B-48 / B-49**（待决策，见审计 §7.28.6）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` 与 `ADVERSARIAL_AUDIT.md` 均维持版本 v10.0，自身行不回改）。**他行は第 17 轮の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.11 | 2026-12-23 | 第 28 轮：**ST 验收执行器**（审计 §7.29）。`AC-01~08` 从**设计覆盖**变为**可执行 ＋ 有回归护栏**：新增 `uai-tests/tests/st_acceptance.rs`（**8 条场景**；命名遵循 `UAI-ST-001` §5.5 的 `st_<scenario>_<variant>_<expected>`，场景编号 `ST-AC-01~08`（§14.1），隔离按 §5.6）⇒ 实测 **8 passed / 0 failed**；配套 `scripts/run_st_acceptance.ps1`（**PowerShell** 形态的 `st_runner`，§13；**本机无 Python** ⇒ 规格示例的 `.py` 形态不可复跑）产出 `reports/st/st-report.{json,md}`，`acceptance_pass_rate` = **0.625**（8 场景：pass **5** ／ partial **3** ／ fail **0**）。**输出面补齐（`AC-03` 的核心阻断）**：`PipelineOutput` 此前**无** `joint_candidates` 字段 ⇒ 关节候选（含第 27 轮的联合置信度与联合证据）在**任何输出面**都不可见 ⇒ 本轮新增 `PipelineOutput::joint_candidates` ＋ `StatusResponse::joint_candidates`，并把 `HypothesisSummary` 丢弃的 `source_rule_refs` 补回输出契约。**取证**：两个**只读**探查子代理逐问给出 `文件:行号` 依据（**未运行 cargo**），结论经本轮实测复核并**修正 2 处表述**（①「`validations` 逐候选一条」⇒ 实为「**被验证的**候选一条」，候选循环在首个通过处即采用并返回；②「每个假设都有 `source_rule_refs`」⇒ 实为**只对规则驱动假设**非空）。**未闭合部分**（`AC-01` 的 `FIX-003` 资产与「类别」概念、`AC-04` 主判据不可判定、`AC-07` 的 Experience Graph 写入路径与判据冲突、`AC-05` 的 CLI 查询入口、ST 的 CI job 与 UC-01~09、`StageRecord` 的 per-stage 产出、接口契约文档同步、验证报告口径的场景依赖）登记为 **B-50 ~ B-58**（**9 件**，均**待决策**，见审计 §7.29.4）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` 均维持版本 v10.0，自身行不回改）。**他行は第 17 轮の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.12 | 2026-12-23 | 第 29 轮：**0.3.0 发布准备**（审计 §7.30）。版本号 0.2.0 → **0.3.0**：根 `[workspace.package] version` ＋ **4 处**成员间 path 依赖的 `version` 字面量同步（`uai-cli`→`uai-core` / `uai-mock-providers`→`uai-core` / `uai-tests`→`uai-core` ＋ `uai-mock-providers`），`Cargo.lock` **仅 4 个成员条目**联动（实测 `cargo update --workspace --offline` 输出 `Locking 4 packages` ＋ `53 unchanged dependencies` ⇒ **53 个第三方依赖零变动**）。`CHANGELOG.md` 的 `[Unreleased]` 段改写为 `[0.3.0] - 2026-12-23` 并新建空的 `[Unreleased]`（`[0.2.0]` 段的旧 Known issues **不溯及改写**）。**事实校正（HEAD 对照，不溯及改写）**：`README.md` 的「当前实现状态」节整体停留在基线 `d31549e`（2026-10-02：管线空壳 / 64 项测试 / CI 3 job 红 / 5 crate），与 HEAD `588af34` 的实况**全面背离** ⇒ 本轮以现状重写（15 行「已经能用」＋ 8 行「还不存在」，逐行带测试名 / `file:line` 实证），原基线表**保留在折叠块内不删改**；`AGENTS.md` 同步补正（§1 版本号与「背离已消解」、§2.4 本机无 Python、§6 文档地图 **15 个子目录 / 272 份 md**）。**授权边界**：发版前的问卷**60 秒超时自动选中**「现在就发 0.3.0」⇒ 自动选择**不得**触发公开不可逆动作 ⇒ 本轮只执行**本地可回退**步骤（升版 / CHANGELOG / 合并 `dev`→`main` / annotated tag `v0.3.0`），**`push origin main` 与 `push origin v0.3.0` 未执行**（见审计 §7.30.5）；**crates.io 不发布**（需 registry token ＋ **B-43** license 未对齐，经 owner 裁定维持现状）、**license 不动**。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` 与 `ADVERSARIAL_AUDIT.md` 均维持版本 v10.0，自身行不回改）。**他行は第 17 轮の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.13 | 2026-12-23 | 第 30 轮：**`AC-05` 的 CLI 查询入口 ＋ ST 接入 CI 独立 job**（审计 §7.31）。**§2.1 に HEAD 対照注記を 1 ブロック追記** —— `ci.yml` に**第 7 個目の job `system-test`**（ST fast `AC-01~08` ＋ `reports/st/` artifact、`upload-artifact@v4` / `if-no-files-found: error`、実行は `scripts/run_st_acceptance.ps1` の **PowerShell 等価物**）が追加された（commit `1836ae4`）ことを登記。**行値は書き換えていない**（3 job 値・6 job 値とも旧注記のまま）。**既知の重複**（`test` job の `cargo test --all-features` は既に `st_acceptance` の 8 ケースを含む）と **B-34 の残項目が依然未closed** であることも併記。**CLI 側**：新子命令 `uai-cli corrections`（CLI 第 10 個、`--kind` / `--accepted` / `--rejected` / `--target-id` / `--id` の 5 種フィルタ、**Provider 依存ゼロ**）の実装により `AC-05` の「可查询」がプロセス内 API のみでなく**製品 CLI** 上で成立するようになった（**B-54** 閉鎖）。**未閉合部分**（UC-01~09 happy path シナリオ：UC-07 は仕様が `scenario-v1+` と §13 の口径が衝突、UC-06 は `PatternGraph::mine*` の生産呼び出し者が 0 ＝実行不能／**B-55** のカバレッジ-job 部分／`CorrectionTarget::Region` が製品経路で到達不能＝**B-60**）は**新登記のみ**（判定語は付与していない）。**リリース（0.3.1）**：バージョン号 0.3.0 → **0.3.1**（根 `[workspace.package]` ＋ 4 処の path 依存字面量；`Cargo.lock` は 4 個所のみ联动、`cargo update --workspace --offline --verbose` ⇒ **53 個の第三者依存すべて `Unchanged`**）、`cargo package --workspace --offline --no-verify` は **exit 0**（4 crate 全て v0.3.1）、6 道の cargo 門禁も **6/6 緑**（HEAD `5349b38`）。**`push` と crates.io 公開は未実行**（承認境界、監査 §7.31.8.2）。**§2.2.3 は同期対象なし**（本輪で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` はいずれも版本 v10.0 のまま。自身行は書き戻さない）。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.14 | 2026-12-23 | 第 31 轮：**文档工具链的 Python-free 化 ＋ 拆分产物可复现性**（审计 §7.32）。**新工具**：`scripts/split_docs.ps1`（`split_docs.py` 的 PowerShell 等価実装 —— 按 §N 一节一文件、`SOURCES` 数据表**仍只存于 `.py`**、PS 版**当文本解析**且**不执行** Python ⇒ 数据表不双写；附 `-Check` 只校验漂移不落盘）与 `scripts/generate_index.ps1`（各目录 `README.md` 索引生成器 —— `version`/`purpose`/`summary` 取自 `generate_index.py`、slug↔文件名映射取自 `split_docs.py`；附「**自由区保留**」规则，不抹除模板外的手工补记）。**生成器欠陥の修正（两侧同步）**：回链口径 ＝ `../` ＋ 源文件相对「**`out_dir` 父目录**」的路径（原来用 `../{src}`，对嵌套子目录 `02-basic-design/20-technology-selection` 生**失效链接** ⇒ 该源 **21** 份产物的链接曾被手工修正 `d4131bd` 而生成器未同步 ⇒ 产物不可复现）；换行口径 ＝ `[Environment]::NewLine]`（平台原生，与 Python `Path.write_text()` 的默认换行翻译一致）；同名目标**按路径折叠、以最后一次为准**（6 份源文档的 `## 0.` 各重复 2 次 ⇒ 同名产物被覆盖 ⇒ 消除每次都报的假漂移）。**消解的漂移**：① `17-traceability-matrix.md` 的 §17.1 实现状态矩阵（**122** 行）**只存在于产物、源文档 0 处 "17.1"** ⇒ **原样归位**到 `UAI-Basic-Design.md` §17（逐字节搬运、不改一字）⇒ 重生成后产物**恢复逐字节一致**；② **B-57 闭锁** —— `08-interface-design.md` 的接口契约补齐 `joint_candidates` / `HypothesisSummary.source_rule_refs` 字段级口径 ＋ `HypothesisSummary`/`JointHypothesis`/`JointEvidence` 三张字段表 ＋ §8.4 CLI 映射表补齐现行 **10** 个子命令并更正 `export` 入参为 mesh 文件路径；③ 顺带自愈 **MSRV 1.75 → 1.98**（2 份 tech-selection 产物落后于源）与 **6** 份漏列文档的目录索引。**等価性の鉄証**：`split_docs.ps1 -Check` ＝ **0 漂移 / exit 0**、`generate_index.ps1 -Check` ＝ **0 漂移 / exit 0**、连续两次生成幂等。**未閉合部分**：剩余 **13** 个 `.py` 仍不可复跑＝**B-61**；源文档重复顶级标题＝**B-62**；`split_docs.py` 本轮改动**无法在本机执行验证**（无 Python）＝⏳。**Rust 代码 / `Cargo.lock` / 外部依赖 零改动**。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` 均维持版本 v10.0，自身行不回改）。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.15 | 2026-12-24 | 第 32 轮：**夹具生成链的 Python-free 化 ＋ 目录 README 生成器的陈旧性取证**（审计 §7.33）。**新工具**：`scripts/gen_edge_case_fixtures.ps1`（`gen_edge_case_fixtures.py` の PowerShell 等価実装 —— `tests/fixtures/edge_cases/` の **8** 份 `.obj` 夹具生成器；**零新依赖**、确定性输出；等価性の鉄証 ＝ 生成端 LF 归一后与**已入库 blob** の **Git blob OID 8/8 逐字节一致**、SHA256 逐个 MATCH、顶点数/三角形数与入库 header 相同；`-Check` 0 漂移 / exit 0）与 `scripts/refresh_folder_readmes.ps1`（`refresh_folder_readmes.py` の PowerShell 等価実装 —— **只作漂移检测器**，默认不写盘；実測 **12 个目录全部 DRIFT** ⇒ **模板已陈旧**、跑它会摧毁 `00-project-mgmt` 等目录的**手工维护内容** ⇒ 另立 **B-63**）。**CI**：第 **9** 个 job `fixture-drift`（**挂 `windows-latest`** —— 跨平台 libm 最后 1 ULP 差异本机无 Linux 环境**未能实测**，登记 **⏳**）；**§2.1 に HEAD 対照注記を 1 ブロック追記**（第 8 个 job `docs-drift` ＋ 第 9 个 job `fixture-drift` ⇒ **9 job 版**；旧値 3 / 6 / 7 job は**書き換えていない**）。**BACKLOG**：**B-61** 待决策 → **部分关闭**（**余 11** 个 `.py` 仍不可复跑）、新增 **B-63**（待决策）⇒ 合计 **62 → 63**、待决策 **31**（净持平）、部分关闭 6 → **7**。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` 均维持版本 v10.0，自身行不回改）。**他行は第 17 轮の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.16 | 2026-12-24 | 第 33 轮：**§0 重复顶级标题的「内容丢失」取证与归位修复**（审计 §7.34）。**欠陥の量化（機械差集）**：6 份源文档各含两处 `## 0. 文档管理信息` ⇒ 拆分器「同名目标后者覆盖前者」⇒ 产物 `00-document-mgmt.md` 只保留第二段、**第一段整体被丢弃**；逐行差集量出丢失项：**6/6** 份缺 `### 0.4 用語集位置 (用語集)`（`AGENTS.md` §4 明列为 §0 必备项）、**3** 份（04/05/06）缺「适用范围与读者」、**2** 份（05/06）缺「承認体系」。**処置**：把**无冲突**的实质量从第一段**移動**（非复制 ⇒ 零信息损失、源文档不重复）到第二段并由 `split_docs.ps1` 幂等重生成产物 ⇒ 6 份产物「用語集位置」命中 **0 → 1/1/1/1/1/1**；⚠ **首版迁移脚本在 04 / 05 / 06 上「只插不删」⇒ 源文档一度重复、且误删第一块块尾 `---`** ⇒ **同轮已自纠**（逐字比对后删除重复副本 ＋ 补回分隔线 ＋ 归一空行；审计 §7.34.8）；重编号仅限**无外部引用**处（01/02/03 的「适用范围与读者」`0.4→0.5`、05 的「参照文档一覧」`0.2→0.3`；**06 的 `§0.2 定位说明` 不动** —— 仓内 3 处引用指向它），并同步 01 自评表的「见 §0.4」→「见 §0.5」。**未閉合**：第一段的**旧「承認体系」表**与**旧「参照文档一覧」表**与第二段新表**冲突**（版本号与行集合不同）⇒ 属 owner 口径裁定 ⇒ **不动、不赋与判定语**（**B-62** 待决策 → **部分关闭**）。**B-61 ②**：**6** 个一次性 `.py` 在 `AGENTS.md` §2.4 **标注为历史归档**（产物已入库、不再需要复跑）⇒ B-61 剩余面收窄为 **5** 个（4 份测试设计书/技术选型书生成器 ＋ `gen_atlas_architecture.py`，合计 **382 060 B**，本轮不移植）。**Rust 代码 / `Cargo.lock` / 外部依赖 零改动**（**§2.2.3 は同期対象なし** —— 本轮で版本が上がったのは本台账のみ、`BACKLOG.md` と `ADVERSARIAL_AUDIT.md` 均维持版本 v10.0，自身行不回改。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.17 | 2026-12-24 | 第 34 轮：**B-61 ① 的前提取证 —— 「产物型生成器」的再生成路径实测**（审计 §7.35）。**机械取证（3 件）**：① **4 个「产物型生成器」的 `OUTPUT` 全部指向仓库重组前的扁平布局** `D:\Rigin\docs\*.md`（旧路径下的 4 个文件**均已不存在**）⇒ **即便本机装了 Python**，也**只会在 `docs/` 根写出影子文档**、**不更新入库产物** ⇒ 再生成路径**双重失效**；② 4 个生成器**均** `import` 共享库 `ipa_standards.py`（**25 445 B**）⇒ 移植**不是 4 本独立移植**，而是**一整套**（**388 907 B**）；③ **双向字面量覆盖率**（生成器字符串字面量语料 vs 入库文档）：**表格单元格级 99.2 ~ 99.6%**（UT 1 619/1 625、IT 1 052/1 060、ST 280/281、TECH 240/241）、**行级** 36.4 ~ 41.5%（缺口经逐条查证全为 **f-string 拼接**／**内嵌引号**造成的**假阴性** ⇒ **未发现生成器完全没有的内容**）⇒ **入库文档确系生成器产物**（章节骨架与 `SECTION_STRUCTURES` 逐项一致、各**仅 1 个** `## 0.` 块）⇒ **技术层面可复现**。**新发现的缺陷**：4 个目标路径**不在** `split_docs.py` 的 `SOURCES`（**10** 条，全部指向编号子目录）与 `generate_index.py` 的目录清单（**9** ＋ `20-technology-selection`）之内 ⇒ **三个漂移门禁（`split_docs.ps1 -Check` / `generate_index.ps1 -Check` / `refresh_folder_readmes.ps1`）都不覆盖 `docs/` 顶层的散落 `.md`** ⇒ **影子文档既不被检出、也不被拆分或索引** ⇒ **新立 B-64**（当前 `docs/` 顶层**无**任何 `.md` ⇒ **仓内干净**，隐患**尚未发生**）。**B-61 ① 的结论**：关闭条件「移植 ⇒ 产物可再生」**并不自动成立**（移植只解决「能跑」，**不解决「谁是唯一事实来源」**）⇒ 本轮**不预判**，收敛为两个**可执行**选项（A：声明生成器为事实来源＝一整套移植 ＋ 输出路径修正 ＋ blob 逐字节比对／B：声明入库文档为事实来源＝标注历史归档 ＋ 输出路径改到不可能产生影子文档的位置）交 owner 裁定（审计 §7.35.6）。**附带的更正**：B-61 的**逐条行**仍写「余 11 个」而第 33 轮汇总段写「剩余面 5 个」⇒ **脱钩** ⇒ 已按 `AGENTS.md` §2.4 的实际口径更正（「**11** 个不可复跑，其中 **6** 个已标注历史归档 ⇒ **仍需处置 5** 个」）。**Rust 代码 / `Cargo.lock` / 外部依赖 零改动**（**§2.2.3 は同期対象なし** —— 本轮で版本が上がったのは本台账のみ、`BACKLOG.md` と `ADVERSARIAL_AUDIT.md` 均维持版本 v10.0，自身行不回改。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.18 | 2026-12-25 | 第 35 轮：**`UC-01~09` 業務場景的可执行化 ＋ CLI `--json` データ通道の欠陥修正**（审计 §7.36）。**新産物**：`uai-tests/tests/st_business_scenarios.rs`（**7** 条：UC-01 / 02 / 03 / 04 / 05 / 08 / 09）＋ `scripts/run_st_uc_scenarios.ps1`（**零依賴** PowerShell 等価実行器；報告 `reports/st-uc/`、KPI `scenario_pass_rate`）。**設計上の要点**：`AC-01~08` と `UC-01~09` は **別集合** ⇒ **別ディレクトリ**（`reports/st/` vs `reports/st-uc/`）＋ **別 KPI** ⇒ **互いに汚染しない**（各集約スクリプトは自分の集計産物を「ファイル名 ＋ 内容」で二重除外 ⇒ 冪等）。**UC-06 / UC-07 は依然として実行不可**（前者 = `PatternGraph::mine*` に**生産呼び出し者 0**（**B-51** ④）、後者 = 仕様自身が `scenario-v1+` ⇒ V1+ は PoC 範囲外、**B-55** ① の口径裁定待ち）。**Rust 修正 1 件**：`observability::init()`（`uai-core/src/observability.rs`）の fmt layer を `.with_writer(std::io::stderr)` に変更 ⇒ **`uai-cli <cmd> --json` の stdout はデータだけ**（従来は `fmt::layer()` の既定 writer が `stdout` ⇒ 網格校验警告等の**ログ行と JSON ペイロードが同一ストリーム** ⇒ 消費側の解析が**失敗**していた。実測：`uai-cli batch-submit tests/fixtures/edge_cases --json` の stdout 頭部が `… WARN uai_core::pipeline: mesh validation warning …`）⇒ **B-66**（本輪で**発見 ＋ 修正**、回帰護欄 = 新用例の `cli_json` helper が stdout を**直接**解析）。**BACKLOG**：**B-55** 更新（UC 場景は 7 条落地、UC-06 / UC-07 は依然として用例なし）、**B-65** 新規（待决策：UC-01 / 02 / 04 / 08 の**一部期待が現状のneh実装で判定不能**）、**B-66** 新規（**已关闭**）⇒ 合計 **64 → 66**、待决策 **31 → 32**、已关闭 **17 → 18**。**§2.1 に HEAD 対照注記を 1 ブロック追記**（`system-test` job の **2 ステップ化** ＋ artifact **2 個**；**job 数は 9 のまま**）—— 旧値（3 / 6 / 7 / 9 job）は**書き換えていない**。**§2.2.3 は同期対象なし**（本輪で版本が上がったのは本台账のみ、`BACKLOG.md` と `ADVERSARIAL_AUDIT.md` は §7.36 を追記したが**版本は v10.0 のまま**。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.19 | 2026-12-25 | 第 36 轮：**`UAI-POC-EXIT-001~008` 退出准则的可执行化 ＋ CI 的 EXIT-007 模块隔离门禁**（审计 §7.37）。**新产物**：`uai-tests/tests/exit_criteria.rs`（**8** 条：EXIT-001 ~ 008；**进程内**路径，不调产品 CLI）＋ `scripts/run_exit_criteria.ps1`（**369** 行、**零依赖** PowerShell；报告 `reports/exit/`；缺失分片补 `fail` ⇒ 报告恒 8 条；「文件名 ＋ 内容」双重排除自身聚合产物 ⇒ **幂等**）。**三个集合互不污染**：`AC-01~08`（`reports/st/`、`acceptance_pass_rate`）／`UC-01~09`（`reports/st-uc/`、`scenario_pass_rate`）／`EXIT-001~008`（`reports/exit/`、`exit_criteria_pass_rate` ＋ `exit_criteria_closure_rate`）⇒ **三个目录、三个 KPI**。**判定三态**：`pass`（机器可判定期望全成立且无人工残留）／`partial`（成立但含**人工/评审残留** ⇒ 不计入通过）／`fail`（不成立）—— **partial 不计入通过**，未闭合就是未闭合。**实测**：`cargo test -p uai-tests --test exit_criteria` ⇒ **8 passed / 0 failed**（**58.19 s**），判定 **pass 4 ／ partial 4 ／ fail 0**（EXIT-001/002/006/008 为 `partial`，残留逐条登记）。**首版缺陷（自轮自纠）**：`EXIT-006` 的 `store_for()` 会先清空目录 ⇒ 「重开 store」那一步把刚写入的 run 删掉 ⇒ 首跑 **7 passed / 1 failed**（exit 101）⇒ 已改为复用同一路径 ⇒ 复跑 8/8；如实登记于审计 §7.37.5。**CI**：**§2.1 に HEAD 対照注記を 1 ブロック追記**（`system-test` job **3 ステップ化** ＋ artifact **3 個**、`test` job 増 **EXIT-007 モジュール隔離ステップ** ＝ `cargo test -p uai-core --lib topology` ＋ `--lib evidence::`；**job 数は 9 のまま**）—— 旧値（3 / 6 / 7 / 9 job）は**書き換えていない**。**本地門禁**：`scripts/run_ci_gates.ps1` 由 **6** 道增至 **8** 道（第 7 / 8 道 ＝ 上記 CI ステップの本地等価物）。**BACKLOG**：**新立 4 件** —— **B-67**（`EXIT-006` 的追溯口径三缺口：刻度非墙钟时间、`Failed` 不可达、阶段 2/3/4 告警恒空）、**B-68**（需求 §15「Geometry 独立于 Topology」与 `EXIT-007`「独立于 Decomposition」是两条不同约束，且 §15 在 `aggregate_overall(&Mesh, &TopologyGraph)` 的签名下**不成立**）、**B-69**（`rig_compiler::CompileError` 未接入管线 ＋ 4 个 `CompileStage` 失败分支零覆盖）、**B-70**（「不挂起」无看门狗）—— 均 **待决策** ⇒ 合計 **66 → 70**、待决策 **32 → 36**。**升版 0.3.7**：根 `[workspace.package]` ＋ **4 处**成员间 path 依赖字面量；`cargo update --workspace --offline --verbose` ⇒ **Locking 4 packages** ＋ **53** 个第三方依赖**全部 `Unchanged`**，`Cargo.lock` 的 diff **恰为 4 行**。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` は §7.37 を追記したが**版本は v10.0 のまま**。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.20 | 2026-12-25 | 第 36 轮（**同轮第二段**）：**修复 CI `system-test` job 的潜伏缺陷（`-j 0`） ＋ 矩阵 §17.1.2 变异统计脱钩 ＋ 升版 0.3.8**（审计 §7.37.10 / §7.37.12 / §7.37.13）。**缺陷（红灯实录）**：`v0.3.7` 推送后 CI run `51850433096` 的 `system-test` job **红**（其余 **8** job 绿；`Release` run `51850435292` **5 / 5** 绿 ⇒ 三平台产物已生成）⇒ 日志实录 `error: jobs may not be 0`（exit **101**）—— 三个执行器脚本把 `-Jobs 0` **原样**交给 cargo 的 `-j`，而 cargo **拒绝** `-j 0`。**溯源**（`git log -S`）：缺陷**出生于 `1836ae4`（第 31 轮，2026-12-23）** —— 同一提交引入 CI 的 `system-test` job（传 `-Jobs 0`）与 `run_st_acceptance.ps1` 的 `-j $Jobs`；`540e274`（第 35 轮）与 `65e6c0d`（第 36 轮）各沿用同一写法 ⇒ 共 **3** 处；因 v0.3.0 ~ v0.3.6 **从未 push**（最后推送的 tag 是 `v0.2.0`，2026-12-21）⇒ CI **从未执行过**该路径 ⇒ **潜伏 5 轮**。**修复**：三个脚本统一改为「`Jobs <= 0` ⇒ **不传** `-j`」（cargo 默认即用满核）；以 **CI 实际使用的 `-Jobs 0`** 本地复跑三执行器**全绿**（`acceptance_pass_rate` **0.625** ／ `scenario_pass_rate` **0.5714** ／ `exit_criteria_pass_rate` **0.5** ＋ `exit_criteria_closure_rate` **0.5**）；缺陷复现证据保留（`cargo build -p uai-cli -j 0` 仍 exit 101）。**矩阵脱钩（B-72）**：第 35 轮台账声称「M-OBS-1 ⇒ 累计 53 条」，但矩阵 §17.1.2 的**第九組**从未补入、合计仍写「累計 52 条 ＝ 有牙齿 48 ／ 空転 4」⇒ 本轮**补入第九組**（方法 / 結果 / 注意点 3 行）并把合计更正为 **53 条 ＝ 有牙齿 49 ／ 空転 4**（M-OBS-1 的证据见审计 §7.36）；拆分产物 `docs/02-basic-design/17-traceability-matrix.md` 由 `scripts/split_docs.ps1` **幂等重生成**（`-Check` **0 漂移**）。**BACKLOG**：**B-71**（`-j 0` 潜伏缺陷，**已关闭**）、**B-72**（矩阵与台账脱钩，**已关闭**）⇒ 合计 **70 → 72**、已关闭 **18 → 20**、待决策 **36**（**不变**）。**升版 0.3.8**：根 `[workspace.package]` ＋ **4 处**成员间 path 依赖字面量 ＋ `uai-cli` 对齐注释（共 **6** 处）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` は §7.37.10 / §7.37.12 / §7.37.13 を追記したが**版本は v10.0 のまま**。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.21 | 2026-12-25 | 第 36 轮（**同轮第三段**）：**修复 CI `system-test` job 的第二个潜伏缺陷（B-73：报告分片落点错位 ＋ 旧分片掩蔽）＋ 升版 0.3.9**（审计 §7.37.16 / §7.37.17 / §7.37.19）。**缺陷（红灯实录）**：v0.3.8 的 CI run `51856145644` 的 `system-test` job **红**（其余 **8** job 绿）—— 但 step 5 / step 7（ST 验收 / UC 业务场景）**已绿**（⇒ 第 31 轮遗留的 `-j 0` 缺陷**确已修复**），红的是 **step 9「PoC exit criteria」**；而 `cargo test` 本身 **8 passed / 0 failed**（EXIT=0）⇒ 真正红的是**报告聚合**：「缺失准则分片: EXIT-001~008 ⇒ 记为 fail」× 8 ⇒ `exit_criteria_pass_rate: 0`；同 job 的 artifact 只有 655 B / 664 B（**空报告**）。**根因一（落点错位）**：`cargo test` 把测试进程的 CWD 设为**包根**（`uai-tests/`）、聚合脚本的 CWD 是**仓库根**；CI 传 `-RepoRoot .` ⇒ 报告目录环境变量是**相对**路径 ⇒ Rust 侧 `PathBuf::from(dir)` 原样使用 ⇒ 分片落进 `uai-tests/reports/exit/` ⇒ 仓库根**找不到**。**根因二（旧分片掩蔽 ⇒ 假绿）**：聚合前**不清**旧分片 ⇒ 本轮无产出时读到**上一轮**的分片 ⇒ 报出**过期**结论。**本地实证**：分片 **8** 份**新**文件落在 `uai-tests/reports/exit/`、仓库根 **0** 份新增；同一「零分片」故障下**未修**报 **0.5 / 0.5 假绿**、**已修**报 **0 / 0 红**。**修复**：三个执行器脚本 `$RepoRoot` **绝对化**（`Resolve-Path`）＋ **运行前清掉旧分片**（`-AggregateOnly` 模式不清）；三个 Rust 用例的 `report_dir()` 对**相对**路径**按仓库根解释**（与默认分支同基准）；`.gitignore` 增 `/uai-tests/reports/`。**变异验证 M-REPORT-1 / M-REPORT-2** ⇒ 两者**都有牙齿**（矩阵 §17.1.2 **第十組**，累计 **55** 条 ＝ 有牙齿 **51** ／ 空转 **4**；拆分产物幂等重生成、`-Check` **0 漂移 / exit 0**）。**BACKLOG**：**B-73** 新立并**已关闭** ⇒ 合计 **72 → 73**、已关闭 **20 → 21**、待决策 **36** 不变（校验输出 `BILLING_OK`）。**升版 0.3.9**：根 `[workspace.package]` ＋ **4 处**成员间 path 依赖字面量 ＋ `uai-cli` 对齐注释（共 **6** 处）；`Cargo.lock` 仅 **4** 个成员条目联动（**53** 个第三方依赖全部 `Unchanged`，diff **恰 4 行**）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` は §7.37.16 / §7.37.17 を追記したが**版本は v10.0 のまま**。**他行は第 17 輪の走査結果のまま**（再走査はしていない／遡及改変しない） | Mavis |
| v10.22 | 2026-12-25 | 第 37 轮：**ST / UC 执行器的「空报告绿灯」漏洞（B-74）＋ 版本同步门禁（B-75）**（审计 §7.38）。**缺陷一**：两个聚合脚本把「**0 条场景**」计为 `$failed` = 0 ⇒ 末尾 `if ($failed -gt 0) { exit 1 }` **不触发** ⇒ **空报告也 exit 0** ⇒ v0.3.8 的 CI 里 **ST 与 UC 两步在空报告下是绿灯**（artifact 仅 655 B / 664 B），只有退出准则那步红（那是因为**退出准则脚本**早已把缺失分片补成 `fail`）⇒ **同类缺陷 3 个执行器里只有 1 个被兜住**。**修复**：两个脚本引入**预期 id 清单**（ST **8** 条／UC **7** 条）并**按清单补齐**，缺失记为 `fail` ⇒ 报告条数恒定、缺失必红；**双向验证**（正常 ⇒ 8 条 5/3/0 **0.625** ／ 7 条 4/3/0 **0.5714** 且 exit 0；空报告 ⇒ 8 fail ／ 7 fail 且 **exit 1**）；**变异验证 M-GUARD-1**（机器判定 `M_GUARD_1_OK`）⇒ 守卫**有牙齿**。**缺陷二（自造缺陷）**：v0.3.9 的升版提交 `82d8d06` **漏改** `uai-tests/Cargo.toml` 的 `uai-mock-providers` 一行 ⇒ 字面量停留 `0.3.8`；因 path 依赖是 **caret 需求** ⇒ cargo 解析成功、`Cargo.lock` 不变 ⇒ **静默缺陷**。**修复**：补齐该行 ＋ 新增 `scripts/check_version_sync.ps1`（**零依赖** PowerShell，跨平台）并接入 CI `lint` job 第 **4** 步 ＋ 本地门禁**第 9** 道（`run_ci_gates.ps1` 增 `Exe` 字段以支持**非 cargo** 命令）；**变异验证 M-GATE9-1** ⇒ 门禁**有牙齿**。**本轮第二处自造缺陷（同轮自纠）**：文档补丁 helper 把 CRLF 文本插进 LF 文本再统一转 CRLF ⇒ `CHANGELOG.md` 产生 **41 个 `CR CR LF`** ⇒ 已按字节折叠 ⇒ 复核 **0 CRCRLF / 0 孤立 CR**。**BACKLOG**：**B-74 / B-75** 新立并**已关闭** ⇒ 合計 **73 → 75**、已关闭 **21 → 23**、待决策 **36** 不变（校验输出 `BILLING_OK`）。**§2.1 に HEAD 対照注記を 1 ブロック追記**（`lint` job 増第 **4** ステップ、**job 数は 9 のまま**）。**§2.2.3 は同期対象なし**（本輪で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` は §7.38 を追記したが**版本は v10.0 のまま**。**他行は第 17 輪の走査結果のまま**／遡及改変しない） | Mavis |
| v10.23 | 2026-12-26 | 第 38 轮：**重复分片检测失效回归的修复（B-76）＋ 三执行器口径统一 ＋ B-33 闭环**（审计 §7.39）。**缺陷（回归取证 `M_DUP_REGRESSION_CONFIRMED`）**：第 37 轮为修 B-74 引入的「按预期 id 清单补齐」**按清单构造报告** ⇒ 补齐后 `$results` 恒为「一 id 一条」⇒ 互异性检查**永远不可能触发** ⇒ 重复分片被**静默取首个**（`pass` 判定下旧脚本 exit 1，第 37 轮版 exit 0 且 KPI 由 **0.625** 静默抬高到 **0.75**）。**修复**：互异性检查移到**原始分片集合**（补齐之前）＋ 三执行器统一为「**告警（id ＋ 份数 ＋ 文件名）＋ 门禁红**」。**验证（`M_DUP_FIX_OK` / `M_DUP_ATTRIB_OK`）**：9 组（3 脚本 × 3 判定值）新版 **9/9 全红**；旧版 EXIT 在 `pass` / `partial` 下为**绿** ⇒ 实证三执行器口径原本不一致。**B-33 闭环**：真实 CI run `51915459773` 的 `build` job 产出 artifact `uai-cli-linux-x86_64`（**1 459 347 B**）确实上传 ⇒ ①②③ 全部满足。**§2.1 追加第 38 轮 HEAD 对照注记**（`ci.yml` / `release.yml` 本轮**无改动**，job 数仍 **9**；旧值**不溯及改写**）。 | Mavis |
| v10.24 | 2026-12-27 | 第 39 轮：**§12.7.5 `throughput` 度量的「已算未取」断链修复 ＋ KPI 契约校验器 ＋ B-77 / B-78 登记**（审计 §7.40）。**断链**：`st_acceptance.rs` 算出并写出 `ST-AC-04-metrics.json`（注释明写「供聚合脚本取用」），但聚合器的分片扫描**必须**排除 `*-metrics.json`（否则被当第 9 个场景 ⇒ KPI 污染）⇒ 该指标**从未进入报告**。**修复**：按名读取度量文件 ⇒ ST 报告新增 `throughput_assets_per_sec`（缺失记 `null` ＋ 告警，**不编造**）；新增 `scripts/check_kpi_contract.ps1`（**零依赖**、跨平台）—— **由明细独立重算** KPI 并与报告汇总字段逐项比对，不一致即 exit 1，**内嵌于三个执行器**（CI `system-test` job 的 job 数 9 / 步骤数 3 **均不变** ⇒ 不产生空转门禁）。**变异验证 M-KPI-1**（`M_KPI_1_OK`）：基线绿；篡改 `acceptance_pass_rate` ⇒ 红；篡改度量文件吞吐 ⇒ 红；变异 writer（partial 计入 passed）⇒ 红；还原 ⇒ 绿。**BACKLOG**：新立 **B-77**（§7.5 剩余 4 个度量未实现 —— 待决策）与 **B-78**（`AGENTS.md` §1 的 workspace 版本字面量被第 38 轮升版漏改 ⇒ 本轮随升版修正；文档里的版本字面量**无机械守卫** —— 待决策）与 **B-79**（BACKLOG 主表 **10** 行的单元格数 ≠ 表头 **7** 列 ⇒ 渲染时「状态」列错位或丢失；账单自检读原始文本故不受影响 —— 待决策）⇒ 合计 **76 → 79**、待决策 **36 → 39**、已关闭 **25**（不变）（校验输出 `BILLING_OK`）。**§2.1 追加第 39 轮 HEAD 对照注记**（`ci.yml` / `release.yml` 本轮**无改动**，job 数仍 **9**；旧值**不溯及改写**）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` は §7.40 を追記したが**版本は v10.0 のまま**。**他行は第 17 輪の走査結果のまま**／遡及改変しない） | Mavis |
| v10.25 | 2026-12-28 | 第 40 轮：**第 39 轮自造缺陷的同轮自纠（KPI 契约校验器的字段覆盖缺口）＋ 表格块渲染缺陷的并入**（审计 §7.41）。**缺陷一（自造）**：第 39 轮新增的 `scripts/check_kpi_contract.ps1` 只覆盖部分汇总字段 —— `exit_criteria_with_manual_residue` 既非必备字段也不比对、`latency_p50/p95/p99_ms` 仅查存在 ⇒ 变异实测：残留计数改 99 / p95 改 999999.99 / 删除该字段**均仍 exit 0（假绿）**，对照组 `exit_criteria_passed` 改 5 ⇒ exit 1（红）。**修复**：新增 §4b（残留计数重算比对）＋ §4c（延迟分位按执行器同一算法重算比对）＋ `ResidueField` 契约（**＋40 / −1** 行）。**变异验证 M-KPI-2**：基线三份真实报告 **3/3 绿**（无假红）、**7 组**变异 **7/7 全红**。**缺陷二（既存）**：全仓 `docs/` **272** 份 `.md` 扫描「以竖线开头但块内无分隔行」命中 **7** 处（BACKLOG **2** ＋ 台账 **4** ＋ 审计 **1**）⇒ 追加行渲染成段落文本；本轮并入 **6** 处（删截断空行），审计 §7.28 的 **1** 条孤儿行（被引用块隔开）另立 **B-82**（待决策）。**更正**：B-79 ② 的「原意不明」系误判（该管道位于 `--kind` 的 `joint` 与 `region` 两取值之间，是 CLI 语法，`uai-cli/src/main.rs:198-200` / `:740-748` 可证）；B-79 的「68 行是 7 列」实为 **66** 条数据行（68 含表头与分隔行）。**BACKLOG**：新立并关闭 **B-80 / B-81**、新立 **B-82 / B-83 / B-84**（待决策）⇒ 合计 **79 → 84**、待决策 **39 → 42**、已关闭 **25 → 27**（校验输出 `BILLING_OK`）；**同轮追加 B-85 / B-86 / B-87 后**（审计 §7.41.13 ／ §7.41.17）⇒ 合计 **87**、待决策 **45**、已关闭 **27**（复校 `BILLING_OK`）。**§2.1**：本轮 `ci.yml` / `release.yml` **无改动**（job 数仍 **9**）⇒ **不追加** HEAD 对照注记（旧值不溯及改写）。⚠️ **本轮未发布**：升版 / 合 `main` / tag / `push` **均未执行**（发布须 owner 明确确认）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` は §7.41 を追記するが**版本は v10.0 のまま**。**他行は第 17 輪の走査結果のまま**／遡及改変しない） | Mavis |
| v10.26 | 2026-12-29 | 第 40 轮（**同轮追加 B-88**）：**新立并关闭 B-88 —— 发布执行清单缺失「门禁后重跑三执行器 ＋ 同步文档数值」步骤**（审计 §7.41.22）。**缺口**：§7.41.17 只覆盖升版 0.3.13 的**版本字面量落点**，不含发布执行序列；而门禁第 3 道会**重写** `reports/` 分片与 `ST-AC-04-metrics.json`（§7.40.10 末 ／ §7.41.8），且耗时分位随执行波动 ⇒ 升版后若不同步，§7.41.8 ／ §7.41.16 记录的报告数值将与实际报告**脱钩**（R7-02 ／ B-72 ／ B-79 同型）。**补齐**：审计新增 §7.41.22（**10** 步执行清单 ＋ 每步的「依据与不做的后果」＋ 与 §7.41.17 的互补关系说明）；BACKLOG 新立 **B-88** 并同轮关闭 ⇒ 合计 **87 → 88**、已关闭 **27 → 28**、待决策 **45**（不变）（复校 `BILLING_OK`）。**§2.1**：本轮 `ci.yml` ／ `release.yml` **无改动**（job 数仍 **9**）⇒ **不追加** HEAD 对照注记。⚠️ **本轮仍未发布**：升版 / 合 `main` / tag / `push` **均未执行**（发布须 owner 明确确认；60 秒超时自动选择不构成授权）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` は §7.41.22 を追記するが**版本は v10.0 のまま**。**他行は第 17 輪の走査結果のまま**／遡及改変しない） | Mavis |
| v10.27 | 2026-12-29 | 第 40 轮（**同轮追加 B-89**）：**新立 B-89 —— 文档记录的报告数值与实际报告 JSON 之间无机械守卫**（审计 §7.41.24）。**取证**：`scripts/` 全量检索**无任何脚本**读取 `docs/` 并与报告 JSON 比对（`check_kpi_contract.ps1` 只比对同一份报告内部）⇒ §7.41.22 清单第 4 步是**纯人工转录**（约 18 个数值 → 3 处文档位置），与 B-72 ／ B-79 ／ R7-02 同型。**为何不擅自实现**：报告是 gitignored 生成物 ⇒ 干净树**无报告可校验** ⇒ 另立 CI step 会成**空转门禁**；且延迟分位与吞吐随执行波动 ⇒ 只能比对稳定字段。⇒ 收敛为**三个可执行选项**（内嵌于三执行器 ／ 发布前一次性校验脚本 ／ 维持人工）交 owner 裁定。**账单**：合计 **88 → 89**、待决策 **45 → 46**、已关闭 **28**（不变）（复校 `BILLING_OK`）。**§2.1**：本轮 `ci.yml` ／ `release.yml` **无改动**（job 数仍 **9**）⇒ **不追加** HEAD 对照注记。⚠️ **本轮仍未发布**：升版 / 合 `main` / tag / `push` **均未执行**（发布须 owner 明确确认）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ —— `BACKLOG.md` と `ADVERSARIAL_AUDIT.md` は §7.41.24 を追記するが**版本は v10.0 のまま**。**他行は第 17 輪の走査結果のまま**／遡及改変しない） | Mavis |
| v10.28 | 2026-12-29 | 第 40 轮（**同轮追加 · 发布前置条件实测**）：**主 checkout `D:\Rigin` 存在 2 个未跟踪且未被忽略的 `models/` 生成物 ⇒ B-85 的前提更正 ＋ 清单补前置条件**（审计 §7.41.25）。**取证（只读）**：`architecture.json`（70 349 B，**39** 节点 ／ **96** 边）与 `evidence.json`（50 378 B，`revision` ＝ `29af3d1`），mtime 均为 2026-12-19 14:38:10 ⇒ 第 19 轮 **B-06** 的产物；`check-ignore` exit **1**（未被忽略）、`ls-files` 命中 **0**（未跟踪）；**17** 个 worktree 中只有主 checkout 有未提交内容，其余 **16** 个完全干净。**对 B-85 的更正**：原记「当前工作树该目录不存在」是在 lane worktree 上测得，**对主 checkout 不成立**（旧表述按时点保留，不溯及改写）。**对发布的影响**：本轮 10 个提交未触碰 `models/` ⇒ FF 合并**当前不阻塞**；但 `D:\Rigin` 上的 `git add -A` 会将其入库（先于 B-41 裁定）；若将来有提交新增该路径，FF 合并会被拒绝。**处置**：属 B-85 ／ B-41 的 owner 裁定；本轮**不擅自处置**（`AGENTS.md` §5 严禁在主 checkout 上读写，且本机安全策略拦截删除）。**清单**：§7.41.22 追加「前置条件」段（步骤 7 之前须确认两个目标 worktree 干净且无未忽略生成物）。**账单**：**89 / 46 / 28 不变**（B-85 仍为待决策；复校 `BILLING_OK`）。⚠️ **本轮仍未发布**（须 owner 明确确认）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ） | Mavis |
| v10.29 | 2026-12-29 | 第 40 轮（**同轮追加 · 本地环境前置条件实测 ＋ 计数更正**）：**新立 B-90 —— 发布序列会用到的脚本默认 target 落在余量紧张的盘**（审计 §7.41.27）。**实测**：`run_ci_gates.ps1` 的 `-TargetDir` 默认 `E:\DevCache\cargo\target-rigin-gates`（**不存在** ⇒ 冷构建）；三个执行器默认 `%TEMP%\rigin-*-target`（**均不存在** ⇒ 三个独立冷构建，落在 C:）；余量 **E: 0.18 GB ／ C: 20.38 GB ／ F: 1289.12 GB**，空闲内存 **6.15 GB**；本轮 warm target `F:\DevCache\cargo\target-rigin-q7` ＝ **1.46 GB**。**风险**：§7.41.22 步骤 2 ／ 3 未写 `-TargetDir` 与 `-Cargo` ⇒ 按字面执行会冷构建；本轮已实证同型失败（§7.41.8：E: 0.06 GB ⇒ `os error 112`、exit 101）。**并行度已兜住**（门禁 2~8 硬编码 `-j 1`、执行器 `-Jobs` 默认 1）。**处置**：清单侧本轮已补（§7.41.22 追加「本地环境前置条件」段）；脚本默认值侧属 owner 裁定（B-90，待决策）—— 本轮**不擅自改**。**计数更正（对 v10.28 行）**：worktree 总数实测 **16**（非 17）、其余 **15** 个（非 16）—— v10.28 的旧数字按**时点**保留、不溯及改写；结论不变（隐患仍只在主 checkout `D:\Rigin`）。**账单**：合计 **89 → 90**、待决策 **46 → 47**、已关闭 **28**（不变）（复校 `BILLING_OK`）。⚠️ **本轮仍未发布**（须 owner 明确确认）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ） **同轮自纠 2 处补丁 helper 自造缺陷（审计 §7.41.29）**：⑫ 阶段 S 首次运行在**双引号**字符串里写 Markdown 反引号 ⇒ 写入**裸 CR**（自检只查 `CR CR LF` 与 `LF == CRLF` ⇒ **漏检**）⇒ 立即**从备份还原**（零净写入）；⑬ 阶段 S2 拼接两节漏空行 ⇒ §7.41.28 标题前缺空行（**渲染正确**、风格不一致）⇒ 阶段 T 补齐并加断言。**账单不变**（**90** ／ **47** ／ **28**）。| Mavis |
| v10.30 | 2026-12-30 | 第 40 轮（**发布前只读复验**，审计 §7.41.30）：**复验既有记录在 HEAD 仍成立** —— ① §7.40.12 的 431 段求和证据：`gate-3-test.log`（**34474** B）仍在、**15** 段、求和 **431**、每段 `0 failed`；② §7.41.16 的报告标量一致性：三份报告重新读取后逐项比对**全部一致**（含 ST 吞吐 **0.484515679605714**，与度量文件**逐值相等**；三份报告 mtime 均**早于**本轮末次提交 ⇒ 其后未重跑执行器）；③ KPI 契约校验器独立复跑三份 ⇒ 均 `KPI_CONTRACT_OK`、exit 0。**本轮新增实测**：对全部 **9 份**门禁日志检索 `ALL GATES PASSED` ⇒ **0 命中** ⇒ 聚合行确实只有控制台输出（§7.41.16 此前为推断）。**仍未闭合**：§7.41.8 首次复跑失败叙事无日志留存；verifier 仍因 Token Plan 上限中途失败（结论不采信）。**账单不变**（**90** ／ **47** ／ **28**）。⚠️ **本轮仍未发布**（须 owner 明确确认）。**§2.2.3 は同期対象なし**（本轮で版本が上がったのは本台账のみ） **同轮自纠 ⑭（审计 §7.41.31）**：阶段 U 首次运行的自检用「＝ **431**」作唯一性字面量，与既有正文（`:5015` ／ `:6239`）碰撞 ⇒ 误判 ＋ 从备份还原（**零净写入**）；修正版改为「写盘前 **0 命中预检** ＋ 结构性行数断言（6822 ＋ 18 ＝ 6840 实测吻合）」，并把 §7.41.30 的措辞由「新发现」更正为「**既有记录在 HEAD 复验成立**」（431 段求和已记于 §7.40.12、报告标量一致性已记于 §7.41.16）。| Mavis |

## 0.2 承認体系

| 役割 | 氏名 | 承認状態 | 日付 |
|---|---|---|---|
| 設計システム責任者 | （未指定） | 未承認 | — |
| 技術責任者 | （未指定） | 未承認 | — |
| レビュー委員長 | （未指定） | 未承認 | — |

## 0.3 参照文書一覧

| 文档 ID | 文書名 | 関係 |
|---|---|---|
| （spec） | Universal GemArc 5D Design Atlas v10.0 | 上位依拠（`source_and_truth` / `capture`） |
| G5D10-SRC-002 | 0D 存在性判定 | 下流 |
| G5D10-SRC-003 | 実装ゲート監査 | 下流 |

## 0.4 適用範囲と読者

本書は**「どこから，采取ったか」を確定する文書**である。状態判定は
[0D 判定](0D-Existence-Assessment.md) と [ゲート監査](Implementation-Gate-Audit.md) が担う。
読者：全員。特に本資料を根拠に実装に着手する者。

---

## 1. 出典登録

| 字段 | 値 | 確認方法 |
|---|---|---|
| 出典 ID | `SRC-RIGIN-LOCAL` | — |
| 種別 | ローカル工程（作業ワークツリー） | ディレクトリ実在 |
| 役割 | `primary`（目標事実の主要根拠） | v10 `roles.primary` |
| 絶対パス | `D:\Rigin` | 実在確認 |
| remote | `origin https://github.com/UlyssesLeoLee/Rigin.git` | `git remote -v` |
| ブランチ | `main` | `git rev-parse --abbrev-ref HEAD` |
| HEAD（revision） | `d31549e986f0ed721940cb481b63bab2638707ec` | `git rev-parse HEAD` |
| 最終コミット日 | `2026-09-19` | `git log -1 --format=%ad --date=short` |
| コミットメッセージ | **本資料では逐語引用しない** | 本機コンソールが CP932 のため出力が文字化けし、本文が信頼できないため |

### 1.1 ワークツリー状態

| 項目 | 実測 |
|---|---|
| 追跡済みファイルの変更 | **25 件**（`docs/` 内のみ。全て本会话が 6. 節の断链修正で行ったもの） |
| 未追跡エントリ | **2 件**：`docs/13-gemarc-5d-atlas-v9.0/`、`docs/14-gemarc-5d-atlas-v10.0/` |
| 本資料の新規作成 | `docs/14-gemarc-5d-atlas-v10.0/`（未追跡・未コミット） |

> 📌 v10 `execution_and_delivery.collaboration.preflight` は「他人の未コミット内容を上書きしない」ことを求める。
> 追跡済みファイルの変更は **25 件**で、**すべて本 Mavis セッションが断链修正で行ったもの**であり、他人の未コミット内容は上書きしていない。ソースコード（`uai-*`）の変更は **0 件**。

## 2. `capture` 8 項の達成状況

v10 が要求する取得項目について、**実際に採れたか**だけを記録する。

| # | capture 項目 | 状態 | 実測値・理由 |
|---|---|---|---|
| 1 | 実際の repo remote | **Present** | `origin https://github.com/UlyssesLeoLee/Rigin.git` |
| 2 | ブランチと Commit SHA | **Present** | `main` / `d31549e986f0ed721940cb481b63bab2638707ec` |
| 3 | シンボル／AST | **Partial** | AST 解析は未実施。`pub` 項目の行番号走査による**テキスト抽出**で代替。抽出方法のため精度は `Inferred` 扱い |
| 4 | ソースパスおよび行番号 | **Present** | 全 13 `.rs` のファイル名・総行数・`pub` 項目行番号・`#[test]` 件数を取得 |
| 5 | インターフェースと DB Schema | **Unknown** | DB 系 crate 依存・schema ファイル・マイグレーションのいずれもリポジトリに存在しない。**Absent ではなく Unknown** |
| 6 | テスト／実行トレース | **Present** | **実行済み**（§4）。`cargo 1.98.0` は PATH 外の固定パスに存在し、`cargo test --workspace --offline` の trace を取得（51 passed / 0 failed / 9 ignored） |
| 7 | デプロイ設定 | **Present**（2026-12-18 実測） | `.github/workflows/ci.yml`（**唯一の CI 定義**）を読了し、CI 事実を **§2.1** に登記。v10.0 時点では `.github/` 未読のため `Unknown` だった（BACKLOG **B-11** の処置を実行） |
| 8 | 設計ファイル版 | **Present**（2026-12-19 実測） | `docs/` 全 **271** `.md` を走査し、**帰属文書 ID 60 種すべてが版本を持つ（欠落 0）** ことを確認。ID 別最新版本は **§2.2.3**。**ID を一切持たない 17 ファイル**は §2.2.4 ＋ BACKLOG **B-35**。v10.0 時点の記載（247 ファイル・72 ID・`UAI-BD-001 v0.3` サンプリング）は**遡及改変しない**（差の要因は未特定） |

**取得率**：Present **6** / Partial 1 / Unknown **1**（8 項目中）。v10.0 時点の 4 / 2 / 2 から、項目 7（CI）と項目 8（設計ファイル版）が Present へ更新。

## 2.1 CI 事実（`.github/workflows/ci.yml` 読了、2026-12-18 実測）

本リポジトリの CI 定義は **`.github/workflows/ci.yml` の 1 ファイルのみ**（`.github/` 配下に他の workflow は存在しない）。

| 項目 | 実測 |
|---|---|
| トリガ | `pull_request`（`branches: [main]`）／ `push`（`branches: [main]`）。**schedule / release トリガなし** |
| 環境変数 | `CARGO_TERM_COLOR: always` ／ **`RUSTFLAGS: "-D warnings"`** ／ `RUST_BACKTRACE: "1"` |
| ツールチェーン | `dtolnay/rust-toolchain@1.98.0`（`lint` job のみ `components: rustfmt, clippy`）。**本機実測 `rustc 1.98.0` / `cargo 1.98.0` と一致** |
| キャッシュ | `Swatinem/rust-cache@v2`（全 3 job） |
| job `lint` | `cargo fmt --all -- --check`（`:24`）／ `cargo clippy --all-targets --all-features -- -D warnings`（`:25`） |
| job `test` | `cargo test --all-features --no-fail-fast`（`:34`）／ `cargo test --doc`（`:35`） |
| job `build` | `cargo build --release --workspace`（`:44`）＋ `actions/upload-artifact@v4`（`:45-49`） |
| 実行 OS | 全 job `ubuntu-latest` |

**門禁の対応関係**：設計文書が主張する「CI 門禁 5 条」は上記と**一致する**（fmt / clippy / test / doc / release build）。

**⚠️ 読了で判明した欠陥（BACKLOG 登録済み）**：

1. **B-33（成果物アップロードが一度も機能していない）**：`runs-on: ubuntu-latest` なのに
   `path: target/release/uai-cli.exe`（`:48`）を指定。Linux 成果物名に `.exe` は付かず
   （`uai-cli/Cargo.toml` の `[[bin]] name = "uai-cli"`）、当該ファイルは**必ず存在しない**。
   さらに `if-no-files-found: warn`（`:49`）によりステップは**失敗しない** ⇒
   CI は緑のまま、**成果物は一度もアップロードされない**。
   **2026-12-18 修正（①②）**：`path: target/release/uai-cli` ＋ `if-no-files-found: error`。
   **③ 実測は未実施**（本機では GitHub Actions を起動できない）⇒ B-33 は `待取证` のまま。
2. **B-34（門禁の加固項目）**：`--locked` 不在（`Cargo.lock` の整合を検証しない）／
   依存セキュリティスキャン不在（`cargo audit` 等なし）／`timeout-minutes` 未設定／
   release workflow 不在。

> 📌 **HEAD 対照注記（2026-12-20 第 23 輪実測、行値は書き換えない）**
>
> 上表は **2026-12-18 の読了時点の値**。同日時点の HEAD（dev → main の合并後）では
> `.github/workflows/ci.yml` は **6 job 版**に差し替わっており、**上表の行値と一部不整合**：
>
> | 項目 | 2026-12-18 登記（上表） | HEAD 実測（2026-12-20） |
> |---|---|---|
> | job 数 | **3**（`lint` / `test` / `build`、全 `ubuntu-latest`） | **6**（`lint` / `test` / `docs` / `msrv` / `windows` / `build`；`windows` job は `windows-latest`） |
> | トリガ | `main` のみ | `main` **＋ `dev`**（`push` / `pull_request` とも） |
> | 並行制御 | なし | `concurrency` グループ追加（PR の過期 run のみ取消） |
> | release workflow | **不在**（B-34 の指摘事項） | **`.github/workflows/release.yml` 新規あり** —— `v*` tag 觸発：verify ＋ `cargo publish --dry-run -p uai-core` ＋ 三平台 build ＋ artifact upload |
> | `docs` 門禁 | （なし） | `cargo doc --no-deps --workspace`（`RUSTDOCFLAGS: -D warnings`） |
>
> 出典：`ci.yml` / `release.yml` の HEAD 実読（B-34 の残項目は**依然として未closed**）。
> 本注記は**新登記**であり、上表の旧値（3 job / `main` のみ / release workflow 不在）は
> **書き換えていない**（遡及改変しない）。

> 📌 **HEAD 対照注記（2026-12-23 第 30 輪実測、行値は書き換えない）**
>
> `ci.yml` に **第 7 個目の job `system-test`** が追加された（commit `1836ae4`、
> 監査 §7.31.5）。上表の旧値と第 23 輪の 6 job 値も**書き換えていない**。
>
> | 項目 | HEAD 実測（2026-12-23、第 30 輪） |
> |---|---|
> | job 数 | **7**（`lint` / `test` / **`system-test`** / `docs` / `msrv` / `windows` / `build`） |
> | 新規 job `system-test` | **ST fast（`AC-01~08`）** ＋ `reports/st/` artifact（`actions/upload-artifact@v4`、`if-no-files-found: error`）；実行は `pwsh -File scripts/run_st_acceptance.ps1 -RepoRoot . -TargetDir "${{ github.workspace }}/target" -Jobs 0`。`UAI-ST-001` §13 が要求する「PR 推送 ⇒ ST fast 阻止 merge」の**RSpec 例の `.py` 形態は本倉では再現不可**（本機 Python なし ⇒ `scripts/*.py` 15 個が実行不能）⇒ **PowerShell 等価物**で代替（逸脱は監査 §7.29 に登記済み） |
> | 既知の重複 | `test` job の `cargo test --all-features` は既に `st_acceptance` の **8 ケース**を含む ⇒ `system-test` と **実行が重複**。`system-test` の価値は ① `reports/st/` artifact の生成 ② ST 失敗時に job 名が直接 ST を指すこと（§13 の「阻止 merge」を job 状態で判定可能にする） |
> | B-34 の残項目 | `--locked` 不在／依存脆弱性スキャン不在／`timeout-minutes` 未設定／release workflow は §2.1 第 23 輪注記のとおり `v*` tag 触発で**存在** ⇒ いずれも**依然として未closed**（本輪で変更なし） |

> 📌 **HEAD 対照注記（2026-12-24 第 32 輪実測、行値は書き換えない）**
>
> `ci.yml` は **9 job 版** —— 第 31 輪の **`docs-drift`**（第 8 個目の job、commit `81f34e7`）と
> 第 32 輪の **`fixture-drift`**（第 9 個目の job、commit `f50f7b6`）が追加済み。
> 上表の旧値（3 job）、第 23 輪の 6 job 値、第 30 輪の 7 job 値も**書き換えていない**。
>
> | 項目 | HEAD 実測（2026-12-24、第 32 輪） |
> |---|---|
> | job 数 | **9**（`lint` / `test` / `system-test` / `docs` / **`docs-drift`** / `msrv` / `windows` / `build` / **`fixture-drift`**） |
> | 第 8 個目 `docs-drift`（第 31 輪） | **文档产物漂移门禁** —— `pwsh -File scripts/split_docs.ps1 -Check` ＋ `pwsh -File scripts/generate_index.ps1 -Check`（拆分产物与目录索引必须与源**逐字节一致**）；换行口径 `[Environment]::NewLine]`、「大小」列按 **LF 归一**计量 ⇒ 跨平台可比。監査 §7.32 |
> | 第 9 個目 `fixture-drift`（第 32 輪） | **夹具漂移门禁** —— `pwsh -File scripts/gen_edge_case_fixtures.ps1 -Check`（`tests/fixtures/edge_cases/` の **8** 份 `.obj` 必须与生成器**逐字节一致**）。**刻意跑在 `windows-latest`**：夹具几何含 `sin`/`cos`/`sqrt`，Python の `math.*` と .NET の `System.Math.*` 在**同一平台**上调用同一套 libm ⇒ 逐位相同；**跨平台**理论上可能差最后 1 ULP，而入库夹具是 **Windows 上生成**的版本 ⇒ **本机无 Linux 环境 ⇒ 跨平台行为未能实测，登记 ⏳**。監査 §7.33 |
> | B-34 の残項目 | `--locked` 不在／依存脆弱性スキャン不在／`timeout-minutes` 未設定／release workflow は §2.1 第 23 輪注記のとおり `v*` tag 触発で**存在** ⇒ いずれも**依然として未closed**（本輪で変更なし） |

> 📌 **HEAD 対照注記（2026-12-25 第 35 輪実測、行値は書き換えない）**
>
> `ci.yml` は **9 job 版のまま**（**job 数は変わらない**）だが、`system-test` job が
> **2 ステップ化**され、**artifact が 2 個**になった（第 35 輪：ST 業務シナリオ
> `UC-01~09` の実行を追加）。上表の旧値（3 job）、第 23 輪の 6 job 値、
> 第 30 輪の 7 job 値、第 32 輪の 9 job 値も**書き換えていない**。
>
> | 項目 | HEAD 実測（2026-12-25、第 35 輪） |
> |---|---|
> | job 数 | **9**（**不変**）—— 追加されたのは **job ではなく step** |
> | `system-test` の 2 ステップ | ① **ST fast（`AC-01~08`）**：`pwsh -File scripts/run_st_acceptance.ps1 -RepoRoot . -TargetDir "${{ github.workspace }}/target" -Jobs 0` → artifact `st-report`（`reports/st/`）；② **ST 業務シナリオ（`UC-01~09`）**：`pwsh -File scripts/run_st_uc_scenarios.ps1 -RepoRoot . -TargetDir "${{ github.workspace }}/target" -Jobs 0` → artifact `st-uc-report`（`reports/st-uc/`）。**2 つの集合は別物** ⇒ **2 つのレポートディレクトリ** ＋ **2 つの KPI**（`acceptance_pass_rate` と `scenario_pass_rate`）⇒ **互いに汚染しない**（各集約スクリプトは自分の集計产物を「ファイル名 ＋ 内容」で二重除外 ⇒ 冪等）。監査 §7.36 |
> | 既知の重複 | `test` job の `cargo test --all-features` は `st_acceptance` の **8 ケース** ＋ `st_business_scenarios` の **7 ケース**を含む ⇒ `system-test` と **実行が重複**。`system-test` の価値は ① `reports/st/` と `reports/st-uc/` の **2 つの artifact** ② ST 失敗時に job 名が直接 ST を指すこと |
> | B-34 の残項目 | `--locked` 不在／依存脆弱性スキャン不在／`timeout-minutes` 未設定／release workflow は §2.1 第 23 輪注記のとおり `v*` tag 触発で**存在** ⇒ いずれも**依然として未closed**（本輪で変更なし） |

> 📌 **HEAD 対照注記（2026-12-25 第 36 輪実測、行値は書き換えない）**
>
> `ci.yml` は **9 job 版のまま**（**job 数は変わらない**）だが、`system-test` job が
> **3 ステップ化**され、**artifact が 3 個**になった（第 36 輪：**PoC 退出準則
> `EXIT-001~008`** の実行を追加）。あわせて `test` job に **EXIT-007 の
> モジュール隔離ステップ**が 1 つ増えた。上表の旧値（3 job）、第 23 輪の 6 job 値、
> 第 30 輪の 7 job 値、第 32 輪 / 第 35 輪の 9 job 値も**書き換えていない**。
>
> | 項目 | HEAD 実測（2026-12-25、第 36 輪） |
> |---|---|
> | job 数 | **9**（**不変**）—— 追加されたのは **job ではなく step** |
> | `system-test` の 3 ステップ | ① **ST fast（`AC-01~08`）**：`pwsh -File scripts/run_st_acceptance.ps1 …` → artifact `st-report`（`reports/st/`）；② **ST 業務シナリオ（`UC-01~09`）**：`pwsh -File scripts/run_st_uc_scenarios.ps1 …` → artifact `st-uc-report`（`reports/st-uc/`）；③ **PoC 退出準則（`EXIT-001~008`）**：`pwsh -File scripts/run_exit_criteria.ps1 …` → artifact `exit-report`（`reports/exit/`）。**3 つの集合は別物** ⇒ **3 つのレポートディレクトリ** ＋ **3 つの KPI**（`acceptance_pass_rate` / `scenario_pass_rate` / `exit_criteria_pass_rate` ＋ `exit_criteria_closure_rate`）⇒ **互いに汚染しない**。退出準則の実行は**プロセス内**経路 ⇒ `cargo build -p uai-cli` を**先行させる必要がない**（`run_st_acceptance.ps1` / `run_st_uc_scenarios.ps1` とは**異なる**）。監査 §7.37 |
> | `test` job の EXIT-007 隔離ステップ | `cargo test -p uai-core --lib topology` ＋ `cargo test -p uai-core --lib evidence::` —— `UAI-POC-EXIT-007` の「検証方法」＝ **CI テスト報告** ⇒ 全量 `cargo test --all-features` だけでは**報告上、この 2 モジュールが単独で走ったことが見えない** ⇒ 専用ステップを追加。フィルタは**モジュール名**（libtest はテスト全パスへの大小文字敏感な部分一致）：`topology` は `topology::tests::*` ＋ `topology_features::tests::*` を、`evidence::` は `evidence::tests::*` を拾う。**`mesh::` は意図的に除外**（mesh 解析は MOD-001 Ingestion、EXIT-007 の範囲外）。ローカル等価物 ＝ `scripts/run_ci_gates.ps1` の**第 7 / 8 道門禁**（**6 道 → 8 道**） |
> | 既知の重複 | `test` job の `cargo test --all-features` は `st_acceptance` の **8 ケース** ＋ `st_business_scenarios` の **7 ケース** ＋ `exit_criteria` の **8 ケース**を含む ⇒ `system-test` と **実行が重複**。`system-test` の価値は ① **3 つのレポート artifact** ② ST 失敗時に job 名が直接 ST を指すこと |
> | B-34 の残項目 | `--locked` 不在／依存脆弱性スキャン不在／`timeout-minutes` 未設定／release workflow は §2.1 第 23 輪注記のとおり `v*` tag 触発で**存在** ⇒ いずれも**依然として未closed**（本輪で変更なし） |

> 📌 **HEAD 対照注記（2026-12-25 第 37 輪実測、行値は書き換えない）**
>
> `ci.yml` は **9 job 版のまま**（**job 数は変わらない**）だが、`lint` job に
> **4 番目のステップ**（「Version sync (workspace vs member path deps)」＝
> `pwsh -File scripts/check_version_sync.ps1`）が 1 つ増えた。これは
> **B-75** の修正 —— 成员間 path 依赖の `version` 字面量は **caret 需求**
> ⇒ 不一致が**静默に** cargo 解決を通過する ⇒ **機械校验が要る**。
> 上表の旧値（3 job）、第 23 輪の 6 job 値、第 30 輪の 7 job 値、第 32 輪 /
> 第 35 輪 / 第 36 輪の 9 job 値も**書き換えていない**。
>
> | 項目 | HEAD 実測（2026-12-25、第 37 輪） |
> |---|---|
> | job 数 | **9**（**不変**）—— 追加されたのは **job ではなく step** |
> | `lint` job の 4 ステップ目 | `pwsh -File scripts/check_version_sync.ps1` —— 根 `Cargo.toml` の `[workspace.package] version` と、**全メンバー** `Cargo.toml` の**path 付き**依存の `version` 字面量を逐一照合 ⇒ 不一致があれば逐条表示して **exit 1**。实测 `MEMBER_PATH_DEPS_CHECKED=4`（`uai-cli` → `uai-core` / `uai-mock-providers`、`uai-mock-providers` → `uai-core`、`uai-tests` → `uai-core` / `uai-mock-providers`）。監査 §7.38 |
> | ローカル等価物 | `scripts/run_ci_gates.ps1` の**第 9 道門禁**（**8 道 → 9 道**）。前 8 道は cargo 呼び出し、第 9 道は**非 cargo**（`Exe` フィールドで実行ファイルを差し替え ⇒ 独立 `pwsh` 子プロセスとして実行し、CI の `pwsh -File` 形態と等価）。**変異検証 M-GATE9-1**：字面量を `0.3.8` に戻すと **exit 1**、復元すると **exit 0** |
> | B-34 の残項目 | `--locked` 不在／依存脆弱性スキャン不在／`timeout-minutes` 未設定／release workflow は §2.1 第 23 輪注記のとおり `v*` tag 触発で**存在** ⇒ いずれも**依然として未closed**（本輪で変更なし） |

> 📌 **HEAD 対照注記（2026-12-26 第 38 輪実測、行値は書き換えない）**
>
> 本輪は **CI 定義を一切変更していない**（`ci.yml` / `release.yml` とも無変更）⇒
> job 数・ステップ構成・各行の値は**すべて第 37 輪の注記のとおり**（job 数 **9**、
> `lint` job 4 ステップ、`system-test` job 3 ステップ ＋ artifact 3 個）。
> 上表の旧値（3 job）、第 23 輪の 6 job 値、第 30 輪の 7 job 値、第 32 輪 /
> 第 35 輪 / 第 36 輪 / 第 37 輪の 9 job 値も**書き換えていない**。
>
> | 項目 | HEAD 実測（2026-12-26、第 38 輪） |
> |---|---|
> | job 数 | **9**（**不変**）—— 本輪の CI 定義は**無変更** |
> | `build` job の成果物 | **実測で閉合**：CI run `51915459773`（v0.3.10 発行コミット）の `build` job（`Build (linux binary)`）が artifact **`uai-cli-linux-x86_64`（1 459 347 B，`expired=false`，`created_at` = 2026-12-26T07:27:46Z）** を**実際にアップロード**。`path: target/release/uai-cli` ＋ `if-no-files-found: error` は在位 ⇒ 成果物欠落時は job が**赤** ⇒ **B-33**（① `path` ② `if-no-files-found` ③ 実測）の**3 条件すべて充足** ⇒ `待取证` → **`已关闭`**（§2.1 の旧記述「③ 実測は未実施」は**書き換えず**、本注記で**追加**する） |
> | 実行器の重複分片口径 | **本輪で統一**：ST / UC / EXIT の 3 実行器すべて「**重複分片 ⇒ 警告（id ＋ 枚数 ＋ ファイル名）＋ 門禁赤**」。ST / UC は §2.45（**補完の直前**）で**元の分片集合**に**対して**検出し、EXIT は警告を**赤に昇格**（第 37 輪までの EXIT は「警告だが緑」）⇒ **3 実行器の口径が不一致**だった事実を**実測で实证**（旧版 EXIT は `pass` / `partial` で exit 0） |

> 📌 **HEAD 対照注記（2026-12-27 第 39 輪実測、行値は書き換えない）**
>
> 本輪も **CI 定義を一切変更していない**（`ci.yml` / `release.yml` とも無変更）⇒
> job 数・ステップ構成・各行の値は**すべて第 38 輪の注記のとおり**（job 数 **9**、
> `lint` job 4 ステップ、`system-test` job 3 ステップ ＋ artifact 3 個）。
> 上表の旧値（3 job）、第 23 輪の 6 job 値、第 30 輪の 7 job 値、第 32 輪 /
> 第 35 輪 / 第 36 輪 / 第 37 輪 / 第 38 輪の 9 job 値も**書き換えていない**。
>
> | 項目 | HEAD 実測（2026-12-27、第 39 輪） |
> |---|---|
> | job 数 | **9**（**不変**）—— 本輪の CI 定義は**無変更** |
> | `system-test` job のステップ数 | **3**（**不変**）—— 本輪で追加した **KPI 契約校験**は**独立した step ではなく**、3 つの実行器スクリプトが報告を書き出した**直後に `&` で呼び出す形**で内蔵** ⇒ **空転門禁を作らない**（毎回必ず実報告を校験する）。監査 §7.40.4 |
> | 新規スクリプト | `scripts/check_kpi_contract.ps1`（**ゼロ依存**、クロスプラットフォーム）—— 報告を**再読込**し、**明細配列だけから** KPI を再計算して報告の集計フィールドと**項目ごとに照合**、不一致なら **exit 1**。**変異検証 M-KPI-1**（`M_KPI_1_OK`） |
> | B-34 の残項目 | `--locked` 不在／依存脆弱性スキャン不在／`timeout-minutes` 未設定 ⇒ いずれも**依然として未 closed**（本輪で変更なし） |

## 2.2 文書バージョン台帳（`docs/` 全量走査、2026-12-19 実測）


BACKLOG **B-14**（「`docs/` 247 份の逐份版本未核」）の処置「批量提取版本并登记」を実行。
`docs/` 配下の **全 `.md` ＝ 271 ファイル**を走査し、**文書 ID 単位**でバージョンを集計した。

### 2.2.1 口径（重要）

| 項目 | 口径 |
|---|---|
| 集計単位 | **ファイルではなく文書 ID**（`UAI-XXX-NNN` / `G5D10-XXX-NNN`）。`docs/01-requirements/` 等は**分章レイアウト**で、版本は `00-document-mgmt.md` の改订履历に集約され、章ファイル自体は版本を持たない（設計通り） |
| 版本の抽出 | ① ヘッダの `**版本**: vX.Y` ② 改订履历テーブル（`\| 版本 \| 日期 \|`）の**全データ行**。同一 ID の複数ファイルは**和集合**を取り、その**最大値**を「最新版本」とする |
| **「60 種」の口径（混同禁止）** | 60 は**各ファイルの最初の ID（＝そのファイルの帰属文書 ID）**による集計。**全文走査で現れる ID（他文書からの参照を含む）は `UAI-*` 77 種 ＋ `G5D10-*` 24 種 ＝ 101 種** —— 別口径であり、**両者を比較してはならない** |
| 走査範囲 | `D:\Rigin\docs` 配下を再帰（`target/` 等は含まない） |

### 2.2.2 結果

| 指標 | 実測 |
|---|---|
| `docs/` の `.md` 総数 | **271** |
| 文書 ID の種類数 | **60** |
| 版本を持つ ID | **60**（**欠落 0**） |
| **文書 ID を一切持たないファイル** | **17**（下記 2.2.4） |
| 全文走査で現れる ID（参考・**別口径**） | `UAI-*` **77** 種 ＋ `G5D10-*` **24** 種 ＝ **101** 種（他文書からの参照を含む。§2.2.1 の「60 種」と**比較禁止**） |
| 旧記載との差（未特定） | 台帳 v10.0 §2 capture 8 は「247 ファイル・72 の `UAI-*` ID」、BACKLOG B-14 も「247 份」⇒ 実測は **271** ファイル。**差の要因は本輪では未特定**（v10.0 時点の走査範囲が記録されていない）。**旧数字は遡及改変しない** |

### 2.2.3 文書 ID 別・最新版本

| 文書 ID | 最新版本 | ファイル数 |
|---|---|---|
| `G5D10-ADV-000` | v10.0 | 1 |
| `G5D10-ANM-001` | v10.0 | 1 |
| `G5D10-BKL-000` | v10.0 | 1 |
| `G5D10-DEL-001` | **v10.1**（第 20 輪で v10.0 → v10.1 に更新。**走査は第 17 輪に実施したため表生成時の値は v10.0**） | 1 |
| `G5D10-DEP-001` | v10.0 | 1 |
| `G5D10-DIM-001` | v10.0 | 1 |
| `G5D10-DIM-002` | v10.0 | 1 |
| `G5D10-DIM-003` | v10.0 | 1 |
| `G5D10-DIM-004` | v10.0 | 1 |
| `G5D10-DIM-005` | v10.0 | 1 |
| `G5D10-DS-001` | v10.0 | 1 |
| `G5D10-GOV-001` | v10.0 | 1 |
| `G5D10-HND-001` | v10.0 | 1 |
| `G5D10-IA-001` | v10.0 | 1 |
| `G5D10-INP-001` | v10.0 | 1 |
| `G5D10-INV-000` | v10.0 | 1 |
| `G5D10-MDL-001` | **v10.1**（第 21 輪で v10.0 → v10.1 に更新。**走査は第 17 輪に実施したため表生成時の値は v10.0**） | 1 |
| `G5D10-PRT-001` | v10.0 | 1 |
| `G5D10-QA-000` | v10.0 | 1 |
| `G5D10-REQ-001` | v10.0 | 1 |
| `G5D10-SRC-001` | **v10.2**（本輪で v10.1 → v10.2 に更新。走査は更新**前**に実施したため表生成時の値は v10.1） | 1 |
| `G5D10-SRC-002` | v10.0 | 1 |
| `G5D10-SRC-003` | **v10.1**（第 21 輪で v10.0 → v10.1 に更新。**走査は第 17 輪に実施したため表生成時の値は v10.0**）。**逸脱登記**：本ドキュメントの §3 は出典 `d31549e`（2026-09-19）の**履歴スナップショット**であり、現行状態の一次出典は `17-traceability-matrix.md` §17.1（§3 に HEAD 対照注記を追記済み） | 1 |
| `G5D10-TRU-001` | v10.0 | 1 |
| `UAI-ADR-001` | v0.1 | 1 |
| `UAI-API-001` | v0.1 | 1 |
| `UAI-BD-001` | v0.3 | 23 |
| `UAI-CHANGE-001` | v0.1 | 1 |
| `UAI-CHANGELOG-001` | v0.1 | 1 |
| `UAI-CHARTER-001` | v0.1 | 1 |
| `UAI-CICD-001` | v0.1 | 1 |
| `UAI-CLASS-001` | v0.1 | 1 |
| `UAI-CLOSURE-001` | v0.1 | 1 |
| `UAI-CODE-001` | v0.1 | 1 |
| `UAI-DB-001` | v0.1 | 1 |
| `UAI-DD-001` | v0.3 | 19 |
| `UAI-DEPLOY-001` | v0.1 | 12 |
| `UAI-DICT-001` | v0.1 | 1 |
| `UAI-ERR-001` | v0.8 | 1 |
| `UAI-INV-001` | v0.2 | 1 |
| `UAI-IT-001` | v0.1 | 18 |
| `UAI-LOG-001` | v0.1 | 1 |
| `UAI-LOGIC-001` | v0.1 | 1 |
| `UAI-MEETING-001` | v0.1 | 1 |
| `UAI-MIG-001` | v0.1 | 2 |
| `UAI-MNT-001` | v0.1 | 2 |
| `UAI-MOCK-001` | v0.1 | 5 |
| `UAI-OPS-001` | v0.1 | 1 |
| `UAI-POC-001` | v0.1 | 13 |
| `UAI-PROG-001` | v0.1 | 1 |
| `UAI-QA-001` | v0.1 | 1 |
| `UAI-REQ-001` | v0.3 | 53 |
| `UAI-RETRO-001` | v0.1 | 1 |
| `UAI-RISK-001` | v0.1 | 1 |
| `UAI-ST-001` | v0.1 | 18 |
| `UAI-STATUS-001` | v0.1 | 1 |
| `UAI-TECH-001` | v0.1 | 23 |
| `UAI-UAT-001` | v0.1 | 1 |
| `UAI-UT-001` | v0.1 | 18 |
| `UAI-WORKFLOW-001` | v0.1 | 1 |

### 2.2.4 文書 ID を持たないファイル（17 件）

これらは ID 級バージョン治理に**組み込めない**（BACKLOG **B-35** として登録）。

- `docs\00-project-mgmt\README.md`
- `docs\00-project-mgmt\UAI-Self-Review-2026-08-26.md`
- `docs\13-gemarc-5d-atlas-v9.0\BACKLOG.md`
- `docs\13-gemarc-5d-atlas-v9.0\QA_FINAL.md`
- `docs\13-gemarc-5d-atlas-v9.0\README.md`
- `docs\13-gemarc-5d-atlas-v9.0\00-reference\GemArc-5D-Reference-Index.md`
- `docs\13-gemarc-5d-atlas-v9.0\01-input\GemArc-5D-Input-Profile.md`
- `docs\13-gemarc-5d-atlas-v9.0\02-dimensions\GemArc-5D-D1-Layout.md`
- `docs\13-gemarc-5d-atlas-v9.0\02-dimensions\GemArc-5D-D2-Color.md`
- `docs\13-gemarc-5d-atlas-v9.0\02-dimensions\GemArc-5D-D3-Interaction.md`
- `docs\13-gemarc-5d-atlas-v9.0\02-dimensions\GemArc-5D-D4-Engineering-Model-Pattern.md`
- `docs\13-gemarc-5d-atlas-v9.0\02-dimensions\GemArc-5D-D5-Technology-Solution.md`
- `docs\13-gemarc-5d-atlas-v9.0\03-guard\GemArc-5D-Borrow-Guard.md`
- `docs\13-gemarc-5d-atlas-v9.0\04-output\GemArc-5D-Atlas-Output-Contract.md`
- `docs\13-gemarc-5d-atlas-v9.0\05-governance\GemArc-5D-Governance-and-Task-Boundary.md`
- `docs\13-gemarc-5d-atlas-v9.0\06-i18n\GemArc-5D-Language-Matrix.md`
- `docs\13-gemarc-5d-atlas-v9.0\90-templates\GemArc-5D-Atlas-Card-Templates.md`

## 3. 規模の実測（設計 vs 実装）

| 層 | 実測 | 備考 |
|---|---|---|
| ソースコード | **13 ファイル / 2808 行** | ビルド生成物 `.target-baseline/` を**除外**して集計（2026-10-24 コード調優後） |
| ├ `uai-core` | 10 ファイル / 1256 行（88.8%） | `mesh.rs` 809 行が最大 |
| ├ `uai-cli` | 1 ファイル / 84 行 | `parse` / `validate` サブコマンド |
| ├ `uai-mock-providers` | 1 ファイル / 15 行 | `pub` 項目 0 |
| ├ `uai-tests` | 1 ファイル / 60 行 | `#[test]` 3 件 |
| 設計文書 | **232 md / 1,389,818 バイト**（UAI 原有＝`docs/13-` と `docs/14-` を除外した口径）。`docs/` 全量は **270 份 / 1,672,664 バイト** | コード行数の約 1050 倍（バイト換算） |
| `UAI-*` 文書 ID | **72 種** | 正規表現 `UAI-[A-Z]+-\d{3}` で抽出 |
| `tests/` ディレクトリ | 2 ファイル | `cube.obj`（1102 B）、`tetrahedron.obj`（615 B）。**Rust 統合テストではない** |

> 📌 **本リポジトリの構造的特徴：設計が厚く、コードは薄い。** 88.8% のコードが `uai-core` に集中し、
> その中でも `mesh.rs` が 809 行（コード全体の 57.2%）を占める。残るモジュールはすべて stub である
> （[0D 判定](0D-Existence-Assessment.md) §3）。

## 4. 実行環境の実測（ツールチェーン）

| 項目 | 実測 | 影響 |
|---|---|---|
| `rust-toolchain.toml` | `channel = "1.98"`、`components = [rustfmt, clippy, rust-src]`、`profile = minimal` | バージョン固定は明記されている |
| `cargo` 実体 | **あり**：`C:\Users\leo19\AppData\Local\Codex\cargo-1.99.0\bin\cargo.exe`（cargo 1.98.0 / rustc 1.98.0、`rust-toolchain.toml` の channel 1.98 と一致）。**PATH には未登録**のため PATH 指定の実行は不可だが、**絶対パス指定なら実行できる** |
| `rustc` 実体 | **無し** | コンパイル不可 |
| `~/.cargo/` | `registry` / `git` / `advisory-db` / `advisory-dbs` / `.global-cache` / `.package-cache` / `.package-cache-mutate` の **7 項目**。**`bin/` は無い** | 依存キャッシュは存在するが、ツール本体は未導入 |
| `.target-baseline/` | 存在（`serde` 等の build script 成果物） | **他環境でビルドされた痕跡**。本機での再現性とは無関係 |

**結論**：本輪で Rust コードを実行できない。よって `TestTrace` 種類の証拠は**取得不能**であり、
以後の文書で「テスト通過」「カバレッジ」を主張することは**一切できない**。

## 5. 依拠できないもの（明示の禁止）

以下を本資料集は根拠として**使用しない**。

| 対象 | 理由 |
|---|---|
| コンソールに出力されたコミットメッセージ全文 | CP932 文字化けにより内容を検証できない |
| `.target-baseline/` 内の生成物 | ビルド生成物であり、ソース事実ではない |
| Cargo.toml における依存の**宣言のみ** | v10 `implementation_gate` により、実装の証明にはならない |
| `docs/` の設計記述のみ | 設計は `Designed` であり `Implemented` ではない |

## 6. 検収チェックリスト

- [ ] remote・ブランチ・SHA が実測値と一致しているか
- [ ] ワークツリーの未追跡/変更件数を明記したか
- [ ] `capture` 8 項すべてに状態を記録したか（Unknown を Absent にしていないか）
- [ ] ツールチェーンの実体パスと PATH 登録の有無を明記したか
- [ ] 文字化けした出力を引用していないか

## 7. 関連文書

- [G5D10-SRC-002 0D 存在性判定](0D-Existence-Assessment.md)
- [G5D10-SRC-003 実装ゲート監査](Implementation-Gate-Audit.md)
- [G5D10-TRU-001 真値と出典のガード](../06-truth/Truth-and-Source-Guard.md)
