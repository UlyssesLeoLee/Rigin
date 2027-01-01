# AGENTS.md — Rigin / UAI Agent 入口

> 本文件是 Rigin 仓库的 agent 入口。目标：新 agent **10 分钟内**知道怎么跑命令、什么不能碰、去哪找什么。
> 内容全部为本仓实证事实（核验基线：`d31549e`）。凡未标注来源的判断，请以 `git log` / 实跑结果为准，不要沿用本文件的过期结论。
> 详细治理依据见 [`RGS-SPEC-P0P1-FIX.md`](RGS-SPEC-P0P1-FIX.md)（§4 关键约束 / §5 已知缺口）。

---

## 1. 项目是什么

**Rigin** = **UAI（Universal Articulation Intelligence）** 项目的代码与文档仓库。

核心问题不是"骨骼该放哪里"，而是：**一个三维结构应该如何拆分、如何连接、如何运动？** 系统综合
Geometry / Topology / Motion / Semantics / Physics 与历史结构知识，推导结构证据、关节假设与
Universal Rig 表示，经物理验证闭环形成可自我修正的结果。Skeleton 只是最终输出形式之一。

- 运行时语言：**Rust 为核心**，Python 仅作隔离适配层（不承载核心领域逻辑）。
- 阶段：**PoC（最小闭环）**。目标 G1–G8 见 [`docs/01-requirements/06-goals.md`](docs/01-requirements/06-goals.md)；
  总体目标与阅读顺序见 [`README.md`](README.md)。
