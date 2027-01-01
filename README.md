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

### ✅ 已经能用的（基准 `5349b38`，2026-12-23）

| 能力 | 说明 | 验证方式 |
|---|---|---|
| OBJ 解析（三角面 ＋ n-gon 扇心展开） | 解析 Wavefront OBJ；n 边形按扇心展开为 `n - 2` 个三角形 | `cargo run -p uai-cli -- parse tests/fixtures/quad_face.obj`（`uai-core/src/mesh.rs:19`） |
| 几何计算 | 顶点/三角形计数、AABB（体积/中心/半边长/包含判定） | 同上命令输出 AABB（`uai-core/src/mesh.rs:300`） |
| 网格校验 ＋ 退化面过滤 | 检出退化三角面、重复顶点，返回结构化警告并可剔除 | `UAI-UT-CASE-205` ＋ `tests/fixtures/degenerate.obj` |
| 统一错误契约 | `UaiError` **27 个变体** / 8 个 `ErrorCategory` | `uai-core/src/error.rs:51` |
| 主自动绑定流水线 | 建图 → 曲率 → 瓶颈 → 分区 → 检索 → 假设 → DSL 编译 → 骨架导出 → 物理验证 → 置信度，**十段端到端实装** | `uai-core/src/pipeline.rs` ＋ `st_ac08_mvp_pipeline_runs_end_to_end_with_all_stages`（阶段 1~10 全记录） |
| 拓扑特征引擎 | 连通分支检测 / 瓶颈检测 / 区域划分 / 证据聚合 | `uai-core/src/topology_features.rs`（29 个 pub 项）＋ CASE-021~030 |
| Rig 编译链 | 四段式编译 ＋ skin weight ＋ 约束导出 ＋ 黄金快照**逐字节**比对 | `uai-core/src/rig_compiler.rs`（47 个 pub 项）＋ CASE-071~080 |
| 关节性联合证据 | 折角（相邻面法向最大夹角）＋ 局部 2-环 PCA 轴；置信度＝瓶颈证据 × 关节性证据 | `uai-core/src/joint.rs` ＋ `test_exit_002_joint_confidence_far_below_real_joint`（FIX-005 铰接双段反例，置信度差 **0.78 > 0.3**） |
| Provider 端口 ＋ **仅配置切换**装配 | 4 端口（LLM/Physics/Vector/Graph）＋ `ProviderProfile` / `ProviderRegistry` / `PipelineProviders::from_profile`；换后端后**整条流水线产物逐字段相等** | `uai-core/src/providers/` ＋ `it_exit_008_pipeline_output_is_identical_under_full_backend_swap` |
| Mock Provider 4 件 ＋ YAML 场景预置 | LLM / Physics / Vector / Graph 各一实现 ＋ 场景级预置 | `uai-mock-providers/src/`（6 模块）＋ `contract_c1_llm_normal_returns_preset_hypotheses_immediately` 等 7 条契约 |
| CLI **10 个子命令** | `parse` / `validate` / `rig` / `export` / `submit` / `status` / `result` / `correct` / `batch-submit` / **`corrections`**（列出人工修正记录，**零 Provider 依赖**，支持 `--kind` / `--accepted` / `--rejected` / `--target-id` / `--id` 五类过滤） | `uai-cli/src/main.rs` ＋ `uai-cli/tests/api_cli_integration.rs`（**26** 条） |
| FBX 导出 | 自写 ASCII FBX 7.4 写出器，**零新依赖**；两次导出逐字节一致 | `uai-core/src/fbx.rs` ＋ `test_export_fbx_payload_is_fbx_not_json_and_carries_joints` |
| 人工修正回写 ＋ 经验库 | `correct` 落盘 ＋ **CLI 可查询**（`corrections`）＋ 提交者脱敏 ＋ 规律挖掘数据结构 | `uai-core/src/experience.rs` ＋ `test_correct_unknown_hypothesis_is_rejected` ＋ `test_corrections_json_lists_records` |
| **ST 验收执行器 ＋ 独立 CI job** | `AC-01~08` 8 条场景可执行 ＋ 报告聚合（`acceptance_pass_rate` ＝ **0.625**）＋ CI `system-test` job 产出 `reports/st/` artifact | `uai-tests/tests/st_acceptance.rs` ＋ `scripts/run_st_acceptance.ps1` ＋ `.github/workflows/ci.yml` |
| **ST 业务场景执行器（`UC-01~09`）** | **7** 条业务场景用例可执行（UC-01 / 02 / 03 / 04 / 05 / 08 / 09）＋ 报告聚合（`scenario_pass_rate` ＝ **0.5714**）＋ CI `system-test` job 第二步产出 `reports/st-uc/` artifact；**与 `AC-01~08` 分属两个集合 ⇒ 两个报告目录、两个 KPI，互不污染** | `uai-tests/tests/st_business_scenarios.rs` ＋ `scripts/run_st_uc_scenarios.ps1` ＋ `.github/workflows/ci.yml`；审计 §7.36 |
| **文档产物可复现 ＋ CI 漂移门禁** | `docs/**` 拆分产物与目录索引**可重生成**（Python-free 工具，**逐字节**校验）＋ CI 第 **8** 个 job `docs-drift` 把「源改了忘重生成」变成红灯 | `scripts/split_docs.ps1` ＋ `scripts/generate_index.ps1` ＋ `.github/workflows/ci.yml`；审计 §7.32 |
| **夹具产物可复现 ＋ CI 漂移门禁** | `tests/fixtures/edge_cases/` 的 **8** 份 `.obj` 夹具**可重生成**（Python-free，**零新依赖**，确定性输出）＋ CI 第 **9** 个 job `fixture-drift` 把「夹具损坏 / 丢失」变成红灯 | `scripts/gen_edge_case_fixtures.ps1`（与**已入库 blob** 的 Git blob OID **8/8 逐字节一致**）＋ `.github/workflows/ci.yml`；审计 §7.33 |
| **PoC 退出准则门禁（`EXIT-001~008`）** | **8** 条退出准则用例可执行 ＋ 报告聚合（`exit_criteria_pass_rate` ＝ **0.5** ＋ `exit_criteria_closure_rate` ＝ **0.5**）＋ CI `system-test` job 第三步产出 `reports/exit/` artifact；**与 `AC-01~08` / `UC-01~09` 分属三个集合 ⇒ 三个报告目录、三个 KPI，互不污染** | `uai-tests/tests/exit_criteria.rs` ＋ `scripts/run_exit_criteria.ps1` ＋ `.github/workflows/ci.yml`；审计 §7.37 |
| PoC 退出准则 | `UAI-POC-EXIT-001~008`：**机器可判定部分 8 / 8 通过**（第 36 轮起由 `exit_criteria` 门禁**自动判定**）；其中 **4** 条含人工/评审残留（`EXIT-001` / `002` / `006` / `008`）⇒ **全闭合待 owner 签署** | 判定与逐条证据见审计 [`§7.25`~`§7.31`](docs/14-gemarc-5d-atlas-v10.0/ADVERSARIAL_AUDIT.md) ＋ [`§7.37`](docs/14-gemarc-5d-atlas-v10.0/ADVERSARIAL_AUDIT.md)；口径分列见 `docs/04-poc-plan/05-exit-criteria.md` §5.1 |

