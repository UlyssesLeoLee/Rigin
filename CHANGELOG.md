# Changelog

本文件遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 格式，
版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

**记录规则**: 本文件只记录可由仓库实证的内容（`git log` / `git tag` / 源码现状）。
凡无法用 `git log --oneline` 追溯的条目一律不写。每条记录括号内为证据 commit。

## [Unreleased]

> 当前 draft。下一版本号待定。

## [0.3.13] - 2026-12-31

> workspace 版本号 `0.3.13`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.13`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> **本版本无 Rust 代码变更**（**1** 个 PowerShell 脚本改动 ＋ 文档 ＋ 版本号）。

### 修复

- **`scripts/check_kpi_contract.ps1` 的汇总字段覆盖缺口**（第 40 轮变异验证发现、同轮修复）：
  第 39 轮新增的校验器声称「汇总字段与明细逐项一致」，但实测只覆盖一部分 ——
  `exit_criteria_with_manual_residue` 既非必备字段也不比对、`latency_p50/p95/p99_ms` 仅查存在。
  **修复**：新增 §4b（残留计数重算比对）＋ §4c（延迟分位按执行器同一算法重算比对）＋ `ResidueField` 契约（**+40 / −1** 行）。
  **变异验证 M-KPI-2**：基线三份真实报告 **3/3 绿**（无假红）、**7 组**变异 **7/7 全红**。详见审计 §7.41.1~§7.41.9；BACKLOG **B-80**（已关闭）。
- **表格块被空行截断 ⇒ 追加行不渲染为表格**（第 40 轮全仓扫描发现、同轮修复）：`docs/` **272** 份 `.md` 扫描命中 **7** 处，
  本轮并入 **6** 处（BACKLOG **2** ＋ 台账 **4**），剩余 **1** 处（审计 `:2732` 孤儿行，被引用块隔开）另立 **B-82**。详见审计 §7.41；BACKLOG **B-81**（已关闭）。

### 变更

- **发布执行清单补齐**：审计新增 §7.41.22（**10** 步清单 ＋ 每步「依据与不做的后果」）、§7.41.25（目标 worktree 提交卫生）、
  §7.41.27（本机环境前置条件）与 §7.41.30（发布前只读复验）。详见审计；BACKLOG **B-88**（已关闭）。

### 新立（BACKLOG，待决策）

- **B-82** —— `ADVERSARIAL_AUDIT.md:2732` 的孤儿表格行（被引用块隔开，不能简单并入）。
- **B-83** —— 全仓表格列数体检：除 B-79 外另有 **9** 行的单元格数 ≠ 表头列数（**转义感知**口径；原始管道切分会误报 **21** 行）。
- **B-84** —— 矩阵 §17.1.2 的变异计数单位不一致（第十三組 / 第十四組 按「变异族」记 1 条，其余按「每个变异」记 1 条）。
- **B-85** —— `docs/14-gemarc-5d-atlas-v10.0/models/` 的生成物既未跟踪也未忽略（**2026-12-29 实测：主 checkout `D:\Rigin` 有 2 个**；
  原记的「当前工作树该目录不存在」系在 lane worktree 上测得，**前提已更正**，见审计 §7.41.25 ／ §7.41.28）。
- **B-86** —— `check_kpi_contract.ps1` 的 `manual_residue` 判定把 `null` 视为「有残留」（保守方向，不会假绿）。
- **B-87** —— `uai-cli/Cargo.toml` 注释里的 workspace 版本字面量无机械守卫。
- **B-89** —— 文档记录的报告数值与实际报告 JSON 之间无机械守卫（§7.41.22 第 4 步是纯人工转录）。
- **B-90** —— 发布序列会用到的脚本默认 target 目录落在余量紧张的盘（本机实测见审计 §7.41.27）。

### 验证（升版 0.3.13 后本轮实测）

- **升版后本地 9 道门禁**（`scripts/run_ci_gates.ps1`，显式 `-TargetDir F:\DevCache\cargo\target-rigin-q7` ／ `-Cargo <rustup proxy>`；工作树上的改动恰为升版的 8 个文件）⇒ **9 / 9 全绿**：1 fmt 3.3 ／ 2 clippy 187.1 ／ 3 test 309.8 ／ 4 doc 7 ／ 5 release 280.9 ／ 6 doc-build 31.7 ／ 7 topology 65 ／ 8 evidence 0.7 ／ 9 version 11.2，合计 **896.7** s。第 3 道测试合计 **431** 条（8+26+10+281+22+3+8+29+9+11+8+8+7+1+0），每段 `0 failed`；第 9 道版本同步复核通过（`WORKSPACE_VERSION=0.3.13` ／ `MEMBER_PATH_DEPS_CHECKED=4`）。
- **三执行器复跑**（**门禁之后**，`-Jobs 1`）⇒ 全绿：ST **8** 条（5/3/0，`acceptance_pass_rate` **0.625**，吞吐 **0.20178033701230821**）／ UC **7** 条（4/3/0，`scenario_pass_rate` **0.5714**）／ EXIT **8** 条（4 pass / 4 partial，`exit_criteria_pass_rate` **0.5** ＋ `exit_criteria_closure_rate` **0.5**）⇒ 三份报告均通过 KPI 契约校验。
- **文档漂移门禁 2 项**（`split_docs.ps1 -Check` ／ `generate_index.ps1 -Check`）⇒ **0 漂移 / exit 0**；**BACKLOG 账单自检** ⇒ `BILLING_OK`（**90** 件 ／ 待决策 **47** ／ 已关闭 **28**）。
- **升版复核**：`cargo update --workspace --offline` ⇒ `Locking 4 packages to latest compatible versions` ＋ `54 unchanged dependencies behind latest`；`Cargo.lock` 的 diff **恰 4 行**（4 insertions / 4 deletions ＝ 4 个成员条目），第三方依赖**零变更**。

## [0.3.12] - 2026-12-27

> workspace 版本号 `0.3.12`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.12`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> **本版本无 Rust 代码变更**（**4** 个 PowerShell 脚本：1 个**新增**校验器 ＋ 3 个执行器 ＋ 文档 ＋ 版本号）。

### 修复

- **`UAI-ST-001` §12.7.5 `throughput` 度量的「已算未取」断链**（第 39 轮发现、同轮修复）：
  `uai-tests/tests/st_acceptance.rs` 算出吞吐并写出 `ST-AC-04-metrics.json`（源码注释明写
  「**供聚合脚本取用**」），但 `run_st_acceptance.ps1` 的分片扫描**必须**排除 `*-metrics.json`
  （否则它被当成**第 9 个场景** ⇒ `acceptance_pass_rate` 被静默污染）⇒ 该指标**从未进入报告**。
  **修复**：**按名**读取该度量文件（**不放宽**分片过滤规则）⇒ ST 报告新增
  `throughput_assets_per_sec`（实测 **0.44284680751188754**）；度量文件缺失时记 `null` ＋
  **显式告警**（**不编造**）。详见审计 §7.40.2 / §7.40.3。
- **`AGENTS.md` §1 的 workspace 版本字面量被第 38 轮升版漏改**（本轮取证、随本轮升版修正）：
  根 `Cargo.toml` 已是 `0.3.11` 而 `AGENTS.md` 仍写 `0.3.10`（溯源：该行最后一次改动是
  `712fabf`，即第 37 轮）⇒ 与 **B-75** 同构的失败模式，但 `check_version_sync.ps1` 的契约
  **只覆盖 `Cargo.toml`** ⇒ 文档里的版本字面量**无机械守卫**。详见审计 §7.40.8；BACKLOG **B-78**。

### 新增

- **`scripts/check_kpi_contract.ps1`**（**零依赖**、跨平台）：报告的**汇总字段**与**明细数组**
  一旦脱钩，KPI 就是自说自话 —— 本脚本**独立实现**（重新读盘、**只从明细数组**重算 KPI）并与
  报告**逐项比对**，不一致即**逐条打印并 exit 1**。口径：`passed` 只计 `pass`（**partial 不计入**）、
  分母 = 明细条数、`exit_criteria_closure_rate` = pass 且人工残留为空；另检明细 id 互异 / 非空、
  判定值合法、ST 吞吐与度量文件**逐值相等**。
  **接入**：三个执行器在**写完报告之后** `&` 调用 ⇒ CI `system-test` job 的 **job 数仍 9、步骤数仍 3**
  ⇒ **不产生空转门禁**（干净工作树上没有报告可校验时，独立门禁只能「跳过」）。
  **变异验证 M-KPI-1**（`M_KPI_1_OK`）：基线绿；篡改 `acceptance_pass_rate`（**0.625 → 0.75**）⇒ 红；
  篡改度量文件吞吐（→ **99**）⇒ 红；变异 writer（`partial` 计入 `passed`）⇒ 红；还原 ⇒ 绿。

### 新立（BACKLOG，待决策）

- **B-77** —— `UAI-ST-001` §12.7.5 的 **8** 个度量指标中有 **4** 个**完全未实现**
  （`kpi_values` / `memory_peak` / `degraded_mode_hit_rate` / `provider_failure_recovery_time`，
  **实现侧命中 0**（唯一命中在规格侧，非实现））。其中 `kpi_values` 指向 **KPI-01~13 的当前数值**，多为**需真值标注**的质量指标
  ⇒ PoC 阶段**无标注基线** ⇒ **不是可自行实现的缺口**，属**度量设计决策** ⇒ **登记、不实现**。
- **B-78** —— 文档里的 workspace 版本字面量**无机械守卫**（见上方「修复」）。

### 验证（本轮实测）

- **本地 9 道门禁**（干净工作树 HEAD `085c678`，`dirty_entries=0`）⇒ **9 / 9 全绿**：fmt 0.9 s ／
  clippy 1.1 s ／ test 232.9 s ／ doc 2.5 s ／ release 55.7 s ／ doc-build 18.0 s ／
  topology 26.3 s（**30 passed**）／ evidence 0.4 s（**4 passed**）／ version 0.5 s
  （`WORKSPACE_VERSION=0.3.11` ／ `MEMBER_PATH_DEPS_CHECKED=4`）。合计 **338.3 s**。
  ⚠️ 第 3 / 4 道耗时显著短于第 38 轮（1363.8 s ／ 512.9 s）—— 本轮**无 Rust 代码变更**，
  编译与 doctest 缓存全部命中；第 4 道**确实执行**（doctest 1 passed）但**未重新编译**。