- ✅ **已消解的文档/现实背离（HEAD 对照，2026-12-23 第 29 轮发布）**：此前 `README.md` 末段写
  "尚未进入 PoC 与代码实现阶段"，与仓库已有的 4 个 crate 实际代码背离。**第 29 轮已按现状重写
  `README.md` 的「当前实现状态」节**，原基线表保留在折叠块内**不删改**。
  **第 30 轮再次按 HEAD 对照更新**（基准 `588af34` → **`1836ae4`**：CLI 9 → **10** 个子命令、
  测试 409 → **416** 条、CI 6 → **7** job、BACKLOG 58 → **60** 件），同样**不删改**历史基线。
  **第 31 轮（2026-12-23）**：**Rust 代码零改动**（测试仍 **416** 条、CLI 仍 **10** 个子命令）——
  新增 2 个 **Python-free** 文档工具（`scripts/split_docs.ps1` 拆分器 ＋ `scripts/generate_index.ps1`
  目录索引生成器）＋ CI 第 **8** 个 job **`docs-drift`**（拆分产物 / 目录索引与源**逐字节**一致）；
  BACKLOG 60 → **62** 件（**B-57 关闭**、**B-61 / B-62 新增**）；`docs/` 的拆分产物与目录索引
  **从本轮起可重生成**（此前因本机无 Python 而**不可自愈**）。
  引用项目阶段仍**以代码与 `git log` 为准**。
  **第 35 轮（2026-12-25）**：**`UC-01~09` 业务场景落成可执行用例** —— 新增
  `uai-tests/tests/st_business_scenarios.rs`（**7** 条：UC-01 / 02 / 03 / 04 / 05 / 08 / 09）
  ＋ `scripts/run_st_uc_scenarios.ps1`（报告 `reports/st-uc/`，KPI `scenario_pass_rate`
  ＝ **0.5714**）；CI 的 `system-test` job 增至**两步**（第二步 ＋ `st-uc-report` artifact）；
  测试 416 → **423** 条、CLI 仍 **10** 个子命令、CI 仍 **9** 个 job、BACKLOG 64 → **66** 件
  （**B-66 关闭**、**B-65 新增**）。本轮另有 **1 处 Rust 修复**：`observability::init()` 的
  fmt layer 改写 `stderr` ⇒ `uai-cli <cmd> --json` 的 **stdout 只承载数据**（此前日志行与
  JSON 载荷同流，消费方解析失败 —— BACKLOG **B-66**）。
  **第 36 轮（2026-12-25）**：**`UAI-POC-EXIT-001~008` 退出准则落成可执行门禁** —— 新增
  `uai-tests/tests/exit_criteria.rs`（**8** 条：EXIT-001 ~ 008）＋ `scripts/run_exit_criteria.ps1`
  （报告 `reports/exit/`，KPI `exit_criteria_pass_rate` ＋ `exit_criteria_closure_rate`）；
  CI 的 `system-test` job 增至**三步**（第三步 ＋ `exit-report` artifact）、`test` job 增
  **EXIT-007 模块隔离**步骤（`cargo test -p uai-core --lib topology` ＋ `--lib evidence::`）、
  本地门禁脚本由 **6** 道增至 **8** 道；测试 423 → **431** 条、CLI 仍 **10** 个子命令、
  CI 仍 **9** 个 job、BACKLOG 66 → **70** 件（**B-67 ~ B-70 新增**）。
  ⚠️ 三套集合（`AC-01~08` / `UC-01~09` / `EXIT-001~008`）⇒ **三个目录、三个 KPI**，互不污染。
  **第 37 轮（2026-12-25）**：**ST / UC 执行器的「空报告绿灯」漏洞 ＋ 版本同步门禁** ——
  两个聚合脚本（`run_st_acceptance.ps1` / `run_st_uc_scenarios.ps1`）原先把「**0 条场景**」计为
  `$failed` = 0 ⇒ `if ($failed -gt 0)` **不触发** ⇒ **空报告也 exit 0** ⇒ v0.3.8 的 CI 里
  ST 与 UC 两步在**空报告**下是**绿灯**（只有退出准则那步红，因为它早已把缺失分片补成 `fail`）
  ⇒ 现按**预期 id 清单**补齐缺失分片为 `fail`（报告条数**恒为** 8 / 7，缺失必红）；
  新增 `scripts/check_version_sync.ps1`（**零依赖**、跨平台）＋ CI `lint` job 增**第 4 步**
  （**job 数仍 9**）＋ 本地门禁由 **8** 道增至 **9** 道；测试仍 **431** 条、CLI 仍 **10** 个
  子命令、BACKLOG 73 → **75** 件（**B-74 / B-75 新增并关闭**）。
  ⚠️ 本轮另有 **3 处自造缺陷**（升版漏改 1 处成员间 path 依赖字面量、文档补丁 helper 造的
  **41 个 `CR CR LF`**、同一 helper 的锚点命中**单元格**而非**行边界**导致 BACKLOG 表格两行
  被拼成一行 —— **被 BACKLOG 账单自检拦下**）—— **均同轮自纠**，详见审计 §7.38。
  **第 38 轮（2026-12-26）**：**修复第 37 轮引入的「重复分片检测失效」回归 ＋ 关闭 B-33** ——
  第 37 轮的「按**预期 id 清单**补齐」**按清单构造报告** ⇒ 补齐后 `$results` 恒为「一 id 一条」
  ⇒ 放在补齐**之后**的互异性检查**永远不可能触发** ⇒ 同一场景两份分片时被**静默取首个**
  （实测：重复分片判定 `pass` 时第 36 轮末旧脚本 **exit 1**、第 37 轮版 **exit 0** 且
  `acceptance_pass_rate` 由 **0.625** 静默抬高到 **0.75** —— BACKLOG **B-76**）。
  ⇒ 修复：互异性检查移到**原始分片集合**（补齐之前）＋ 三执行器统一为「**告警（id ＋ 份数 ＋
  文件名）＋ 门禁红**」（**9 组**验证全红：`M_DUP_FIX_OK` / `M_DUP_ATTRIB_OK`）。
  **B-33**（CI 产物上传从未生效）由真实 CI run `51915459773` 闭合（artifact
  `uai-cli-linux-x86_64` **1 459 347 B** 确实上传）⇒ **关闭**。
  本轮**无 Rust 代码变更**（测试仍 **431** 条、CLI 仍 **10** 个子命令、CI 仍 **9** 个 job）、
  BACKLOG 75 → **76** 件（**B-33 / B-76 关闭**）；⚠️ 本轮另有 **2 处自造缺陷**（成对排序缺失
  导致重复分片**文件名归属错位**、文档补丁 helper 吃掉行尾换行导致 BACKLOG 两行被粘成一行
  —— 后者**被 BACKLOG 账单自检拦下**）—— **均同轮自纠**，详见审计 §7.39。

  **第 39 轮（2026-12-26 ~ 2026-12-27）**：**§12.7.5 `throughput` 度量的「已算未取」断链修复 ＋ KPI 契约校验器** ——
  `st_acceptance.rs` 算出并写出 `ST-AC-04-metrics.json`（注释明写「供聚合脚本取用」），但聚合器的
  分片扫描**必须**排除 `*-metrics.json`（否则被当第 9 个场景 ⇒ KPI 污染）⇒ 该指标**从未进入报告**
  ⇒ 现**按名**读取该度量文件（**不放宽**分片过滤）⇒ ST 报告新增 `throughput_assets_per_sec`
  （实测 **0.44284680751188754**；缺失记 `null` ＋ 告警，**不编造**）；新增
  `scripts/check_kpi_contract.ps1`（**零依赖**、跨平台）—— **由明细独立重算** KPI 并与报告汇总字段
  **逐项比对**，不一致即 exit 1，**内嵌于三个执行器**（CI `system-test` job 的 job 数 **9** ／
  步骤数 **3** 均不变 ⇒ 不产生空转门禁）；变异验证 **M-KPI-1**（`M_KPI_1_OK`）。
  §7.5 剩余 **4** 个度量（`kpi_values` / `memory_peak` / `degraded_mode_hit_rate` /
  `provider_failure_recovery_time`）**未实现** ⇒ 登记 **B-77**（**待决策**，不擅自实现）。
  本轮**无 Rust 代码变更**（测试仍 **431** 条、CLI 仍 **10** 个子命令、CI 仍 **9** 个 job）、
  BACKLOG 76 → **79** 件（**B-77 / B-78 / B-79 新增**；**B-78** ＝ `AGENTS.md` §1 的 workspace 版本字面量
  被第 38 轮升版漏改 ⇒ 本轮随升版修正，但文档里的版本字面量**无机械守卫**）；详见审计 §7.40。

### Workspace 结构（4 个成员 crate）

| crate | 角色 |
|---|---|
| `uai-core` | 核心领域逻辑（mesh / skeleton / joint / evidence / pipeline / topology 等模块） |
| `uai-cli` | 命令行入口（`[[bin]] name = "uai-cli"`，`src/main.rs`） |
| `uai-mock-providers` | LLM / Physics / Vector / Graph 四类外部依赖的可配置 Mock 实现 |
| `uai-tests` | 集成测试 crate ＋ **ST 验收执行器**（`tests/st_acceptance.rs`）＋ **ST 业务场景执行器**（`tests/st_business_scenarios.rs`） |