**当前测试规模**：**431 passed / 0 failed / 0 ignored**（含 1 条 doc-test；不含 doc-test 为 430）
—— 逐二进制：`uai-cli` 8 ／ `api_cli_integration` 26 ／ `cli_integration` 10 ／
`uai-core` 281 ／ `uai-mock-providers` 22 ／ `exit_002_counterexample` 3 ／
`integration_test` 29 ／ `mock_contract` 9 ／ `pipeline_integration` 11 ／
`provider_swap` 8 ／ **`st_acceptance` 8** ／ **`st_business_scenarios` 7** ／
**`exit_criteria` 8**。

### ❌ 还不存在的（文档已设计，代码未实装）

| 能力 | 现状 | 证据 |
|---|---|---|
| **真实 Provider 实现** | Local-GPT4All / Local-Rapier **不在依赖树内**（引入即新增外部依赖，须显式授权） | `AGENTS.md` §3 约束 2；BACKLOG **B-44** |
| **CLI 侧 Provider 配置入口** | `uai-cli` 按 `UAI-API-Reference:67` 只依赖 `uai-core` ⇒ 不装配任何 Provider ⇒ `rig` 走**规则驱动降级路径**（无物理端口 ⇒ `overall_pass = None`） | `uai-cli/src/main.rs:301`；BACKLOG **B-45** |
| **crates.io 发布** | 根 `LICENSE` 是 AGPL-3.0 而 `Cargo.toml` 声明 `MIT OR Apache-2.0`，**经 owner 裁定维持现状** ⇒ **0.3.1 ~ 0.3.13 均未发布到 crates.io** | BACKLOG **B-43** |
| **Experience Graph 自动写入** | `CorrectionRecord` 无结构化报告字段；`PatternGraph::mine*` **生产调用者为 0** ⇒ 失败案例只能从落盘 run 产物查询 | `uai-core/src/experience.rs`；BACKLOG **B-51** / **B-52** |
| **`AC-04` 主判据（真实通过率）** | Mock 物理**场景级**预置（`simulate` 丢弃全部输入）⇒ 通过率与资产无关；「正常通过场景 ≥ 70%」实测 **1/7 ≈ 14%** | `uai-mock-providers/src/physics.rs:44`；BACKLOG **B-50** |
| ~~**CLI 查询修正记录**~~ | **已闭合（`1836ae4`）** —— `uai-cli corrections` 子命令已落地（5 类过滤 ＋ JSON 三段式封装） | `uai-cli/src/main.rs`；BACKLOG **B-54**（已关闭） |
| **ST 独立 CI job ＋ 覆盖率** | **独立 job 与 UC 场景部分已闭合**（`system-test`：第一步 `AC-01~08` ⇒ `reports/st/`，第二步 `UC-01~09` 业务场景 ⇒ `reports/st-uc/`，**第三步 `EXIT-001~008` 退出准则 ⇒ `reports/exit/`**，各上传 artifact）；**覆盖率仍缺**（`cargo-tarpaulin` 未安装、CI 无覆盖率 job）；**UC-06 / UC-07 仍无用例**（前者须先闭合 **B-51** ④，后者规格标 `scenario-v1+` 待裁定） | BACKLOG **B-55**（部分关闭）／**B-65**；审计 §7.36 ＋ §7.37 |
| **CASE-121/122/123/124/128 的变异证据** | 5 条用例仍无变异证据（仅 CASE-126 有 M-API-1） | BACKLOG **B-32** ⑤ |