- **三执行器以 CI 确切参数形态复跑**（`-RepoRoot . -Jobs 0`，**门禁之后**）⇒ 全绿：
  ST **8** 条（5/3/0，`acceptance_pass_rate` **0.625**，吞吐 **0.6537205185550622**）／
  UC **7** 条（4/3/0，`scenario_pass_rate` **0.5714**）／ EXIT **8** 条（4 pass / 4 partial，
  `exit_criteria_pass_rate` **0.5** ＋ `exit_criteria_closure_rate` **0.5**）
  ⇒ 无缺失告警、无重复告警；**三份报告均通过 KPI 契约校验**（`KPI_CONTRACT_OK kind=st|uc|exit`）。
- **漂移门禁 3 项**（`split_docs.ps1` / `generate_index.ps1` / `gen_edge_case_fixtures.ps1` 的 `-Check`）
  ⇒ 全部 **0 漂移 / exit 0**；**BACKLOG 账单自检** ⇒ `BILLING_OK`（**79** 件 ／ 待决策 **39** ／ 已关闭 **25**）。
- **变异验证 M-KPI-1**：`M_KPI_1_OK`（基线绿；篡改 `acceptance_pass_rate`（0.625→0.75）⇒ 红；
  篡改度量文件吞吐（→99）⇒ 红；变异 writer（`partial` 计入 `passed`）⇒ 红；还原 ⇒ 绿）。
- **升版复核**：`cargo update --workspace --offline` ⇒ **`Locking 4 packages to latest compatible versions`**
  ＋ **`54 unchanged dependencies behind latest`**；`Cargo.lock` 的 diff **恰 4 行**（4 insertions / 4 deletions
  ＝ 4 个成员条目）；`[[package]]` 条目数升版前后均 **143**（成员 **4** ＋ 第三方 **139**，集合差异 **0**）
  ⇒ 第三方依赖**零变更**；版本同步门禁复核 `WORKSPACE_VERSION=0.3.12` ／ `MEMBER_PATH_DEPS_CHECKED=4`
  ⇒ **全部同步**（exit 0）。**测试总数实测 431 条**（门禁第 3 道各段 passed 之和：
  8+26+10+281+22+3+8+29+9+11+8+8+7+1+0）⇒ 与第 38 轮一致（本版本无 Rust 代码变更）。- **独立复核（verifier）**：因 token 用量上限**中途失败** ⇒ **复核未完成**；其已报告的 3 项已逐条处置
  （表述更正 ＋ 新立 **B-79** ＋ 补本「验证」子节），**未覆盖的项不视为已复核通过**。详见审计 §7.40.9。

## [0.3.11] - 2026-12-26

> workspace 版本号 `0.3.11`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.11`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> **本版本无 Rust 代码变更**（**3** 个 PowerShell 执行器脚本 ＋ 文档 ＋ 版本号）。

### 修复（本轮发现、同轮自纠）

- **第 37 轮引入的「重复分片检测失效」回归**（第 38 轮发现、同轮自纠）：
  第 37 轮为修「空报告绿灯」引入的「按**预期 id 清单**补齐缺失分片为 `fail`」**按清单构造报告**
  ⇒ 补齐后 `$results` 恒为「一 id 一条」⇒ **放在补齐之后的互异性检查永远不可能触发**
  ⇒ 同一场景出现两份分片时被 `$byId` **静默取首个**。
  **实测**：重复分片判定为 `pass` 时，第 36 轮末的旧脚本 **exit 1（红）**，第 37 轮版
  **exit 0（绿）**，且 `acceptance_pass_rate` 由 **0.625** 静默抬高到 **0.75**。
  **修复**：把互异性检查移到**原始分片集合**上（**补齐之前**）＋ 三个执行器统一为
  「**告警（id ＋ 份数 ＋ 文件名）＋ 门禁红**」。
  **变异验证 M-DUP-1**：**9 组**（3 脚本 × 3 判定值）新版 **9/9 全红**（`M_DUP_FIX_OK`）；
  另做**归属定向用例**（重复分片文件名排在后面而 `scenario_id` 属另一场景）⇒ 报出的文件名单
  与实际重复分片**逐个对应**（`M_DUP_ATTRIB_OK`）。
  详见审计 §7.39；BACKLOG **B-76**（**已关闭**）。
- **成对排序缺失导致重复分片的「文件名归属错位」**（本轮自审发现、同轮自纠）：
  `$results` 与 `$resultSources` 两个数组若**不同步排序** ⇒ 重复分片时**报给操作者的文件名
  会指错**（检测结论仍正确，但定位信息错误）⇒ 改为「记录 ＋ 文件名」**成对排序**。
- 本轮另有 **1 处过程性缺陷**（同轮自纠，**对产物无影响**）：文档补丁 helper 的**替换文本未带
  尾换行** ⇒ BACKLOG 的 B-33 / B-34 两行被**粘成一行** ⇒ **被 BACKLOG 账单自检拦下**
  （`BILLING_MISMATCH`）⇒ 已回滚重做并复核 `BILLING_OK`。详见审计 §7.39.6。

### 验证（本轮实测）

- **本地 9 道门禁**（干净工作树 HEAD `181515f`）⇒ **9 / 9 全绿**：fmt 19.4 s ／ clippy 101.6 s ／
  test 1363.8 s ／ doc 512.9 s ／ release 83.2 s ／ doc-build 245.0 s ／ topology 37.4 s ／
  evidence 6.7 s ／ version 3.8 s。
  ⚠️ **第 4 道（doc）首跑红**（`E0463: can't find crate for nalgebra`）⇒ 取证 rlib 事后存在
  （**13 451 438 B**，未被改写）＋ 同期空闲内存 **1.62 GB** ⇒ 判为**环境瞬态**；
  单独重跑 **exit 0** ⇒ **首跑红灯如实保留**在审计 §7.39.9。
- **三执行器以 CI 确切参数形态复跑**（`-RepoRoot . -Jobs 0`）⇒ 全绿：ST **8** 条（5/3/0，
  `acceptance_pass_rate` **0.625**）／ UC **7** 条（4/3/0，`scenario_pass_rate` **0.5714**）／
  EXIT **8** 条（4 pass / 4 partial，`exit_criteria_pass_rate` **0.5** ＋
  `exit_criteria_closure_rate` **0.5**）⇒ 无缺失告警、**无重复告警**，KPI 与上轮**逐项一致**。
- **漂移门禁 3 项**（`split_docs.ps1` / `generate_index.ps1` / `gen_edge_case_fixtures.ps1` 的 `-Check`）
  ⇒ 全部 **0 漂移 / exit 0**。
- **升版复核**：`Cargo.lock` **恰 4 行**（4 个成员条目）；`[[package]]` 条目数升版前后均 **143**
  （第三方 **139**，集合差异 **0**）⇒ 第三方依赖**零变更**；版本同步门禁
  `WORKSPACE_VERSION=0.3.11` / `MEMBER_PATH_DEPS_CHECKED=4` 全部同步（exit 0）。
- **重复分片变异验证 M-DUP-1**：`M_DUP_FIX_OK`（**9 组**新版全红）＋ `M_DUP_ATTRIB_OK`
  （报出的文件名单与实际重复分片**逐个对应**）；回归取证 `M_DUP_REGRESSION_CONFIRMED`
  （第 37 轮版 **exit 0** 且 KPI 由 **0.625** 静默抬高到 **0.75**）。

### 关闭（BACKLOG）

- **B-33**（CI 产物上传从未生效）—— ①② 已于第 16 轮落地（`path: target/release/uai-cli` ＋
  `if-no-files-found: error`）；③ 由**真实 CI run `51915459773`**（v0.3.10 发布提交）闭合：
  `build` job 的 artifact **`uai-cli-linux-x86_64`（1 459 347 B）确实上传**
  ⇒ ①②③ 三项关闭条件**全部满足**。
- **B-76**（第 37 轮的「按清单补齐」使重复分片检测失效）—— 详见上方「修复」。

## [0.3.10] - 2026-12-25