根 `Cargo.toml` 通过 `[workspace.package]` 统一 `version = "0.3.13"` / `edition = "2021"` / `rust-version = "1.98"`；
4 个子 crate 均以 `xxx.workspace = true` + `[lints] workspace = true` 继承，因此**根配置改一次即全 workspace 生效**。

⚠️ **唯一的例外 —— 成员间 path 依赖的 `version` 是硬编码字面量，不随 `[workspace.package]` 继承**：
`uai-cli` → `uai-core`、`uai-mock-providers` → `uai-core`、`uai-tests` → `uai-core` / `uai-mock-providers`
（共 4 处）。**升 workspace 版本时必须同步这 4 处**，否则 `cargo` 解析阶段直接失败
（实测：workspace `0.2.0` ＋ 依赖仍写 `0.1.0` ⇒ `failed to select a version for the requirement
`uai-core = "^0.1.0"`` / `candidate versions found which didn't match: 0.2.0`）。

⚠️ **2026-12-25 第 37 轮更正（HEAD 对照，不改写上句）**：上句「否则 `cargo` 解析阶段直接失败」
**只在依赖字面量与 workspace 版本落在不同 caret 区间时成立**。因 path 依赖的 `version` 是
**caret 需求**（`^0.3.8` ＝ `>=0.3.8, <0.4.0`），只要新版本**仍在同一区间内**
（如 `0.3.8` → `0.3.10`），**cargo 解析成功、`Cargo.lock` 不变 ⇒ 漏改是「静默」的**。
实测：v0.3.9 的升版提交 `82d8d06` 漏改了 `uai-tests/Cargo.toml` 的 `uai-mock-providers` 一行
（对照：0.3.8 的升版提交 `5f5d04f` 两行都改了）⇒ cargo 全程**无任何报错**。
⇒ 只能靠 `scripts/check_version_sync.ps1` **机械化**兜住（CI `lint` job 第 4 步 ＋ 本地第 9 道
门禁），详见审计 §7.38。
同步后 `Cargo.lock` 中 4 个成员条目会随之联动（**第三方依赖不动** ——
2026-12-23 第 29 轮实测 `cargo update --workspace --offline` 输出
`Locking 4 packages` ＋ `53 unchanged dependencies`）。

---

## 2. 构建与验证命令（本机最容易踩坑的一节）

### 2.1 先做这三件事，否则 cargo 根本跑不起来

```powershell
# ① cargo 不在 PATH 上 —— 但**直接调 toolchain 目录里的 cargo.exe 会绕过
#    rust-toolchain.toml 的 1.98 pin**（proxy 才按 pin 解析版本）。
#    优先用 **rustup proxy**（本机 CARGO_HOME=E:\DevCache\cargo）：
$env:PATH="E:\DevCache\cargo\bin;$env:PATH"        # ← rustup proxy（按 rust-toolchain.toml 解析 1.98.0）
#    实测：`E:\DevCache\cargo\bin\cargo.exe --version` ⇒ cargo 1.98.0
#
#    若确需直接用 toolchain 目录里的二进制（绕过 proxy ⇒ 绕过版本 pin）：
$env:PATH="E:\DevCache\rustup\toolchains\1.98-x86_64-pc-windows-msvc\bin;$env:PATH"

# ② 全局 CARGO_TARGET_DIR 指向共享的 E:\DevCache\cargo\target
#    多 agent 并行时必须覆盖为 lane 私有目录，否则抢同一把锁
$env:CARGO_TARGET_DIR="E:\DevCache\cargo\target-l1"   # 按自己的 lane 改后缀

Set-Location <你的 worktree>    # 严禁在 D:\Rigin 主 checkout 上跑
```