> **未决项台账**：本仓共 **70** 件未决项（其中 **36** 件待决策），逐条见
> [`BACKLOG.md`](docs/14-gemarc-5d-atlas-v10.0/BACKLOG.md)。
> **凡上表未列的能力，不得声称已实现** —— 判定只以本节、上述台账与
> [实现状态台账](docs/00-project-mgmt/UAI-Implementation-Status.md) 为准。

<details>
<summary><b>历史基线：原表（基准 <code>d31549e</code>，2026-10-02）—— 保留不删改</b></summary>

> 原表以基线 commit `d31549e` 为基准，**该基准下的描述已整体过时**
> （管线编排、拓扑/证据/关节模块当时为空壳，测试仅 64 项，CI 为 3 job 且门禁为红）。
> 此处按"不溯及改写"原则**原文保留**以供回溯，**引用现状请以上表为准**。

#### ✅ 已经能用的（基线 commit `d31549e`）

| 能力 | 说明 | 验证方式 |
|---|---|---|
| OBJ 解析 | 解析 Wavefront OBJ，**仅支持三角面** | `cargo run -p uai-cli -- parse tests/fixtures/cube.obj` |
| 几何计算 | 顶点/三角形计数、AABB（体积/中心/半边长/包含判定） | 同上命令输出 AABB |
| 网格校验 | 检出退化三角面、重复顶点，返回结构化警告 | `cargo run -p uai-cli -- validate tests/fixtures/degenerate.obj` |
| 退化面过滤 | `Mesh::filter_degenerate` 剔除退化面 | `UAI-UT-CASE-205` |
| 统一错误契约 | 8 个错误变体，`code()` / `category()` 可枚举 | `UAI-UT-CASE-208`~`-211` |
| 日志初始化 | `tracing` subscriber 初始化 | `observability::init()` |