> workspace 版本号 `0.3.10`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.10`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> `Cargo.lock` **仅 4 个成员条目** `version` 联动（**53** 个第三方依赖全部 `Unchanged`，
> 零新增 / 零移除 / 零降级；`Cargo.lock` 的 diff **恰为 4 行**）。
> **本版本无 Rust 代码变更**（**4** 个 PowerShell 脚本：2 个执行器 ＋ 1 个**新增**门禁 ＋ 1 个门禁脚本 ＋ **2** 处 workflow ＋ 文档 ＋ 版本号）。
> **本版本的 `push`** —— `push origin main` ＋ `push origin v0.3.10` 经用户**明确放行**后执行；
> 实际结果以审计 §7.38 的远端复核实录为准（本条在 push 之前提交，不预写结果）。

### 修复（本轮发现、同轮自纠）

- **ST / UC 两个执行器的「空报告绿灯」漏洞**（第 36 轮 v0.3.8 的 CI 实录暴露）：
  聚合逻辑把「**0 条场景**」算成 `$failed` = 0 ⇒ 末尾的 `if ($failed -gt 0) { exit 1 }`
  **不触发** ⇒ **空报告也 exit 0** ⇒ v0.3.8 的 CI 里 **ST 验收与 UC 业务场景两步在
  空报告下是绿灯**（只有退出准则那步红 —— 因为它早已把缺失分片补成 `fail`）。
  **修复**：两个脚本引入**预期 id 清单**（ST：`ST-AC-01~08` 共 **8** 条；UC：`ST-UC-01~05` /
  `08` / `09` 共 **7** 条）并**按清单补齐** —— 缺失的分片记为 `fail`
  ⇒ 报告条数**恒为** 8 / 7、**缺失必红** ⇒ **空报告无法再伪装成绿灯**。
  **变异验证 M-GUARD-1**：回退守卫 ⇒ 空报告重新变成 `scenarios: 0` 且 **exit 0**（绿灯）；
  恢复 ⇒ **exit 1** ⇒ 守卫**有牙齿**。详见审计 §7.38；BACKLOG **B-74**（**已关闭**）。
- **v0.3.9 的升版漏改成员间 path 依赖的 `version` 字面量**（本轮发现、同轮自纠）：
  升版提交 `82d8d06` 只改了 `uai-tests/Cargo.toml` 的 `uai-core` 一行，**漏了同文件的
  `uai-mock-providers` 一行** ⇒ 该字面量停留在 `0.3.8`；因 path 依赖是 **caret 需求**
  （`^0.3.8` ＝ `>=0.3.8, <0.4.0`）⇒ `0.3.10` **仍满足** ⇒ **cargo 解析成功、`Cargo.lock`
  不变** ⇒ **缺陷是「静默」的**。**修复**：补齐该行 ＋ 新增 `scripts/check_version_sync.ps1`
  机械化兜住（CI `lint` job 第 **4** 步 ＋ 本地门禁**第 9** 道）。
  **变异验证 M-GATE9-1**：字面量改回 `0.3.8` ⇒ 第 9 道 **exit 1**；还原 ⇒ **exit 0**
  ⇒ 门禁**有牙齿**。详见审计 §7.38；BACKLOG **B-75**（**已关闭**）。
- 本轮**另有 2 处过程性缺陷**（均同轮自纠，**对产物无影响**，详见审计 §7.38.7 / §7.38.8）：
  ① 文档补丁 helper 把 CRLF 文本插进 LF 文本 ⇒ `CHANGELOG.md` 产生 **41** 个 `CR CR LF`
  ⇒ 已按字节折叠 ⇒ 复核 **0 CRCRLF / 0 孤立 CR**；② 同一 helper 的锚点命中 BACKLOG 表格的
  **状态单元格**而非行边界 ⇒ B-73 / B-74 被拼成一行 ⇒ **被 BACKLOG 账单自检拦下**
  （`BILLING_MISMATCH`）⇒ 已从 `git show HEAD:` 取回**原始**行重建 ⇒ 复核 **`BILLING_OK`**。

### 变更

- 升版 0.3.9 → 0.3.10：根 `[workspace.package]` ＋ **4 处**成员间 path 依赖字面量
  ＋ `uai-cli/Cargo.toml` 的对齐注释（共 **6** 处）；`Cargo.lock` **仅 4 个成员条目**联动，
  **53** 个第三方依赖全部 `Unchanged`（diff **恰 4 行**）。
- `scripts/run_st_acceptance.ps1` / `run_st_uc_scenarios.ps1`：预期 id 清单 ＋ 缺失分片补
  `fail` ＋ 清单外分片**告警后跳过**（各 **2** 处）⇒ 报告条数**恒为** 8 / 7、缺失必红。
- 新增 `scripts/check_version_sync.ps1`（**零依赖** PowerShell，**跨平台**）：校验根
  `[workspace.package] version` 与各成员 `Cargo.toml` 里**带 `path` 的**依赖 `version` 字面量
  **同步** —— 因 path 依赖是 **caret 需求**，不一致会**静默通过** cargo 解析。
- CI `lint` job 增**第 4 步**「Version sync (workspace vs member path deps)」（`shell: pwsh`）
  ⇒ **job 数仍 9**；本地门禁 `scripts/run_ci_gates.ps1` 由 **8** 道增至 **9** 道
  （新增第 9 道 `version`；并为门禁数组增 `Exe` 字段以支持**非 cargo** 命令）。

### 验证

- 干净工作树（`dirty_entries=0`）**9 / 9** 门禁全绿（第 9 道 ＝ 版本同步校验）＋ 三套执行器
  以 **CI 的确切参数**（`-RepoRoot .` ＋ `-Jobs 0`）复跑全绿 ⇒ 逐条实测见审计 **§7.38**。
- 守卫的正反验证：正常聚合 ⇒ **8** 条（pass 5／partial 3／fail 0，`acceptance_pass_rate` **0.625**）
  ／ **7** 条（pass 4／partial 3／fail 0，`scenario_pass_rate` **0.5714**）；
  空报告 ⇒ **8** fail ／ **7** fail 且 **exit 1**。

## [0.3.9] - 2026-12-25

> workspace 版本号 `0.3.9`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.9`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> `Cargo.lock` **仅 4 个成员条目** `version` 联动（**53** 个第三方依赖全部 `Unchanged`，
> 零新增 / 零移除 / 零降级；`Cargo.lock` 的 diff **恰为 4 行**）。
> ⚠️ **本版本有 Rust 代码变更**（3 个测试文件的 `report_dir()`，共 **3** 处）。
> **本版本的 `push`** —— `push origin main` ＋ `push origin v0.3.9` 经用户**明确放行**后执行；
> 实际结果以审计 §7.37.19 的远端复核实录为准（本条在 push 之前提交，不预写结果）。

### 修复（本轮发现、同轮自纠）

- **CI `system-test` job 的第二个潜伏缺陷：报告分片落点错位 ＋ 旧分片掩蔽（假绿）**
  （v0.3.8 的 CI run `51856145644` 红灯）：`cargo test` 本身是 **8 passed / 0 failed**，
  真正红的是**报告聚合** —— 「缺失准则分片: EXIT-001~008 ⇒ 记为 fail」× 8 ⇒
  `exit_criteria_pass_rate: 0`。根因是两个互为因果的缺陷：
  ① **落点错位** —— `cargo test` 把测试进程的 CWD 设为**包根**（`uai-tests/`），
  聚合脚本的 CWD 是**仓库根**；CI 传 `-RepoRoot .` ⇒ 报告目录环境变量是**相对**路径
  ⇒ 分片落进 `uai-tests/reports/exit/`，聚合在仓库根**找不到**；
  ② **旧分片掩蔽** —— 聚合前不清旧分片 ⇒ 本次没写出分片时会读到**上一轮**的分片
  ⇒ 报出**过期**结论（本地实测：同一「零分片」故障下，无清旧分片时报 **0.5 / 0.5 假绿**，
  有清旧分片时报 **0 / 0 红**）。
  **修复**：三个执行器脚本把 `$RepoRoot` **绝对化**（`Resolve-Path`）＋ **运行前清掉旧分片**
  （`-AggregateOnly` 模式不清）；三个 Rust 用例的 `report_dir()` 对**相对**路径
  **按仓库根解释**（与默认分支同基准）；`.gitignore` 增 `/uai-tests/reports/`。
  详见审计 §7.37.16 / §7.37.17；BACKLOG **B-73**（**已关闭**）。

### 变更

- 升版 0.3.8 → 0.3.9：根 `[workspace.package]` ＋ **4 处**成员间 path 依赖字面量
  ＋ `uai-cli/Cargo.toml` 的对齐注释（共 **6** 处）。
- `uai-tests/tests/exit_criteria.rs` / `st_acceptance.rs` / `st_business_scenarios.rs`：
  `report_dir()` 的相对路径解析（各 **1** 处）。

### 验证

- 干净工作树（`dirty_entries=0`）**8 / 8** 门禁全绿 ＋ 三套执行器以 **CI 的确切参数**
  （`-RepoRoot .` ＋ `-Jobs 0`）复跑全绿 ＋ `cargo package` exit 0 ＋ release 冒烟
  ⇒ 逐条实测见审计 **§7.37.18**（验证）／**§7.37.19**（发布）。
- 变异验证 **M-REPORT-1 / M-REPORT-2**：整体回退修复 ⇒ 分片实测落到
  `uai-tests/reports/exit/`（8 份新文件）而仓库根 **0** 份新增 ⇒ 聚合读不到 ⇒ 红；
  恢复后 ⇒ 绿 ⇒ 两个修复**都有牙齿**（矩阵 §17.1.2 第十組）。

## [0.3.8] - 2026-12-25

> workspace 版本号 `0.3.8`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.8`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> `Cargo.lock` **仅 4 个成员条目** `version` 联动（**53** 个第三方依赖全部 `Unchanged`，
> 零新增 / 零移除 / 零降级；`Cargo.lock` 的 diff **恰为 4 行**）。
> **本版本无 Rust 代码变更**（仅 3 个 PowerShell 执行器脚本 ＋ 文档 ＋ 版本号）。
> **本版本的 `push`** —— `push origin main` ＋ `push origin v0.3.8` 经用户**明确放行**后执行；
> 实际结果以审计 §7.37.15 的远端复核实录为准（本条在 push 之前提交，不预写结果）。

### 修复（本轮发现、同轮自纠）

- **CI `system-test` job 的潜伏缺陷（本仓第 31 轮遗留）**：三个执行器脚本把 `-Jobs 0`
  **原样**交给 cargo 的 `-j` ⇒ cargo 拒绝（`error: jobs may not be 0`，exit **101**）
  ⇒ `v0.3.7` 的 CI `system-test` job **红灯**（其余 8 个 job 绿；`Release` workflow 5/5 绿）。
  缺陷**出生于 `1836ae4`**（第 31 轮，2026-12-23 —— 同一提交引入 CI 的 `system-test` job
  与 `run_st_acceptance.ps1` 的 `-j $Jobs`），`540e274`（第 35 轮）与 `65e6c0d`（第 36 轮）
  各沿用同一写法 ⇒ 共 **3** 处；因 v0.3.0 ~ v0.3.6 **从未 push**（最后一次推送的 tag 是
  `v0.2.0`，2026-12-21）⇒ CI **从未执行过**该路径 ⇒ **潜伏 5 轮**。
  **修复**：三个脚本统一改为「`Jobs <= 0` ⇒ **不传** `-j`」（cargo 的默认即用满核）；
  以 **CI 实际使用的 `-Jobs 0`** 本地复跑三执行器**全绿**
  （`acceptance_pass_rate` 0.625 ／ `scenario_pass_rate` 0.5714 ／
  `exit_criteria_pass_rate` 0.5 ＋ `exit_criteria_closure_rate` 0.5）。
  详见审计 §7.37.12；BACKLOG **B-71**（**已关闭**）。
- **矩阵 §17.1.2 与台账脱钩（第 35 轮遗留）**：第 35 轮声称「M-OBS-1 ⇒ 累计 53 条」，
  但矩阵 `docs/02-basic-design/UAI-Basic-Design.md` 的**第九組**从未补入、合计仍写
  「累計 52 条 ＝ 有牙齿 48 ／ 空転 4」⇒ **补入第九組**（方法 / 結果 / 注意点 3 行），
  合计更正为 **53 条 ＝ 有牙齿 49 ／ 空転 4**（M-OBS-1 的证据见审计 §7.36）。
  详见审计 §7.37.13；BACKLOG **B-72**（**已关闭**）。

### 变更

- **升版 0.3.7 → 0.3.8**：根 `[workspace.package]` ＋ **4 处**成员间 path 依赖字面量
  ＋ `uai-cli/Cargo.toml` 的对齐注释（共 **6** 处）。

### 验证

- 干净工作树（`dirty_entries=0`）**8 / 8** 门禁全绿 ＋ 三套执行器以 **`-Jobs 0`** 复跑全绿
  ＋ `cargo package` exit 0 ＋ release 冒烟 ⇒ 逐条实测见审计 **§7.37.14**（验证）／**§7.37.15**（发布）。

## [0.3.7] - 2026-12-25

> workspace 版本号 `0.3.7`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.7`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> `Cargo.lock` **仅 4 个成员条目** `version` 联动（实测 `cargo update --workspace --offline
> --verbose` ⇒ **53 个第三方依赖全部 `Unchanged`**，零新增 / 零移除 / 零降级；
> `Cargo.lock` 的 diff **恰为 4 行**）。
> **本版本有 Rust 代码变更**：`uai-tests/tests/exit_criteria.rs`（**新增 8 条**退出准则用例）。
> **本版本的 `push`** —— `push origin main` ＋ `push origin v0.3.7` 经用户**明确放行**后执行；
> `push origin v0.3.7` 会触发 `release.yml`（全量门禁 ＋ dry-run ＋ 三平台构建）。
> ⚠️ **实际执行结果以审计 §7.37.10 的远端复核实录为准**（本条在 push 之前提交，不预写结果）。