> **本机路径实测（2026-12-23 第 30 轮）**：`CARGO_HOME=E:\DevCache\cargo`、
> `RUSTUP_HOME=E:\DevCache\rustup`（工具链在 `E:\DevCache\rustup\toolchains\`），
> `1.98-x86_64-pc-windows-msvc` 与 `1.98.0-x86_64-pc-windows-msvc` **两个目录都在**。
> `C:\Users\leo19\.rustup\toolchains\` 下**只有** `stable-x86_64-pc-windows-msvc`
> —— 本节早前记载的 `C:\Users\leo19\.rustup\toolchains\1.98-x86_64-pc-windows-msvc\bin`
> 在本机**已不存在**（2026-12-23 实测 `Test-Path` = `False`）。
> `scripts/run_ci_gates.ps1` / `run_st_acceptance.ps1` 的 cargo 回退链已按此校正
> （优先 proxy；**不再**回退到 toolchain 目录里的 cargo.exe —— 那会绕过 1.98 pin）。

### 2.2 为什么所有 cargo 命令必须加 `-j 1`

本机 31.8GB 内存。实测空闲余量多次低于 6GB —— 编写本文件时仅剩 **2.47GB**（2026-10-02 实测）。
默认并行度下 `rustc` 会崩成 `0xc0000409 STATUS_STACK_BUFFER_OVERRUN` —— 且**连 `unicode-ident` 这种平凡 crate 都会挂**，
报错信息完全不指向真正原因，极易误判为代码问题。**这不是理论风险，是已实证现象。**

`cargo fmt` 不接受 `-j`（rustfmt 无此参数），`cargo fmt` 本身不并行编译，无需加。

### 2.3 四条基线验证命令（改动后必跑，与 CI 对齐）

```powershell
cargo fmt --all -- --check                              # 期望 exit=0
cargo build --workspace -j 1                            # 期望 exit=0
cargo clippy --workspace --all-targets -j 1             # 期望 exit=0 / 0 warn
cargo doc --workspace --no-deps -j 1                    # 期望 exit=0
```

CI 全局设置了 `RUSTFLAGS: "-D warnings"`，本地复核时建议同样带上以复现 CI 门禁：

```powershell
$env:RUSTFLAGS="-D warnings"
```

**ST 验收执行器**（CI `system-test` job 的本地等价物，产出 `reports/st/`）：

```powershell
pwsh -NoProfile -File scripts/run_st_acceptance.ps1 -RepoRoot . -TargetDir <lane 私有 target>
```

⚠️ 该脚本**先** `cargo build -p uai-cli` —— `cargo test -p uai-tests --test st_acceptance`
**不会**构建另一个包的二进制，而 `ST-AC-05` 要**真的调用** `uai-cli corrections`。
`-Jobs` 控制编译并行度（CI 传 `0` ＝ 用满核；本机须 `-Jobs 1`）。

**ST 业务场景执行器**（`UC-01~09`，第 35 轮新增，产出 `reports/st-uc/`）：

```powershell
pwsh -NoProfile -File scripts/run_st_uc_scenarios.ps1 -RepoRoot . -TargetDir <lane 私有 target>
```

⚠️ 与上者**同样**先 `cargo build -p uai-cli` —— `UC-01` / `UC-05` / `UC-09` 走**产品 CLI**
路径（`rig` / `correct` / `corrections` / `batch-submit`）。
⚠️ **与 `AC-01~08` 是两个不同集合** ⇒ **两个报告目录**（`reports/st/` 与 `reports/st-uc/`）、
**两个 KPI**（`acceptance_pass_rate` 与 `scenario_pass_rate`）⇒ **互不污染**。

**PoC 退出准则执行器**（`UAI-POC-EXIT-001~008`，第 36 轮新增，产出 `reports/exit/`）：

```powershell
pwsh -NoProfile -File scripts/run_exit_criteria.ps1 -RepoRoot . -TargetDir <lane 私有 target>
```

⚠️ 走**进程内**路径（不调产品 CLI）⇒ **无需**先 `cargo build -p uai-cli`（与上两者不同）。
⚠️ 判定三态：`pass` ＝ 机器可判定期望全成立且无人工残留；`partial` ＝ 成立但含人工/评审残留；
`fail` ＝ 不成立 ⇒ `partial` **不计入** `exit_criteria_pass_rate`。脚本对**缺失分片**补 `fail`
（用例 panic 前未写分片）⇒ 报告恒为 8 条。


改动前后建议先确认内存余量（并行崩机的唯一可靠预警）：

```powershell
(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB   # GB
```

### 2.4 文档重新生成

`docs/` 下的拆分文件由脚本幂等生成，改动原文后重跑即可，**不要手工编辑拆分产物**：

```bash
python scripts/split_docs.py        # 重新按 ## 拆分
python scripts/generate_index.py    # 重新生成各目录 README 索引
```

⚠️ **本机无 Python**（2026-12-23 实测：`python` / `py` / `python3` / `pypy3` 均 NOT FOUND）⇒
`scripts/` 下 **15 个 `.py` 全部不可复跑** ⇒ **文档产物链的再生成**必须走 **PowerShell** 工具
（**第 31 轮已补齐两个**：`scripts/split_docs.ps1` ＝ 拆分器、`scripts/generate_index.ps1` ＝ 目录索引生成器；
两者都**从 `.py` 当文本解析** `SOURCES` 数据表、**不执行** Python ⇒ 数据表不双写。
**第 32 轮再补齐两个**：`scripts/gen_edge_case_fixtures.ps1` ＝ 边缘用例夹具生成器（**零新依赖**，
等价性以 Git blob OID **8/8 逐字节一致**背书）、`scripts/refresh_folder_readmes.ps1` ＝ 目录 README
漂移**检测器**（**默认不写盘**，`-Force` 才覆盖 —— 其模板已陈旧，见 BACKLOG **B-63**））。
**不依赖 Python** 的脚本（PowerShell）：
`scripts/split_docs.ps1`（`docs/` 拆分：按 §N 一节一文件；`-Check` 只校验漂移不落盘）、
`scripts/generate_index.ps1`（各目录 `README.md` 索引；`-Check` 同上）、
`scripts/gen_edge_case_fixtures.ps1`（`tests/fixtures/edge_cases/` 的 **8** 份 `.obj` 夹具生成器；
`-Check` 只校验漂移不落盘 ⇒ CI `fixture-drift` job）、
`scripts/refresh_folder_readmes.ps1`（目录 README 漂移检测器；**只报差异、不写盘**）、
`scripts/run_ci_gates.ps1`（**9** 道 CI 门禁；第 36 轮起 ＋ EXIT-007 的 2 道模块隔离门禁；
**第 37 轮起 ＋ 版本同步门禁**）、
`scripts/run_st_acceptance.ps1`（ST 验收执行器 ＋ 报告聚合）、
`scripts/run_st_uc_scenarios.ps1`（ST **业务场景**执行器 `UC-01~09` ＋ `reports/st-uc/` 报告聚合；第 35 轮新增），
`scripts/run_exit_criteria.ps1`（**PoC 退出准则**执行器 `EXIT-001~008` ＋ `reports/exit/` 报告聚合；第 36 轮新增），
`scripts/check_version_sync.ps1`（**版本同步**校验器：根 `[workspace.package] version` vs 各成员
`Cargo.toml` 里**带 `path` 的**依赖 `version` 字面量，逐一比对，不一致即**逐条打印并 exit 1**；
**零依赖**、跨平台；第 37 轮新增 —— 因 caret 需求会让不一致**静默通过** cargo 解析，见 §1 的更正注记），
`scripts/check_kpi_contract.ps1`（**KPI 契约**校验器：**由明细数组独立重算** KPI —— `passed` 只计 `pass`、分母 = 明细条数、`closure_rate` = pass 且人工残留为空 —— 再与报告的**汇总字段逐项比对**，不一致即**逐条打印并 exit 1**；另检明细 id 互异 / 非空、判定值合法、ST 吞吐与 `ST-AC-04-metrics.json` **逐值相等**（度量文件缺失时必须为 `null`，**不得编造**）；
**零依赖**、跨平台；第 39 轮新增 —— **内嵌于三个执行器**（写完报告后 `&` 调用）⇒ CI **不加 step**、不产生空转门禁，见审计 §7.40.4），
⚠️ **三个执行器的 `-Jobs` 语义**：`-Jobs <= 0` ＝ **不传** cargo 的 `-j`（用满核）——
**cargo 拒绝 `-j 0`**（报 `error: jobs may not be 0`，exit 101）；
CI 传的就是 `-Jobs 0` ⇒ 脚本里**不得**把 `$Jobs` 原样拼进 `-j`（第 36 轮踩坑，见审计 §7.37.12）。
⚠️ **三个执行器的报告目录**：脚本**必须**把 `$RepoRoot` 绝对化（`Resolve-Path`）——
`cargo test` 把测试进程的 CWD 设为**包根**（`uai-tests/`），聚合脚本的 CWD 是**仓库根**；
若报告目录是**相对**路径，分片会落进 `uai-tests/reports/...` 而聚合在仓库根**找不到**
（第 36 轮踩坑，见审计 §7.37.16）⇒ Rust 侧对相对路径**按仓库根解释**。
⚠️ **三个执行器在运行前清旧分片** —— 否则本轮没写出分片时会读到**上一轮**的分片 ⇒ **假绿**
（第 36 轮踩坑，见审计 §7.37.17）。
⚠️ **三个执行器按预期 id 清单补齐缺失分片为 `fail`** —— 否则「**0 条场景**」会让
`$failed` = 0 ⇒ `if ($failed -gt 0)` **不触发** ⇒ **空报告也 exit 0**
（第 37 轮踩坑，见审计 §7.38）⇒ 报告条数**恒为** 8 / 7 / 8。
⚠️ **三个执行器对预期 id 清单外的分片「告警后跳过」** —— 补齐逻辑按清单构造报告 ⇒ 清单外的
分片**不会**进入报告 ⇒ 必须**显式告警**，否则会被**静默丢弃**（第 37 轮补入，与
`run_exit_criteria.ps1` 的「跳过未知准则分片」**同构**）。
⚠️ **三个执行器对重复分片「告警 ＋ 门禁红」（第 38 轮统一口径）** —— 分片是「一条场景 / 一条
准则一份」的**事实来源**；出现两份 ⇒ 要么是**残留**、要么是**写分片的代码有 bug**
⇒ 聚合器**不得静默择一**（那会让 KPI 取决于**文件名排序**）。⇒ 互异性检查必须做在
**原始分片集合**上（**补齐之前**），否则「按清单补齐」会让检查**永远不可能触发**
（第 37 轮踩坑，见审计 §7.39）。⚠️ **排序必须成对**（记录 ＋ 来源文件名**同时**排）
—— 只排记录会让**报出的文件名指错**（第 38 轮自审发现）。
⚠️ **三个执行器在写完报告后调用 `scripts/check_kpi_contract.ps1`（第 39 轮）** —— 报告的**汇总字段**与**明细数组**
一旦脱钩，KPI 就是自说自话（与 BACKLOG 账单自检要防的是**同一类失败模式**）⇒ 校验器**独立实现**
（重新读盘、**只从明细数组**重算）⇒ 不一致即 **exit 1**。**刻意不加 CI step**（`system-test` job 仍 3 步骤）——
另立门禁在干净工作树上没有报告可校验、只能「跳过」，那正是本仓反复登记的**空转门禁**失败模式。
`scripts/gen_counterexample_fixtures.ps1`（反例夹具确定性生成）、
`scripts/validate_atlas_architecture.ps1`（图集模型独立校验器）、
`scripts/cargo-safe.ps1`。**新写自动化脚本一律用 PowerShell 或 Rust**。

⚠️ **拆分产物不可手工编辑** —— 但**可以**在**源文档**里改，然后重跑 `split_docs.ps1` 重新生成。
⚠️ **两处已知的「内容只存在于产物」陷阱**（第 31 轮实证）：
① `docs/02-basic-design/17-traceability-matrix.md` 的 §17.1 实现状态矩阵 —— **已于第 31 轮归位到
源文档 `UAI-Basic-Design.md` §17**，今后**改源**不再改产物；
② `docs/06-mock-testing/README.md` 的「⚠️ 实现状态提示」块 —— 属**生成模板之外**的工补记，
`generate_index.ps1` 的「自由区保留」规则会原样保留它。
⚠️ **6 份源文档的 `## 0.` 顶级标题各重复 2 次** ⇒ 同名拆分产物被**后者覆盖**
（工具会打印 `[dup] 同名目标被覆盖` 告警）—— 见 BACKLOG **B-62**。
第 33 轮已把**无冲突**的内容（`### 0.4 用語集位置` 等）从第一段**移动**到第二段并重生成产物
（6 份产物的「用語集位置」命中 **0 → 1/1/1/1/1/1**）；⚠ **首版迁移脚本在 04 / 05 / 06 上
「只插不删」⇒ 源文档一度出现重复段落，且误删了第一块的块尾 `---`** ⇒ **同轮已自纠**
（逐字比对后删除重复副本 ＋ 补回分隔线 ＋ 归一空行；审计 §7.34.8）；
但第一段的**旧表**与第二段的**新表冲突**
（旧「承認体系」表 / 旧「参照文档一覧」表的版本号与行集合不同）⇒ **属口径裁定，未处置**。
⚠️ 剩余 **11** 个 `.py` 仍不可复跑 —— 其中 **6** 个**一次性脚本**（`fix_doc_references` /
`fix_mesh_parse` / `ipa_standardize_existing` / `ipa_standards` / `reorganize_docs` /
`update_split_scripts`）的产物**已入库**、**不再需要复跑**，第 33 轮起**标注为历史归档**；
**5** 个仍需处置（4 份测试设计书/技术选型书生成器 ＋ `gen_atlas_architecture.py`）—— 见 BACKLOG **B-61**。
第 34 轮对 B-61 ① 的**前提**做了取证（审计 §7.35）：4 个「产物型生成器」的 `OUTPUT` 全部指向
**仓库重组前的扁平布局** `D:\Rigin\docs\*.md`（旧路径下的 4 个文件**均已不存在**）
⇒ 即便本机装了 Python，也**只会在 `docs/` 根写出影子文档**、**不更新入库产物**；
且这 4 个路径**不在** `split_docs.py` 的 `SOURCES` 表与 `generate_index.py` 的目录清单内
⇒ **三个漂移门禁（`split_docs.ps1 -Check` / `generate_index.ps1 -Check` / `refresh_folder_readmes.ps1`）
都覆盖不到 `docs/` 顶层的散落 `.md`** ⇒ 新立 BACKLOG **B-64**（影子文档 ＋ 门禁盲区）。
（`gen_atlas_architecture.py` 是 5 个中**唯一路径正确**的：`REPO` 相对脚本自身，
输出到按 **B-41** 不入库的 `models/` ⇒ **无影子风险**。）
⇒ **不预判**「这 4 份文档的唯一事实来源是生成器还是入库文档」；两个可执行选项见审计 §7.35.6。
目录 README 生成器的模板已陈旧（12/12 漂移）⇒ 见 **B-63**。

---

## 3. 不可逾越的工程约束

来源：`RGS-SPEC-P0P1-FIX.md` §4「关键约束（永不变）」+ §2.5「不做（明确边界）」。

| # | 约束 | 说明 |
|---|---|---|
| 1 | **rust 1.98.0 锁版** | `rust-toolchain.toml` `channel = "1.98"`，根 `Cargo.toml` `rust-version = "1.98"`。**不升 2.0**；CI 三个 job 的 `dtolnay/rust-toolchain` 必须与之一致 |
| 2 | **不引入新外部依赖** | 除非 Ulysses 显式授权。workspace 依赖 pin 是 V1+ 才开的维持候选，PoC 阶段一律不加 |
| 3 | **不改 `Cargo.lock`** | 除非 Ulysses 显式授权 |
| 4 | **`unsafe_code = "forbid"`** | 根 `[workspace.lints.rust]`，全 workspace 生效，无法局部放宽 |
| 5 | **不触碰 `_archive/rgs_spec_p0p1_fix.py`** | 硬约束。文件已定位在 `D:\Rigin\_archive\rgs_spec_p0p1_fix.py`（8355 bytes），被 `.gitignore` 的 `/_archive/` 隔离 —— **不主动操作、不清理、不纳入 commit** |
| 6 | **不清理 `.bak`** | `.gitignore` 已隔离 `*.bak`；仅作记录，不主动删 |
| 7 | lint 预算 | `[workspace.lints]` 另有 `unused_must_use = "deny"`、`missing_docs = "warn"`、clippy `all` + `pedantic` 为 `warn`（`module_name_repetitions` / `must_use_candidate` / `missing_errors_doc` / `missing_panics_doc` 已 allow）。CI 侧 `-D warnings` 会把 warn 升级为 error |

**文件所有权纪律**：多 agent 并行时，只写自己 lane 名下被分配的文件。改动前先 `git status` 确认干净，
commit 前确认 `git diff --stat` 里没有越界文件（`*.rs` / `docs/**` / `Cargo.toml` 等若不在授权范围，一律不碰）。

---

## 4. 本仓的文档文化（写任何文档前先读）

本仓是重治理的 RGS / IPA 规范项目。以下三条是硬约束原文，不是风格建议：

1. **「已实现」必须有 git log 实证。** 任何"已完成 / 已闭环"的表述，都要能指到具体 commit SHA 或一条可复跑的命令及其 exit code。指不出来就标 ⏳。
2. **禁回溯叙事。** 不写"per X 历史形态""原本是""以前如何如何"这类没有 git 证据支撑的追溯性叙述。要讲历史就去跑 `git log`，然后引用 commit。
3. **缺标比错标更安全。** 未确认的事项标 ⏳（待确认），**不要编**。宁可留一个显式缺口，也不要写一个看似完整的错误结论 —— `RGS-SPEC-P0P1-FIX.md` §5 就是按这个原则维护的已知缺口清单（per 守门 #1）。

推论：**agent 的输出里，"应该没问题 / 大概可以"这类措辞等于不合格**，必须换成真实 exit code 或真实报错原文。

### 文档格式约定

- 每份正式文档含 §0 文档管理信息（改订履历 / 承認体系 / 参照文档 / 用語集位置 / 适用范围）、§1 目的 / §2 对象范围 / §3 用语定义 / §4 前提与制约、追踪矩阵、末尾自评 + IPA 合规补充。
- 保留原 §N 编号以维持跨文档交叉引用；新增 IPA 必要小节以「补充」形式追加在文末，**不破坏既有 §N 引用链**。
- 文档状态用 ✅ / 🟡 / ⏳ 三态；签字栏未签就留 ⏳，**不要代签**。
- 拆分文件头部有「来源文档 / 上一节 / 下一节」导航，可串联阅读。

---

## 5. 分支与集成策略

| 分支 | 角色 |
|---|---|
| `dev` | **集成分支** —— 多 lane 产物的集成目标 |
| `main` | **发布分支** |

- **one lane = one branch + one worktree。** 每个 agent 一个独立 worktree（如 `...\l1-ci-gov`）+ 独立分支（如 `agent/l1-ci-gov`），
  各自使用私有 `CARGO_TARGET_DIR`，避免共享 target 目录抢锁。
- 跨 agent 并行改同一仓时，**不要 `git push` / `git merge` / `git rebase` 到别人的分支**；
  提交只落在自己的 lane 分支上，由集成方统一合入 `dev`。
- **严禁在 `D:\Rigin` 主 checkout 或他人 worktree 上读写 / 跑构建**。所有 git 命令用 `git -C <自己的 worktree> ...`。

### CI 现状

`.github/workflows/ci.yml`，**9 个 job**（`lint` / `test` / `system-test` / `docs` / **`docs-drift`** / `msrv` / `windows` / `build` / **`fixture-drift`**），
全部使用 `dtolnay/rust-toolchain@1.98.0`，全局 `RUSTFLAGS: "-D warnings"`：

| job | 职责 | 命令 |
|---|---|---|
| `lint` | 静态质量门禁 | `cargo fmt --all -- --check`、`cargo clippy --all-targets --all-features -- -D warnings`、**版本同步**（`pwsh -File scripts/check_version_sync.ps1` —— 第 37 轮新增，见 §1 的 caret 更正注记） |
| `test` | 测试 ＋ **EXIT-007 模块隔离**（Geometry/Topology 单元测试单独运行） | `cargo test --all-features --no-fail-fast`、`cargo test --doc`、`cargo test -p uai-core --lib topology`、`cargo test -p uai-core --lib evidence::` |
| `system-test` | **ST fast（`AC-01~08`）** ＋ `reports/st/` artifact ＋ **ST 业务场景（`UC-01~09`）** ＋ `reports/st-uc/` artifact ＋ **PoC 退出准则（`EXIT-001~008`）** ＋ `reports/exit/` artifact | `pwsh -File scripts/run_st_acceptance.ps1 -RepoRoot . -TargetDir "${{ github.workspace }}/target" -Jobs 0` ＋ `pwsh -File scripts/run_st_uc_scenarios.ps1 …` ＋ `pwsh -File scripts/run_exit_criteria.ps1 …` ＋ 3 × `actions/upload-artifact@v4`（`if-no-files-found: error`） |
| `docs` | 文档构建（**已收紧** `RUSTDOCFLAGS: -D warnings`，断链已修） | `cargo doc --no-deps --workspace` |
| **`docs-drift`** | **文档产物漂移门禁**（第 31 轮新增）：拆分产物与目录索引必须与源**逐字节一致** | `pwsh -File scripts/split_docs.ps1 -Check`、`pwsh -File scripts/generate_index.ps1 -Check` |
| `msrv` | MSRV 实证 | `rustup toolchain install 1.98.0` ＋ `cargo +1.98.0 build --workspace` |
| `windows` | Windows 构建 ＋ 测试 | `cargo build --workspace`、`cargo test --workspace --no-fail-fast`、`cargo test --doc` |
| `build` | 发布构建 ＋ 产物上传 | `cargo build --release --workspace` → upload `target/release/uai-cli`（Linux，`if-no-files-found: error`）；Windows 产物由 `windows` / `release.yml` 覆盖 |
| **`fixture-drift`** | **夹具漂移门禁**（第 32 轮新增）：`tests/fixtures/edge_cases/` 的 8 份 `.obj` 必须与生成器**逐字节一致** | `pwsh -File scripts/gen_edge_case_fixtures.ps1 -Check`（**跑在 `windows-latest`**） |

⚠️ `system-test` 与 `test` **存在重复执行**（`cargo test --all-features` 已含 `st_acceptance` 的 8 条用例
与 `st_business_scenarios` 的 7 条用例）。
保留重复的理由：`system-test` 额外产出 `reports/st/` 与 `reports/st-uc/` 两个 artifact，且 ST 失败时 **job 名直接指向 ST**。
（消除重复属 CI 结构变更，**须**与 `UAI-ST-001` §13 的门禁口径一并裁定。）

⚠️ `docs-drift` **跨平台可用的前提**（第 31 轮实测后补正，勿回退）：
① 脚本内的路径一律用**正斜杠**拼接 —— 若把 `/` 换成 `\`，Linux 上会「源文档不存在 ⇒
静默跳过 ⇒ 假绿」；② 换行用 `[Environment]::NewLine]`（Linux ⇒ LF，与入库 blob 一致）；
③ 目录索引的「大小」列必须按 **LF 归一后的字节数**计（否则 Windows CRLF 工作树与
Linux LF 检出给出两个数 ⇒ 误报漂移）。

⚠️ `fixture-drift` **刻意挂在 `windows-latest`**（第 32 轮）：夹具几何含 `sin`/`cos`/`sqrt`，
Python 的 `math.*` 与 .NET 的 `System.Math.*` 在**同一平台**上调用同一套 libm ⇒ 结果逐位相同；
**跨平台**理论上可能差最后 1 ULP，而入库夹具是 **Windows 上生成**的版本 ⇒ 校验必须在同平台上做。
（本机无 Linux 环境 ⇒ 跨平台行为**未能实测**，登记为 **⏳**。）

触发分支：`push` 与 `pull_request` 均覆盖 `main` + `dev`；`concurrency` 组只在 PR 上取消过期 run
（`main` / `dev` 的 push run 一律跑完，不误伤发布前验证）。

另有 **`.github/workflows/release.yml`**：`v*` tag 触发 —— 全量门禁（fmt / clippy / test / doc ＋
`cargo doc --no-deps --workspace`）＋ `cargo publish --dry-run -p uai-core` ＋ 三平台 release 构建
＋ artifact 上传。**不做真正的 `cargo publish`**：需 registry token 与人工确认，由 maintainer 本地执行。
crates.io 发布须分两轮（`uai-core` 先于其余 crate 存在）。

---

## 6. 文档地图（`docs/`，15 个子目录，不含 `10-*`）

`docs/` 实测共 **15 个子目录 / 272 份 md**（2026-12-23 第 29 轮实测）。各目录一句话职责，找东西从这里进：

| 目录 | 管什么 |
|---|---|
| `00-project-mgmt/` | 横切管理：工作流总览、风险登记册、品质管理计划、变更日志、文档总目录、变更与课题管理、状态/会议/复盘模板 |
| `01-requirements/` | 需求定义书（目标 G1–G8、非目标、术语、约束、验收标准） |
| `02-basic-design/` | 基本设计书 + 技术选型书（10 技术组 / ADR-001~006）+ 架构决策记录 |
| `03-detailed-design/` | 详细设计书 + 6 份子阶段文档 + 数据字典 + 错误码目录 |
| `04-poc-plan/` | PoC 最小闭环开发计划（WBS / 里程碑 / 退出准则）、编码规范、CI/CD 规格、实施前 QA 清单 |
| `05-deployment/` | 部署方案书 + 运用操作手册（V1+ 骨架） |
| `06-mock-testing/` | Mock 测试项目设计书（验证最小闭环所需的 Mock Provider 与测试资产） |
| `07-ut-test-design/` | 单元测试设计书（模块内部函数/结构体，UAI-UT-CASE 系列） |
| `08-it-test-design/` | 集成测试设计书（模块间集成点 / Provider 切换 / 错误传播） |
| `09-st-test-design/` | 系统测试设计书（端到端业务场景 / 验收 / 性能安全兼容） |
| `11-migration/` | 迁移计划（V1+ 骨架） |
| `12-maintenance/` | 维护计划（V1+ 骨架） |
| `13-gemarc-5d-atlas-v9.0/` | 图集 v9（**已被 v10 取代**；其 15 份文件无文档 ID ⇒ 不纳入 ID 级版本治理，见 BACKLOG B-35） |
| `14-gemarc-5d-atlas-v10.0/` | 图集 v10 —— **对抗式审计**（`ADVERSARIAL_AUDIT.md`，§7.1~§7.30 逐轮实证）、**未决项台账**（`BACKLOG.md`）、**来源台账**（`00-source/Source-and-Revision-Ledger.md`） |

入口文件：
- [`README.md`](README.md) —— 文档总表 + 推荐阅读顺序（需求 → 基本设计 → 技术选型 → 详细设计 → PoC 配套 → 测试设计）
- [`docs/00-project-mgmt/UAI-Documents-Inventory.md`](docs/00-project-mgmt/UAI-Documents-Inventory.md) —— 文档元数据索引
- [`docs/00-project-mgmt/UAI-Project-Workflow.md`](docs/00-project-mgmt/UAI-Project-Workflow.md) —— 150 子阶段 + 阶段门禁，回答"现在在哪、下一步做什么"
- 各目录 `README.md` —— 该阶段文档清单 + IPA 阶段映射

**代码里的文档引用**：doc comment 存在指向仓库 md 的相对链接（如 `uai-core/src/skeleton.rs`
引用 `../../docs/03-detailed-design/UAI-Data-Dictionary.md`），因此 `cargo doc` 是有效门禁，
改文档路径时须同步检查引用它的 `*.rs`。

---

## 7. 提交规范

- commit message 遵循本仓既有风格：`type(scope): 中文描述`，例如
  `ci(rigin): 工具链对齐 1.98 + 修 ubuntu 产物路径`、`docs(rigin): 新增根 AGENTS.md 入口`。
- **type 实证**：本仓 git 历史目前只出现过 `docs` 与 `chore` 两类。`ci` / `fix` / `feat` 属通用约定但**尚无本仓先例**，
  首次使用时在 message 里写清变更内容即可。
- **默认不 push、不 merge 到集成分支**；提交留在自己的 lane 分支，由集成方合入 `dev`。
- commit 前自检：`git diff --stat` 无越界文件、无 `_archive/`、无构建产物、无临时 log。