#### ❌ 还不存在的（文档已设计，代码未实装）—— 基线时点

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

#### PoC 退出准则：未达成 —— 基线时点

`uai-core/src/lib.rs` 写明"AC-01（结构证据生成）通过即视为 PoC 阶段退出"。
`evidence.rs` 目前没有任何生产代码，**AC-01 未达成**。该退出准则描述的是目标，不是现状。

</details>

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

> ⚠️ **内存与并行度**：本机 31.8 GB 内存，实测空闲余量多次低于 6 GB。
> **所有编译类命令必须带 `-j 1`** —— 默认并行度下 `rustc` 会以
> `0xc0000409 STATUS_STACK_BUFFER_OVERRUN` 崩掉（连 `unicode-ident` 这种平凡 crate 都会挂，
> 报错完全不指向真正原因）。多 agent 并行时还须把 `CARGO_TARGET_DIR` 覆盖为 lane 私有目录。

### 常用命令

```bash
# 编译整个 workspace
cargo build --workspace -j 1

# 跑全部测试（431 条：uai-cli 44 ／ uai-core 281 ／ uai-mock-providers 22 ／ uai-tests 83 ＋ doc-test 1）
cargo test --workspace --all-features --no-fail-fast -j 1

# 只跑跨 crate 集成测试
cargo test -p uai-tests -j 1

# 门禁：CI 以 warnings-as-errors 运行 clippy 与 rustfmt
cargo clippy --workspace --all-targets --all-features -j 1 -- -D warnings
cargo fmt --all -- --check

# 本地 6 道 CI 门禁（对应 .github/workflows/ci.yml 的 9 个 job 中除 system-test /
# docs-drift / fixture-drift 外的 6 个；system-test 经 scripts/run_st_acceptance.ps1 单独跑，
# docs-drift 经 scripts/split_docs.ps1 + scripts/generate_index.ps1 单独跑，
# fixture-drift 经 scripts/gen_edge_case_fixtures.ps1 单独跑）
pwsh -File scripts/run_ci_gates.ps1 -RepoRoot . -TargetDir E:\DevCache\cargo\target-rigin-gates

# 文档产物漂移检查（拆分产物 / 目录索引必须与源逐字节一致）
pwsh -File scripts/split_docs.ps1 -Check
pwsh -File scripts/generate_index.ps1 -Check

# 夹具漂移检查（edge_cases 的 8 份 .obj 必须与生成器逐字节一致）
pwsh -File scripts/gen_edge_case_fixtures.ps1 -Check

# ST 验收执行器（AC-01~08，产出 reports/st/）
pwsh -File scripts/run_st_acceptance.ps1 -RepoRoot .
```

> **测试夹具路径约定**：`cargo test` 把测试进程的 CWD 设为**包根目录**（`uai-tests/`），
> 而夹具在 **workspace 根**的 `tests/fixtures/`。因此测试中用 `../tests/fixtures/<name>` 解析。
> 该约定由 `UAI-UT-CASE-203` 显式断言，不是假设。

> ⚠️ **`scripts/` 下的 Python 脚本在部分环境不可复跑**：`scripts/split_docs.py`、
> `generate_index.py`、`gen_*_design.py` 等 **15 个** `.py` 依赖 Python 解释器；
> 本机实测 `python` / `py` / `python3` **均 NOT FOUND** ⇒ 这些脚本**不可复跑**，
> `docs/` 的拆分产物**不可手工编辑**（须重生成）。其中 **4** 个已有 PowerShell 等价实现
> （`split_docs.ps1` / `generate_index.ps1` / `gen_edge_case_fixtures.ps1` /
> `refresh_folder_readmes.ps1`）⇒ 这四条产物链**在本机可复跑、可校验**；**其余 11 个**仍不可复跑。
> PowerShell 版本的脚本
> （`scripts/run_ci_gates.ps1` / `run_st_acceptance.ps1` / `gen_counterexample_fixtures.ps1` /
> `validate_atlas_architecture.ps1` / `cargo-safe.ps1`）**不依赖 Python**。