### 新增

- **PoC 退出准则门禁（`UAI-POC-EXIT-001~008`）**：新增 `uai-tests/tests/exit_criteria.rs`
  （**8 条**用例 ＋ `reports/exit/EXIT-0NN.json` 分片 ＋ `scripts/run_exit_criteria.ps1`
  （**369** 行、**零依赖** PowerShell 执行器 ＋ 报告聚合）。
  ⚠️ **三套集合互不污染**：`AC-01~08`（`reports/st/`、`acceptance_pass_rate`）／
  `UC-01~09`（`reports/st-uc/`、`scenario_pass_rate`）／`EXIT-001~008`
  （`reports/exit/`、`exit_criteria_pass_rate` ＋ `exit_criteria_closure_rate`）
  ⇒ **三个目录、三个 KPI**。
  判定三态：`pass`（机器可判定期望全成立且无人工残留）／`partial`（成立但含**人工/评审残留**
  ⇒ **不计入通过**）／`fail`（不成立）；缺失分片补 `fail` ⇒ 报告恒 **8** 条。
  实测 **8 passed / 0 failed**，判定 **pass 4 ／ partial 4 ／ fail 0**
  ⇒ `exit_criteria_pass_rate` = **0.5**、`exit_criteria_closure_rate` = **0.5**。
- **CI**：`system-test` job 增至**三步**（第三步 ＋ `exit-report` artifact）⇒ **job 数仍为 9**；
  `test` job 增 **EXIT-007 模块隔离**步骤（`cargo test -p uai-core --lib topology` ＋
  `--lib evidence::`）—— 该准则的「验证方式」＝ **CI 测试报告**，此前全量 `cargo test`
  **看不出**这两个模块被单独跑过；本地门禁脚本 `scripts/run_ci_gates.ps1` 同步由 **6** 道增至 **8** 道。

### 变更

- **退出准则的判定口径分列**：第 36 轮之前，8 条准则的实现状态只由审计 §7.25~§7.31 的**逐条取证**
  给出（根 `README.md` 记为「**8 / 8 闭合**」）。变成**可执行门禁**后，
  「**机器可判定部分全部通过**」与「**全闭合（无人工/评审残留）**」**不再是同一件事**
  ⇒ 新旧两个口径**分列**（根 `README.md` ＋ `docs/04-poc-plan/05-exit-criteria.md` §5.1），
  **旧判定作为历史口径保留、不删改**。
- **BACKLOG 新立 4 件**：**B-67**（`EXIT-006` 的追溯口径三缺口）、**B-68**（需求 §15 与 `EXIT-007`
  是两条不同约束且 §15 当前不满足）、**B-69**（`rig_compiler::CompileError` 未接入管线 ＋
  4 个 `CompileStage` 失败分支零覆盖）、**B-70**（「不挂起」无看门狗）—— 均 **待决策**；
  台账 **66 → 70** 件、待决策 **32 → 36** 件。

### 修复（本轮自己引入、同轮自纠）

- `EXIT-006` 的助手 `store_for()` 会**先清空目录** ⇒ 「落盘 → **重开** store → 查询」那一步
  把刚写入的 run 删掉 ⇒ 首跑 **7 passed / 1 failed**（exit 101）⇒ 已改为**复用同一路径**
  ⇒ 复跑 **8 / 8**。如实登记于审计 §7.37.5，**不重写历史**。
- 首版 clippy 曾红（新用例文件 **14 处**：`redundant_closure_for_method_calls` × 12 ＋
  `doc_markdown` × 1 ＋ `needless_pass_by_value` × 1）⇒ **同轮自纠**并复跑为绿（审计 §7.37.7）。

## [0.3.6] - 2026-12-25

> workspace 版本号 `0.3.6`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.6`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> `Cargo.lock` **仅 4 个成员条目** `version` 联动（实测 `cargo update --workspace --offline
> --verbose` ⇒ **53 个第三方依赖全部 `Unchanged`**，零新增 / 零移除 / 零降级）。
> **本版本有 Rust 代码变更**：`uai-core/src/observability.rs`（**1 处** writer 改写 ＋ 缺陷修复）
> ＋ `uai-tests/tests/st_business_scenarios.rs`（**新增 7 条**业务场景用例）。
> **未 `push`** —— `push origin main` / `push origin v0.3.6` 等用户明确放行（见审计 §7.36）。
> **门禁**：四轮各 **6 / 6** 全绿（HEAD `ecc0bf8` / `5e2f4d8` / 最终 `05ee6fb`，均 `dirty_entries=0`）；
> 测试 **423** passed / 0 failed；ST 验收（`AC-01~08`）**8 / 8**（`acceptance_pass_rate` ＝ **0.625**）；
> UC 业务场景 **7 / 7**（`scenario_pass_rate` ＝ **0.5714**）；
> `cargo package --workspace --offline --no-verify` exit 0（4 crate 均 v0.3.6）；
> release 冒烟 `uai-cli --version` ⇒ **`uai-cli 0.3.6`**。
> ⚠️ **第 1 轮门禁的 clippy 曾红**（首版用例文件 5 处告警：`doc_markdown` × 4 ＋
> `needless_borrows_for_generic_args` × 1）⇒ **本轮已同轮自纠**并复跑为绿（审计 §7.36.7）。

### 新增

- **ST 业务场景执行器（`UC-01~09`）**：BACKLOG **B-55** 的剩余面「UC-01~09 happy path 一条未补」
  ⇒ 新增 `uai-tests/tests/st_business_scenarios.rs`（**7 条**用例：UC-01 / 02 / 03 / 04 / 05 / 08 / 09）
  ＋ `scripts/run_st_uc_scenarios.ps1`（**零依赖** PowerShell 执行器 ＋ 报告聚合）。
  ⚠️ **与 `AC-01~08` 是两个不同集合** ⇒ **两个报告目录**（`reports/st/` 与 `reports/st-uc/`）、
  **两个 KPI**（`acceptance_pass_rate` 与 `scenario_pass_rate`）⇒ **互不污染**。
  实测 **7 passed / 0 failed**，判定 **pass 4 ／ partial 3 ／ fail 0**
  （`scenario_pass_rate` ＝ **0.5714**）。
  CI 的 `system-test` job 增至**两步**（第二步 ＋ `st-uc-report` artifact）⇒ **job 数仍为 9**。
- **UC-04 的「Vector 先于 Graph」由端口级间谍断言**：Vector 与 Graph 同属**阶段 5** ⇒
  先后顺序**不在** `stage_timeline`；本轮以 `SpyVectorStore` / `SpyGraphStore` 记录调用顺序断言。
- **UC-03 的「fail 假设 rank 靠后」按候选可判定**：Mock 物理预置是**场景级**（无法区分候选）
  ⇒ 自带**按候选区分**的端口替身（`SelectivePhysics`），实测「被否决候选置信度被折扣 ＋ rank 靠后」。

### 修复

- **`uai-cli <cmd> --json` 的 stdout 被 `tracing` 日志污染**（**B-66**，本轮发现 ＋ 本轮关闭）：
  `observability::init()` 的 `fmt::layer()` **默认 writer 是 `stdout`** ⇒ 只要运行期产生任何日志
  （网格校验告警 / LLM 降级 / 物理未参与……），**日志行与 JSON 载荷混在同一流里** ⇒ 消费方
  （`| jq` / `json.loads`）**直接解析失败**。实测：`uai-cli batch-submit tests/fixtures/edge_cases
  --json` 的 stdout 头部是 `… WARN uai_core::pipeline: mesh validation warning …`。
  修复：fmt layer 改 `.with_writer(std::io::stderr)` ⇒ **stdout 只承载数据**、日志仍在控制台可见。
  回归护栏：新用例的 `cli_json` helper **直接**解析 stdout（**不做任何容错**）。

### 文档

- **ST 设计书**（源 `docs/09-st-test-design/UAI-System-Test-Design.md`）新增 **§6.0 实现状态**
  （9 个 UC 逐条：判定 ＋ 用例名 ＋ 不可判定部分）＋ **§13 实现形态注记**（两个 PowerShell 等价物
  ＋ 两个报告 ＋ UC-06 / UC-07 未覆盖的登记）；拆分产物 `06-business-scenarios.md` / `13-cicd.md`
  由 `scripts/split_docs.ps1` **幂等重生成**（`-Check` **0 漂移 / exit 0**）。
- **新立 B-65**：`UC-01` / `02` / `04` / `08` 的**部分期望在当前实现上不可判定**
  （FIX-001 / FIX-002 资产缺失 ＋ 逐假设 / 逐 Part 节点 / 逐 `joint_candidate` 的粒度差）—— **待决策**。
- **B-55 更新**：UC 场景已落成 **7 条**可执行用例，但 **UC-06**（须先闭合 **B-51** ④）与
  **UC-07**（规格标 `scenario-v1+`，口径待裁定）仍无用例 ⇒ 本条**不得**视为关闭。
- BACKLOG 汇总更新：`待决策` 31 → **32**（B-65 入）、`已关闭` 17 → **18**（B-66 入）、
  `合计` 64 → **66**；已用脚本按逐条状态列重算，与汇总表**逐格对齐**（校验输出 `BILLING_OK`），
  且「关闭记录」表 **18** 行与「已关闭」桶**逐 ID 一致**。
- 来源台账 **v10.17 → v10.18**（§2.1 追加 HEAD 对照注记：`system-test` **2 步 ＋ 2 artifact**，
  **job 数仍 9**；旧值不改写）；`AGENTS.md` 与根 `README.md` 同步（测试规模 **416 → 423**、
  未决项 **64 / 31 → 66 / 32**、「**0.3.1 ~ 0.3.5 未发布**」→「**0.3.1 ~ 0.3.6 未发布**」）。
- 变异统计：**52 → 53 条 ＝ 有牙齿 48 → 49 ／ 空转 4（不变）**（新增 **M-OBS-1**：writer 改回
  `stdout` ⇒ UC-01 / UC-09 的 `cli_json` 直接解析失败 —— 修复前的实测失败输出即该变异的证据）。

## [0.3.5] - 2026-12-24

> workspace 版本号 `0.3.5`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.5`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> `Cargo.lock` **仅 4 个成员条目** `version` 联动（实测 `cargo update --workspace --offline
> --verbose` ⇒ **53 个第三方依赖全部 `Unchanged`**，零新增 / 零移除 / 零降级）。
> **本版本无 Rust 代码变更** —— 产物为 5 份文档（审计 / BACKLOG / 来源台账 / `AGENTS.md` / 根 `README.md`）。
> **未 `push`** —— `push origin main` / `push origin v0.3.5` 等用户明确放行（见审计 §7.35.9）。

### 文档

- **B-61 ① 的前提取证**（审计 §7.35）：4 个「产物型生成器」的 `OUTPUT` **指向仓库重组前的扁平布局**
  `D:\Rigin\docs\*.md`（旧路径下的 4 个文件**均已不存在**）⇒ 即便有 Python 也**只会在 `docs/` 根
  写出影子文档**、**不更新入库产物**；这 4 份入库文档**确系生成器产物**（表格单元格级字面量
  覆盖率 **99.2 ~ 99.6%**，章节骨架与 `SECTION_STRUCTURES` 逐项一致）⇒ **技术层面可复现**，
  但移植需**连带**移植共享库 `ipa_standards.py`（整套 **388 907 B**）
  ⇒ **① 的关闭条件「移植 ⇒ 产物可再生」并不自动成立**（移植只解决「能跑」，
  **不解决「谁是唯一事实来源」**）⇒ **不预判**，收敛为两个可执行选项交 owner 裁定。
- **新立 B-64**：4 个生成器的陈旧输出路径 ⇒ **影子文档 ＋ 漂移门禁盲区**
  （`split_docs.ps1 -Check` / `generate_index.ps1 -Check` / `refresh_folder_readmes.ps1`
  均**不覆盖** `docs/` 顶层的散落 `.md`）；当前 `docs/` 顶层**无**任何 `.md`
  ⇒ **仓内干净**，隐患**尚未发生**。
- **附带更正（2 处脱钩）**：B-61 的**逐条行**与第 33 轮汇总段**脱钩**（「余 11 个」vs「剩余面 5 个」）
  ⇒ 已按 `AGENTS.md` §2.4 的实际口径更正为「**11** 个不可复跑，其中 **6** 个已标注历史归档
  ⇒ **仍需处置 5** 个」；根 `README.md` 的**当前实现状态**节有 **2** 处引用未决项台账计数
  ⇒ 第 33 轮改台账时**未同步**（当时「31」即已失配）⇒ 本轮**一并更正为 64**，
  并把「**0.3.1 同样未发布到 crates.io**」更新为「**0.3.1 ~ 0.3.5 均未发布**」。
- BACKLOG 汇总更新：`待决策` 30 → **31**（B-64 入）、`部分关闭` **8**、`已关闭` **17**、
  `合计` 63 → **64**；已用脚本按逐条状态列重算，与汇总表**逐格对齐**（校验输出 `BILLING_OK`）。
- 来源台账 **v10.16 → v10.17**；`AGENTS.md` §2.4 同步 B-61 ① 取证结论与 B-64 登记。

## [0.3.4] - 2026-12-24

> workspace 版本号 `0.3.4`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.4`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> `Cargo.lock` **仅 4 个成员条目** `version` 联动（实测 `cargo update --workspace --offline
> --verbose` ⇒ **53 个第三方依赖全部 `Unchanged`**，零新增 / 零移除 / 零降级）。
> **本版本无 Rust 代码变更** —— 产物为 6 份源文档 ＋ 7 份拆分产物 ＋ 文档。
> **未 `push`** —— `push origin main` / `push origin v0.3.4` 等用户明确放行（见审计 §7.34.11）。
> **门禁**：两轮各 **6 / 6** 全绿（HEAD `63e8f77` 与自纠后的 `26fd196`）；测试 **416** passed / 0 failed；
> ST 验收 **8 场景 8 passed / 0 failed**，`acceptance_pass_rate` = **0.625**（与上轮同档）。

### Fixed

- **拆分产物丢失源文档 §0 的内容**：**6** 份源文档各含**两处** `## 0. 文档管理信息`
  ⇒ 拆分器「同名目标后者覆盖前者」⇒ 入库产物 `00-document-mgmt.md` 只保留**第二段**，
  **第一段整体被静默丢弃**。本轮用**机械差集**（逐行比对）量出丢失项：
  **6 / 6** 份缺 `### 0.4 用語集位置 (用語集)`（术语表位置指引；`AGENTS.md` §4 明列其为
  §0 文档管理信息的**必备项**）、**3** 份（04 / 05 / 06）缺「适用范围与读者」、
  **2** 份（05 / 06）缺「承認体系」。**处置**：把**无冲突**的实质量从第一段**移动**
  （非复制 ⇒ **零信息损失**、源文档不重复）到第二段，并由 `split_docs.ps1` 幂等重生成产物
  ⇒ 6 份产物「用語集位置」命中由 **0** 变为 **1 / 1 / 1 / 1 / 1 / 1**；
  ⚠ **首版迁移脚本在 04 / 05 / 06 上「只插不删」** ⇒ 源文档一度出现**重复段落**，
  且**误删了第一块的块尾 `---`**；**6 / 6** 份迁入小节与下一标题之间**缺空行**。
  ⇒ **同轮已自纠**（审计 §7.34.8）：逐字比对后删除重复副本 ＋ 补回块尾分隔线 ＋ 归一空行；
  复验「适用范围与读者」在 04 / 05 / 06 源文档中的命中 **2 → 1**、第一块内 `---` 计数 **0 → 1**；
  01 / 02 / 03 的 **2** 次命中经逐字比对**内容不同**（两种体例）⇒ **非重复，不动**；
  重编号仅限**无外部引用**处（01/02/03 的「适用范围与读者」`0.4 → 0.5`、
  05 的「参照文档一覧」`0.2 → 0.3`；**06 的 `§0.2 定位说明` 不动** —— 仓内 3 处引用指向它），
  并同步 01 自评表的「见 §0.4」→「见 §0.5」。证据 `f28d030`。
- **`.py` 一次性脚本的处置口径明确化**：6 个一次性脚本（`fix_doc_references` /
  `fix_mesh_parse` / `ipa_standardize_existing` / `ipa_standards` / `reorganize_docs` /
  `update_split_scripts`）的产物**已入库**、**不再需要复跑** ⇒ 在 `AGENTS.md` §2.4
  **标注为历史归档**（BACKLOG **B-61** 关闭条件 ②）⇒ B-61 剩余面收窄为 **5** 个。

### 文档

- 审计追加 **§7.34**（第 33 轮：§0 重复顶级标题的**内容丢失**取证与归位修复）；
  BACKLOG **B-62** 待决策 → **部分关闭**（内容丢失已量化并部分归位；旧表与新表冲突**待裁定**）；
  来源台账 **v10.15 → v10.16**；`AGENTS.md` §2.4 / §4 同步。

## [0.3.3] - 2026-12-24