### CI 现状（9 job，门禁实测全绿）

`.github/workflows/ci.yml` 共 **9 个 job**，全部 `dtolnay/rust-toolchain@1.98.0`、
全局 `RUSTFLAGS: "-D warnings"`：

| job | 职责 |
|---|---|
| `lint` | `cargo fmt --all -- --check` ＋ `cargo clippy --all-targets --all-features -- -D warnings` |
| `test` | `cargo test --all-features --no-fail-fast` ＋ `cargo test --doc` |
| `system-test` | **ST fast（`AC-01~08`）** ＋ 产出 `reports/st/` artifact（`upload-artifact@v4`，`if-no-files-found: error`）；经 `scripts/run_st_acceptance.ps1` |
| `docs` | `cargo doc --no-deps --workspace`（`RUSTDOCFLAGS: -D warnings`，断链即失败） |
| `docs-drift` | **文档产物漂移门禁**（第 31 轮新增）：拆分产物与目录索引必须与源**逐字节一致**；经 `scripts/split_docs.ps1 -Check` ＋ `scripts/generate_index.ps1 -Check` |
| `msrv` | `rustup toolchain install 1.98.0` ＋ `cargo +1.98.0 build --workspace` |
| `windows` | Windows 构建 ＋ 测试 |
| `build` | 发布构建 ＋ `target/release/uai-cli` 产物上传（`if-no-files-found: error`） |
| `fixture-drift` | **夹具漂移门禁**（第 32 轮新增）：`tests/fixtures/edge_cases/` 的 **8** 份 `.obj` 必须与生成器**逐字节一致**；经 `scripts/gen_edge_case_fixtures.ps1 -Check`，**跑在 `windows-latest`**（跨平台 libm 最后 1 ULP 风险未实测 ⇒ ⏳） |

触发分支：`push` 与 `pull_request` 均覆盖 `main` + `dev`。
另有 `.github/workflows/release.yml`：`v*` tag 触发全量门禁 ＋ `cargo publish --dry-run`
＋ 三平台构建 ＋ artifact 上传（**不做真正的 `cargo publish`**：需 registry token 并由 maintainer 本地执行）。

**本地复核**：6 道门禁在 `HEAD 5349b38`（**0.3.1**）上实测 **6 / 6 全绿**（fmt 1.9 s ／ clippy 267.1 s ／
test 1266.5 s ／ doc 39.3 s ／ release 237.9 s ／ doc-build 174.8 s）。⚠️ 本轮耗时**受本机资源争用
影响不可横向比较**（同期有 6~9 个其它项目的 cargo 进程并行编译、共享 `CARGO_HOME` 包缓存锁争用、
可用内存多次低于 3 GB）—— 可比口径是**各道门禁的 exit code 全部为 0**。
逐条证据见[审计 §7.31.8.1](docs/14-gemarc-5d-atlas-v10.0/ADVERSARIAL_AUDIT.md)。

---

## 仓库结构

```
rigin/
├── uai-core/            ← 核心领域逻辑（23 个模块 ＋ providers/ 7 个端口文件）
├── uai-mock-providers/  ← Mock Provider 实现（LLM / Physics / Vector / Graph ＋ YAML 场景预置）
├── uai-cli/             ← CLI（10 个子命令：parse / validate / rig / export / submit / status / result / correct / batch-submit / corrections）
├── uai-tests/           ← 跨 crate 集成测试 ＋ ST 验收执行器（`publish = false`）
├── tests/fixtures/      ← OBJ 测试夹具 ＋ counterexamples/ ＋ golden/ 黄金快照
├── scripts/             ← 门禁 ＋ ST ＋ 夹具生成器（PowerShell）＋ 文档拆分（Python）
├── docs/                ← IPA 阶段化文档树（见下）
└── RGS-SPEC-P0P1-FIX.md ← P0/P1 闭环报告 + 已知缺口台账 (§5)
```