> workspace 版本号 `0.3.3`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.3`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> `Cargo.lock` **仅 4 个成员条目** `version` 联动（实测 `cargo update --workspace --offline
> --verbose` ⇒ **53 个第三方依赖全部 `Unchanged`**，零新增 / 零移除 / 零降级）。
> **本版本无 Rust 代码变更** —— 产物为 2 个 PowerShell 脚本 ＋ 1 处 CI 增补 ＋ 文档。
> **未 `push`** —— `push origin main` / `push origin v0.3.3` 等用户明确放行（见审计 §7.33.8）。

### Added

- **`scripts/gen_edge_case_fixtures.ps1`**（Python-free 夹具生成器）：`gen_edge_case_fixtures.py`
  的逐条移植 —— 生成 `tests/fixtures/edge_cases/` 的 **8** 份 `.obj` 夹具。**零新依赖**
  （仅 .NET 标准库）、确定性输出、UTF-8 无 BOM、行尾平台原生；定点格式化按
  `round-half-even` ＋ 不变文化（对齐 Python 的 `f"{x:.6f}"`）。
  **等价性铁证**：生成端 LF 归一后与**已入库 blob** 的 **Git blob OID 8/8 逐字节一致**
  （SHA256 逐个 MATCH，顶点数/三角形数亦与入库 header 相同）⇒ 移植等价成立。
  附 `-Check` 模式（只校验漂移不落盘，有差异 exit 1）。证据 `da1627c`。
- **`scripts/refresh_folder_readmes.ps1`**（Python-free 目录 README 漂移**检测器**）：
  `refresh_folder_readmes.py` 的等价移植 —— `FOLDER_META` 与主文档映射**仍只存于 `.py`**
  （PS 版当文本解析、**不执行** Python ⇒ 数据表不双写）。**默认只报差异、不写盘**
  （`-Force` 才覆盖）：实测与已入库的 **12** 份目录 README **全部 DRIFT** ⇒ 模板已陈旧，
  跑它会摧毁 `00-project-mgmt` 等目录的**手工维护内容** ⇒「唯一事实来源」待裁定（**B-63**）。
  证据 `da1627c`。
- **CI 第 9 个 job `fixture-drift`**：`.github/workflows/ci.yml` 新增 ——
  `tests/fixtures/edge_cases/` 的 **8** 份 `.obj` 必须与生成器**逐字节一致**
  （`pwsh -File scripts/gen_edge_case_fixtures.ps1 -Check`）⇒「夹具损坏 / 丢失」从此是**红灯**。
  **刻意挂在 `windows-latest`**：夹具几何含 `sin`/`cos`/`sqrt`，Python 的 `math.*` 与 .NET 的
  `System.Math.*` 在**同一平台**上调用同一套 libm ⇒ 逐位相同；跨平台理论上可能差最后 1 ULP
  ⇒ 校验必须在同平台做（本机无 Linux 环境 ⇒ 跨平台行为**未能实测**，登记 ⏳）。证据 `f50f7b6`。

### 文档

- 审计追加 **§7.33**（第 32 轮：夹具生成链的 Python-free 化 ＋ 目录 README 生成器的陈旧性取证）；
  BACKLOG **62 → 63** 件（**B-61 部分关闭**、**B-63 新增**）；
  来源台账 **v10.14 → v10.15**；`AGENTS.md` §2.4 与 §5（CI **9** job）更新；`README.md`
  「当前实现状态」补夹具产物可复现一行、CI 现状 7 → **9** job、未决项 62 → **63**。
  证据 `710f0e9` / `7b6d412`。
- **计数更正与受控实验入档**：目录 README 的漂移计数由 **11** 更正为 **12**
  （受控实验：在 `docs/` **副本**上执行 `-Force` ⇒ 写盘 **12** 份、`00-project-mgmt/README.md`
  **39 行 → 29 行**、**3 个手工分组小节**被丢弃 ⇒ B-63 的隐患由推测转为可复现实测）；
  追踪矩阵 `docs/02-basic-design/UAI-Basic-Design.md` §17 补「夹具生成器已有 PowerShell 等价实现」
  注记，拆分产物由 `split_docs.ps1` 幂等重生成（`-Check` 0 漂移 / exit 0）。证据 `af9e9c7`。

## [0.3.2] - 2026-12-23

> workspace 版本号 `0.3.2`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.2`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> `Cargo.lock` **仅 4 个成员条目** `version` 联动（实测 `cargo update --workspace --offline
> --verbose` ⇒ **53 个第三方依赖全部 `Unchanged`**，零新增 / 零移除 / 零降级）。
> **本版本无 Rust 代码变更** —— 产物为 2 个 PowerShell 脚本 ＋ 1 个 `.py` 修正 ＋ 文档。

### Added

- **`scripts/split_docs.ps1`**（Python-free 拆分器）：`split_docs.py` 的逐条移植 ——
  按 §N 一节一文件生成 `docs/**` 的拆分产物。`SOURCES` 数据表**仍只存于 `split_docs.py`**
  （唯一真源），本脚本**当文本解析**、**不执行** Python ⇒ 两边不可能漂移。
  附 `-Check` 模式（只校验漂移不落盘，有差异 exit 1）。证据 `bf72460`。
- **`scripts/generate_index.ps1`**（Python-free 目录索引生成器）：`generate_index.py` 的
  等价移植 —— `version` / `purpose` / `summary` 取自 `generate_index.py`、
  slug ↔ 文件名映射取自 `split_docs.py`（**不使用** `generate_index.py` 里那份重复的
  `SLUGS` 复制品）。新增「**自由区保留**」规则：模板之外的手工补记（如
  `06-mock-testing/README.md` 的「⚠️ 实现状态提示」块）重生成时**原样保留**。
  附 `-Check` 模式。证据 `bf72460`。

### Fixed

- **拆分器的回链口径缺陷 ⇒ 产物不可复现**：`split_docs.py` 的 `render_header` 收了
  `out_dir` 参数却**从未使用**，把「返回原文」链接写成 `../{src}`（`src` 相对 docs 根）
  ⇒ 对**嵌套子目录** 的 `out_dir`（`02-basic-design/20-technology-selection`）生成
  **失效链接**。该源 **21** 份产物的链接曾被手工修正（`d4131bd`）而**生成器未同步**
  ⇒ 重跑即回退。修正口径 ＝ `../` ＋ 源文件相对「**`out_dir` 父目录**」的路径
  （`.ps1` 与 `.py` **两侧同步**）。证据 `bf72460`。
- **拆分产物的换行口径**：输出改用 `[Environment]::NewLine]`（平台原生），与 Python
  `Path.write_text()` 的默认换行翻译语义一致（Windows → CRLF / Linux → LF）
  ⇒ 在 Linux CI 上「checkout（LF）＝ 生成（LF）」⇒ `-Check` 可作 CI 漂移门禁。
- **拆分器 / 索引生成器的 3 处平台相关缺陷**（为把漂移检查变成 CI 门禁而修正）：
  ① 路径把 `/` 替换成 `\` ⇒ POSIX 上源文件「不存在」⇒ **静默跳过 ⇒ 漂移检查假绿**
  ⇒ 改为正斜杠拼接；② 换行硬编码 CRLF ⇒ 改为平台原生；
  ③ 索引「大小」列取**原始字节数**（Windows CRLF 工作树 vs Linux LF 检出 ⇒ 同一文件两个数）
  ⇒ 改为按 **LF 归一后的字节数**计（`.ps1` ＋ `.py` 两侧同步），该口径亦**回到历史生成口径**。
- **同名目标被写两遍 ⇒ 每次都报假漂移**：6 份源文档的 `## 0.` 顶级标题各重复 2 次
  ⇒ 两个 section 映射到同一目标文件。拆分器改为**按目标路径折叠、以最后一次为准**
  （与 Python 版落盘结果一致），并打印 `[dup] 同名目标被覆盖` 告警。证据 `bf72460`。

### Changed

- **`docs/02-basic-design/17-traceability-matrix.md` 的 §17.1 实现状态矩阵（122 行）
  归位到源文档** `docs/02-basic-design/UAI-Basic-Design.md` §17 末尾 ——
  该内容此前**只存在于拆分产物**、源文档全文 0 处 "17.1" ⇒ 重新生成会**摧毁**它。
  处置为**原样搬回**（逐字节搬运、不改一字）⇒ 重新生成后产物与已入库版本**逐字节一致**。
  证据 `77add4c`。
- **接口契约文档与实现同步（BACKLOG B-57 关闭）**：`docs/03-detailed-design/UAI-Detailed-Design.md`
  §8.2 补齐**字段级**响应口径 —— `joint_candidates`（`List<JointHypothesis>`，含联合置信度与
  联合证据，`UAI-FR-TOP-006`）与 `HypothesisSummary.source_rule_refs`（`AC-03` 的
  `triggering_rules` 引用），并新增 `HypothesisSummary` / `JointHypothesis` / `JointEvidence`
  三张字段表；§8.4 CLI 映射表补齐**现行 10 个子命令**并更正 `export` 的入参为
  **mesh 文件路径**。拆分产物 `08-interface-design.md` 由工具幂等重生成。证据 `77add4c`。
- **CI 第 8 个 job `docs-drift`**：`.github/workflows/ci.yml` 新增 —— 拆分产物与目录索引
  必须与源**逐字节一致**（`pwsh -File scripts/split_docs.ps1 -Check` ＋
  `pwsh -File scripts/generate_index.ps1 -Check`）⇒ 「改了源文档却忘了重生成」从此是**红灯**。
  跨平台可用的 3 个前提（正斜杠路径 / 平台原生换行 / LF 归一的大小口径）见审计 §7.32.4.1。
- **目录索引的陈旧项自愈**：`docs/**/README.md` 补列 **6** 份漏列文档
  （`03-detailed-design` 目录）＋ 刷新 4 份文件的过期大小。证据 `77add4c`。
- **MSRV 口径回正**：2 份 tech-selection 拆分产物（`04-preconditions-constraints.md` /
  `06-core-language.md`）的 MSRV 由 **1.75** 更正为 **1.98**（与源文档一致）。证据 `77add4c`。

### 文档

- 审计追加 **§7.32**（第 31 轮：文档工具链的 Python-free 化 ＋ 拆分产物可复现性）；
  BACKLOG **60 → 62** 件（**B-57 关闭**、**B-61 / B-62 新增**）；
  来源台账 **v10.13 → v10.14**；`AGENTS.md` §2.4 更新为「拆分产物**可以**重生成，
  但必须走 PowerShell 工具」并登记两处「内容只存在于产物」的陷阱。证据 `f5c7d63`。

## [0.3.1] - 2026-12-23

> workspace 版本号 `0.3.1`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.1`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。
> `Cargo.lock` **仅 4 个成员条目** `version` 联动（实测 `cargo update --workspace --offline
> --verbose` ⇒ **53 个第三方依赖全部 `Unchanged`**，零新增 / 零移除 / 零降级）。

### Added

- **`uai-cli corrections` 子命令**（CLI 的第 **10** 个）：列出人工修正记录 ——
  只读 `RunStore::experience().records()`，**零 Provider 依赖**；支持
  `--kind joint|region` / `--accepted` / `--rejected` / `--target-id` / `--id`
  五类过滤；JSON 输出为三段式响应封装，`data.total` 是**过滤后**条数、
  `data.store_total` 是**过滤前**总条数（两者并存可区分「没有记录」与「被过滤掉了」）。
  `--accepted` 与 `--rejected` 互斥（clap `conflicts_with`）；未知 `--kind`
  ⇒ `UAI-E-1021`（`field = kind`）。过滤全部落在 CLI 侧，**核心层零改动**
  （`ExperienceStore` 未引入查询 DSL）。证据 `1836ae4`。
- **CLI 查询入口的跨进程用例**：`uai-cli/tests/api_cli_integration.rs` 新增 **7** 条
  （实测 **7 passed / 0 failed**）。证据 `1836ae4`。
- **CI 独立 `system-test` job**：`.github/workflows/ci.yml` 新增第 **7** 个 job ——
  ST fast（`AC-01~08`）＋ `reports/st/` artifact（`actions/upload-artifact@v4`，
  `if-no-files-found: error`）。证据 `1836ae4`。

### Changed

- **`ST-AC-05` 改为真的调用 CLI 二进制**：`uai-tests/tests/st_acceptance.rs` 的
  ST-AC-05 增加第 5 段断言 —— 真实执行 `uai-cli corrections --json` 并核对
  `data.total == 1` 与 `records[0].target_id` 一致 ⇒ `AC-05` 的「可查询」
  不再只在进程内 API 上成立（此前缺口 **B-54**）。二进制定位用 `current_exe()`
  **上溯两级** ⇒ **不依赖 CWD / PATH / 环境变量**。证据 `1836ae4`。

### Fixed

- **`scripts/run_st_acceptance.ps1` 的 4 处缺陷**：① `-Only` 过滤完全失效
  （过滤串从未 append 到 `$cargoArgs`）⇒ 改为**逐场景串行执行**（libtest 只接受
  **一个**位置过滤参数，`a|b` 不是正则）；② 缺 `latency_p99_ms`
  （度量口径要求 p50 / p95 / p99 **三个**分位）⇒ JSON ＋ Markdown 双补；
  ③ `$TargetDir` 缺省值是 Windows 绝对路径 ⇒ 改为**平台中立**的系统临时目录；
  ④ 裸调 `rustc --version`（`rustc` 未必在 PATH 上）⇒ 改为
  「`Get-Command rustc` 命中才调」。另新增 `-Jobs` / `-AggregateOnly` 参数，
  并在脚本内**先** `cargo build -p uai-cli`（`cargo test -p uai-tests`
  **不会**构建另一个包的二进制，而 `ST-AC-05` 要真的调用该二进制）。证据 `1836ae4`。
- **`scripts/run_ci_gates.ps1` 的 cargo 回退链绕过版本 pin**：原 fallback 指向
  `...\stable-...\cargo.exe` ⇒ ① **绕过 `rust-toolchain.toml` 的 1.98 pin**
  （MSRV 门禁形同虚设）② 路径**硬编码到单机** ⇒ 改为优先用 **rustup proxy**
  （`<CARGO_HOME>/bin/cargo.exe`，本机实测解析为 cargo 1.98.0）；
  同时把裸调 `rustc --version` 改为「PATH 命中才调，否则退回 proxy」。
- **`scripts/run_st_acceptance.ps1` 的 cargo 回退链**：与上述同口径改为
  rustup proxy（原先在 PATH 无 cargo 时直接 `exit 2`）。证据 `1836ae4`。
- **ST 报告的 Markdown 指标名首字母被反引号转义吃掉**：生成行是**双引号**字符串，
  而反引号在 PowerShell 里是转义字符 ⇒ `` `a `` 被解释成 BEL（U+0007）
  ⇒ 实测渲染为「- <BEL>cceptance_pass_rate: ...」。改为**双反引号**转义；
  实测产出文件含 `0x07` 字节数 = **0**。证据 `2bc6b61`。
- **ST 聚合的 KPI 指标不幂等**：聚合 glob `Get-ChildItem -Filter 'ST-*.json'` 在 Windows 上
  **大小写不敏感** ⇒ 上一轮**自己产出的** `st-report.json`（同一目录）被当成第 9 个「场景」
  ⇒ `acceptance_pass_rate` 由 5/8 = **0.625** 漂移到 5/9 = **0.5556**。
  修法：① 文件名排除 `st-report*`；② **内容校验**（非空 `scenario_id` ＋ 合法 `verdict`）；
  ③ **幂等性自检**（`scenario_total` 必须等于互异 `scenario_id` 数，不等则 `exit 1`）。
  复测：连续两次聚合均为 `scenarios: 8 / pass: 5 / partial: 3 / fail: 0` ／ `0.625`。证据 `ff5684e`。

## [0.3.0] - 2026-12-23