## 项目文档

本项目遵循「需求定义 → 基本设计 → 详细设计 → PoC / 实装」的阶段化流程，文档结构**严格遵照日本 IPA（情報処理推進機構）共通フレーム2013 (SLCP-JCF2013) 编制**，每份文档均含：

- **文档管理信息 (§0)**: 改订履历 / 承認体系 / 参照文档 / 用語集位置 / 适用范围（5 子节标准）
- **目的 (§1)** / **对象范围 (§2)** / **用语定义 (§3)** / **前提条件・制約条件 (§4)**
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
├── 12-maintenance/          ← 维护计划（V1+ 骨架 + README）
├── 13-gemarc-5d-atlas-v9.0/ ← 图集 v9（已被 v10 取代，**不纳入文档 ID 级版本治理**）
└── 14-gemarc-5d-atlas-v10.0/ ← 图集 v10（对抗式审计 / 未决项台账 / 来源台账）
```

> **总览**：`docs/` 实测 **15 个子目录 / 272 份 md**。详见 `docs/00-project-mgmt/UAI-Documents-Inventory.md`。

每个子目录的 `README.md` 是该阶段的文档清单（含 UAI 文档 + 拆分文件 + IPA 阶段映射）。每个拆分文件的头部包含「来源文档 / 上一节 / 下一节」导航，可在文件间串联阅读。

拆分与索引由 `scripts/split_docs.ps1` 与 `scripts/generate_index.ps1` 一键生成（幂等，可重跑，**不依赖 Python**）。
如需在原文上修订后重新拆分：

```bash
# 本机无 Python ⇒ 用 PowerShell 等价实现（数据表仍只存于 .py，不双写）
pwsh -File scripts/split_docs.ps1        # 重新按 ## 拆分
pwsh -File scripts/generate_index.ps1    # 重新生成各目录 README 索引
```

## 项目状态

**当前处于 PoC 实装后期（2026-12-24）**。

- ✅ **文档阶段已完成**：需求定义 → 基本设计 → 详细设计 → PoC 计划 → 部署方案 → Mock 测试设计，
  24 份 UAI 原文 + ~200 份拆分文件，遵循 IPA 共通フレーム2013 (SLCP-JCF2013)。
- ✅ **代码已实装核心闭环**：Rust workspace **4 crate** 全部存在并可编译；
  主自动绑定流水线十段端到端实装，`topology` / `evidence` / `joint` / `skeleton` /
  `providers` / `rig_compiler` / `experience` 均已落地并有测试覆盖；
  测试合计 **431** 条全绿（`uai-core` 281 ／ `uai-cli` 44 ／ `uai-mock-providers` 22 ／ `uai-tests` 83 ＋ doc-test 1）。
- ✅ **PoC 退出准则 `UAI-POC-EXIT-001~008`：机器可判定部分 8 / 8 通过**
  （第 36 轮起由 `exit_criteria` 门禁**自动判定**；逐条证据见审计 §7.25~§7.29 ＋ §7.37）；
  ⚠️ 其中 **4** 条含**人工/评审残留** ⇒ **全闭合待 owner 签署**（口径分列见 `docs/04-poc-plan/05-exit-criteria.md` §5.1）。
- ⚠️ **尚未闭合**：真实 Provider 实现（须显式授权新增依赖）、CLI 侧 Provider 配置入口、
  crates.io 发布（license 未对齐）、Experience Graph 自动写入、`AC-04` 主判据；
  逐条见 [`BACKLOG.md`](docs/14-gemarc-5d-atlas-v10.0/BACKLOG.md)（**70** 件，其中 **36** 件待决策）。

> **请勿引用旧版描述**："尚未进入代码实现阶段"的说法已失效。
> 判定任何能力是否可用，一律以本文「当前实现状态」一节和实现状态台账为准。