> workspace 版本号 `0.3.0`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.3.0`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行；
> 且根 `LICENSE`（AGPL-3.0）与 `Cargo.toml` 的 `MIT OR Apache-2.0` 声明仍不一致
> （**B-43**，经 owner 裁定维持现状）。

### Added

- **ST 验收执行器**（`AC-01~08` 的**可执行部分**）：新增 `uai-tests/tests/st_acceptance.rs`
  （8 条场景，命名遵循 `docs/09-st-test-design/05-strategy.md:51`，隔离按 `:55`）与
  `scripts/run_st_acceptance.ps1`（报告聚合器，产出 `reports/st/`）。
  实测 **8 passed / 0 failed**，`acceptance_pass_rate` = **0.625**
  （8 场景：pass 5 ／ partial 3 ／ fail 0；partial = `AC-01` / `04` / `07`）（证据 `1c2f8be`）。
- **关节候选进入输出面**：`PipelineOutput::joint_candidates`、`StatusResponse::joint_candidates`、
  `HypothesisSummary::source_rule_refs`，`JointHypothesis` 加 `Serialize` / `Deserialize`
  —— 此前 `joint_candidates` 只是管线内的局部变量，关节置信度与关节性证据**在任何输出面都不可见**（证据 `1c2f8be`）。
- **Provider「仅配置切换」装配层**（EXIT-008）：`ProviderProfile` ＋ `ProviderRegistry` ＋
  `PipelineProviders::from_profile`；4 端口全部换独立实现后**整条流水线产物逐字段相等**
  （证据 `a28fc80`）。
- **EXIT-004 的物理否决候选降级与重排**：候选循环改为「物理否决的候选**不被采用**」，
  使「物理失败 ⇒ 排序变化」在架构上成为可能（证据 `6e136ec`）。
- **EXIT-002 的关节性联合证据**：置信度由「瓶颈强度」改为**瓶颈证据 × 关节性证据**；
  折角（相邻面法向最大夹角）作为候选条件；关节轴改**局部** 2-环邻域 PCA；
  反例资产 `FIX-005_hinged_two_segment.obj`（176 顶点 / 320 三角形，PowerShell 确定性生成器，
  重跑 SHA256 一致）⇒ 反例与正例置信度差 **0.78 > 0.3**（证据 `887c3f2`）。
- **反例夹具确定性生成器**：`scripts/gen_counterexample_fixtures.ps1`（证据 `887c3f2`）。

### Changed

- **版本号升至 `0.3.0`**：根 `[workspace.package] version` 与 **4 处**成员间 path 依赖的
  `version` 同步更新（`uai-cli` → `uai-core`、`uai-mock-providers` → `uai-core`、
  `uai-tests` → `uai-core` / `uai-mock-providers`）；`Cargo.lock` 仅 4 个成员条目联动
  （**53 个第三方依赖零变动**，实测 `cargo update --workspace --offline` 输出
  `Locking 4 packages` ＋ `53 unchanged dependencies`）。
- **README「当前实现状态」节以现状重写**（基准 `588af34`，逐行带测试名 / `file:line` 实证）；
  原基线 `d31549e` 的表**保留在折叠块内不删改**。`AGENTS.md` 同步补正
  （docs 地图 **15 个子目录 / 272 份 md**、本机无 Python 的事实、版本号）。
- **退出准则补断言**：EXIT-001 由「仅覆盖 `cube.obj`」扩到**全部内置 `.obj` 夹具**逐个跑完整链路；
  EXIT-003 新增 Mock LLM 超时的**整链路**降级断言（真实阻塞后返回 `LlmError::Timeout`）；
  EXIT-006 的阶段 5 在**无向量端口**时由恒记 `Success` 改为 `Skipped`（证据 `371186d`）。
- **CASE-121 / 122 / 124 断言强化**：请求字段落盘回读、字段形状逐项断言（不再只断言「非 null」）、
  批量提交 10 个互异 `run_id` 且损坏资产不阻塞其余（证据 `371186d`）。
- **`topology::principal_axes` 符号规范化**（**B-42** 关闭）：判定分量 = 绝对值最大者、
  并列取索引最小；为纯函数，不影响既有的输入序无关性（证据 `371186d`）。

### Fixed

- **CI `docs` job 既有缺陷 ＋ 本地门禁补入第 6 道**：`scripts/run_ci_gates.ps1` 增加
  `cargo doc --no-deps --workspace` ＋ `RUSTDOCFLAGS="-D warnings"`，与 CI 的 **6 个 job**
  真正对齐；此前本地只跑 5 道，**掩盖**了一个真实的 rustdoc 断链缺陷（证据 `ce810bc`）。
- **clippy 门禁清零**：本轮末次复跑 `cargo clippy --all-targets --all-features -- -D warnings`
  **0 warn**；末段 4 处修复均为**机械性**（标识符补反引号、浮点改 1e-6 容差比较、
  format 参数内联），未加 `allow`、未改断言语义。
- **EXIT-006 阶段轨迹语义修正**：见上「Changed」（证据 `371186d`）。

### Known issues

- 根 `LICENSE` 是 **AGPL-3.0**，而根 `Cargo.toml` 声明 `license = "MIT OR Apache-2.0"`，
  两者不是同一套授权。**经 owner 裁定维持现状不改** ⇒ **0.3.0 同样不发布到 crates.io**。
  登记为 **B-43**（待决策，优先级高）—— 真正发布前必须由 license owner 对齐。
- `AC-01` / `AC-04` / `AC-07` 仅为 **partial**：`AC-01` 缺 `FIX-003` 资产与代码里的「类别」概念
  （**B-53**）；`AC-04` 的主判据（真实通过率）**不可判定** —— Mock 物理为**场景级**预置，
  通过率与资产无关，且「正常通过场景 ≥ 70%」前置实测仅 **14%**（**B-50**）；
  `AC-07` 缺 Experience Graph 写入路径、且判据与 `RunState` 无 `PartiallyCompleted` 的语义冲突
  （**B-51** / **B-52**）。连同 `AC-05` 的 CLI 查询入口缺失（**B-54**）、ST 未接入 CI 独立 job
  （**B-55**）、`StageRecord` 无 per-stage 产出（**B-56**）、接口契约文档未同步（**B-57**）、
  验证报告口径的场景依赖（**B-58**），共 **B-50 ~ B-58** 九件**待决策**。
- EXIT-002 的折角判据**不识别分支型关节**（Y 形分叉实测最大折角 **31°** < 60° ⇒ 0 候选，
  **B-47**）；**锐边一律成候选**，真伪关节的最终判别仍缺 Grammar / Motion / Physics 侧证据
  （**B-48**）；`min_degree` / `curvature_threshold` 与实现量纲不一致（**B-49**）。
- Mock 物理契约无 per-candidate 维度 —— 场景级预置无法区分候选，契约扩展属规格变更（**B-46**）。
- CASE-121 / 122 / 123 / 124 / 128 **仍无变异证据**（仅 CASE-126 有 M-API-1）（**B-32** ⑤）。
- **覆盖率未接入 CI**：无 `cargo-tarpaulin`、CI 无覆盖率 job（安装需联网编译并新增本机工具面）。

---

## [0.2.0] - 2026-12-20

> workspace 版本号 `0.2.0`（根 `Cargo.toml` `[workspace.package] version`，4 个成员 crate 经
> `version.workspace = true` 继承）。发布 tag：`v0.2.0`。
> 该版本**未发布到 crates.io** —— `release.yml` 只做 `cargo publish --dry-run` 打包校验，
> 真正的 `cargo publish` 需 registry token 并由 maintainer 本地执行（证据 `9704103`）。

### Added

- **rig-centric 架构重写**：`uai-core` 拆分为拓扑 / 证据 / 关节 / 流水线 / Provider 端口
  （证据 `8f149d7`），并在此之上落地：主自动绑定流水线端到端实装（`8770b4f`）、
  MOD-013 域层 ＋ CLI 四子命令 `submit` / `status` / `correct` / `batch-submit`（`214dbd9`）、
  自写 ASCII FBX 7.4 写出器（`46592cb`）、MOD-003 Topology Feature Engine（`51ad622`）、
  MOD-008 四段式 rig 编译链 ＋ skin weight（`140019f`）、CASE-080 golden snapshot（`e243c7e`）、
  `MockConfigError` 汇入 `UaiError`（`347c6ee`）。
- **`uai-cli` 新增 `result` 子命令** ＋ `uai-core` 新增 `stage_timeline` 阶段轨迹 ——
  来自崩溃会话 `mvs_ee916c19` 的未提交在途成果，经救援分支 `agent/rescue-wip`（`72f9db8`）
  并入 `dev`（`1bfba58`）。
- **CI 6 job 版**：`lint` / `test` / `docs` / `msrv` / `windows` / `build`，触发 `main` + `dev`，
  含 `concurrency` 取消机制（证据 `9704103`）。
- **发布流水线**：`.github/workflows/release.yml` —— `v*` tag 触发的全量门禁 ＋
  `cargo publish --dry-run` ＋ 三平台构建 ＋ artifact 上传；同批新增 `CHANGELOG.md`
  与 `CONTRIBUTING.md`（证据 `9704103`）。
- **跨 crate 契约测试** 14 条 ＋ 3 份夹具（证据 `38c37da`）；CASE-214 由 stub 断言改为真实
  D-43 契约（`c23c1cc`）。
- **实现状态台账** `UAI-IMPL-001`（能力 → 状态 → 证据的唯一真源，证据 `fe7b52e`）；
  GitHub Wiki 页面源 15 页（`7ef5444`）；仓库 agent 入口 `AGENTS.md`（`00d7262`）。

### Changed

- **main → dev 合并**：以 main 侧 rig-centric 骨架逐文件解 16 个冲突，并把 dev 的 10 月几何修复
  逐条移植（证据 `330db6a`）—— 共面缝与真实结构边的区分（`7d3011d`）、平均曲率算子改用
  Meyer 标准式（`2ce33ea`）、PCA 确定性 / 对称性严格性 / 中轴 decline（`eb5fae4`）、
  语义错配修正（`2afff8f`）、未命中不等于距离 0（`e0ecfd9`）。
- **版本号升至 `0.2.0`**：根 `[workspace.package] version` 与 3 个成员 crate 的成员间 path 依赖
  `version` 同步更新；`Cargo.lock` 中 4 个成员条目随之联动（**无第三方依赖变动**）。
- **mock provider**：6 个失败测试中 3 处实现缺陷 ＋ 3 处不成立的夹具修复（证据 `70f381f`）。

### Fixed

- **打包阻断**：成员间 path 依赖补 `version` 字段，3 个可发布 crate 现均可 `cargo package`
  （证据 `d52602c`）。
- **clippy 门禁清零**：冗余闭包改法（`2c2a7c3`）＋ `doc_markdown` 反引号（`3905c79`）
  ＋ `clippy --fix` 批量修正（`27863dc`）；CI lint job 首次真正转绿（`81ec164`）。
- **5 处 intra-doc 断链**修复，`RUSTDOCFLAGS="-D warnings" cargo doc` 不再失败（证据 `3905c79`）。
- **CI artifact 路径**：Linux runner 上原上传 `uai-cli.exe`（恒空）改为 `uai-cli` ＋
  `if-no-files-found: error`（证据 `9704103`）。

### Known issues

- 根 `LICENSE` 是 **AGPL-3.0**，而根 `Cargo.toml` 声明 `license = "MIT OR Apache-2.0"`，两者不一致。
  **本轮经 owner 裁定维持现状不改**，登记为未决项 **B-43**（待决策）——
  真正 `cargo publish` 到 crates.io 前必须由 license owner 对齐。
- `topology::principal_axes` 使用 `SymmetricEigen` 求主轴，**特征向量符号任意**，
  下游关节轴方向不可复现；dev 侧的符号固定修复在 main 侧无等价物。登记为 **B-42**（待修正）——
  该改动会翻转关节轴方向并牵动 CASE-080 golden 基线，须单独取证、单独升版。
- `uai-core` 单元测试通过相对路径 `../tests/fixtures/*.obj` 读取 fixture，依赖测试进程 CWD
  恰为 package 根目录。
- 尚未发布到 crates.io：`uai-core` 需先于其余 crate 存在，故 crates.io 发布须分两轮
  （`uai-core` → 其余），由 maintainer 本地执行（证据 `9704103`）。

---

## [0.1.0]

> 仓库内 workspace 版本号为 `0.1.0`（根 `Cargo.toml` `[workspace.package] version`）。
> 该版本**尚未发布到 crates.io**: 截至本次提交仓库内无任何 `git tag`，
> `cargo publish` 也从未执行过。下列条目描述的是 0.1.0 在库内的实际内容。

### Added

- 建立 cargo workspace，4 个成员 crate 一次成型: `uai-core` / `uai-mock-providers` /
  `uai-cli` / `uai-tests`（证据 `ac71ea7`）。
- `uai-core` mesh 模块（`.obj` 解析入口 `MeshInput::from_file`）（证据 `ac71ea7`）。
- `uai-cli` 命令行入口（证据 `ac71ea7`）。
- 单元测试 `UAI-UT-CASE-001~009` mesh 解析 / 格式 / 边缘用例（证据 `678fee1`）。
- 单元测试 `UAI-UT-CASE-010~020` `module_skeleton` 占位（证据 `5a0795c`）。
- `uai-tests` 跨模块 smoke 测试（证据 `08fe0b3`）。

### Changed

- MSRV 从 1.82 / 1.89 统一升到 **1.98**（`rust-toolchain.toml` 与
  `[workspace.package] rust-version` 同步）（证据 `9e9263f`、`d0cf6eb`）。

### Known issues

- 根 `LICENSE` 是 **AGPL-3.0**，而根 `Cargo.toml` 声明 `license = "MIT OR Apache-2.0"`，
  两者不一致，发布前必须由 license owner 拍板对齐。
- `uai-mock-providers` / `uai-cli` 的 workspace 内 path 依赖未写 `version` 字段，
  `cargo publish` 会拒绝；`uai-tests` 已设 `publish = false`。
- `uai-core` 单元测试通过相对路径 `../tests/fixtures/*.obj` 读取 fixture，
  依赖测试进程 CWD 恰为 package 根目录。
- `uai-mock-providers/src/lib.rs:4-7` 的 4 个 intra-doc link 指向尚未实装的占位类型
  （`MockLlmProvider` / `MockPhysicsProvider` / `InMemoryVectorProvider` /
  `PetgraphGraphProvider`），导致 `RUSTDOCFLAGS="-D warnings"` 下 `cargo doc` 失败（exit 101）。
- **既存 CI lint 门禁已经是红的**（非本次改动引入）:
  `cargo clippy --workspace --all-targets --all-features -- -D warnings` 报
  37 errors（`uai-core` lib target）/ 101 errors（含 lib test target），exit 101。
  绝大多数是 `clippy::doc_markdown`（doc 注释里 `PoC`、`[UAI-Logic-Design §4.x]` 之类未加反引号），
  另有少量 `uninlined_format_args` / `duplicated_attributes` / `unreadable_literal` /
  `cast_precision_loss` / `match_same_arms`。涉及的 `.rs` 文件不属本次改动范围。
