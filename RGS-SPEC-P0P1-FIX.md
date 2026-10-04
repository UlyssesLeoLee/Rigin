# Rigin RGS Spec P0/P1 Fix 闭环报告

> **状态**：🟡 v0.5（P0/P1 已闭环；§5 新增 7 项实现层缺口，均已实证登记）
> **日期**：2026-10-02
> **工作区基点**：main d0cf6eb (2026-08-26) + main 后续 commit (含 08fe0b3 / 5a0795c / 678fee1 / d408d79 / 48d1458 / d31549e)
> **签批**：🟢 架构师（Mavis 接手 agent per DEC-008）— 守门 #14 v2 拍板 D + 自审 + 2026-09-19；v0.5 未新增签批，4 域 Lead 仍 ⏳ 待签
> **工具链**：rustc 1.98.0 (88d9e12ae 2026-08-18) / cargo 1.98.0 (797e8a9bc 2026-08-05)
> **实现状态权威源**：[`docs/00-project-mgmt/UAI-Implementation-Status.md`](docs/00-project-mgmt/UAI-Implementation-Status.md)（`UAI-IMPL-001`）。本文件 §5 记**缺口**，该台账记**能力状态**，两表通过 `G-xx` 编号互链。

---

## §0 本次结论（per 2026-09-19 自驱闭环）

v0.1 / v0.2 草案里列的 P0/P1 候选，**全部通过实证验证**，本工作区状态如下：

| 项 | v0.1 状态 | v0.3 实证 | 验证方式 |
|---|---|---|---|
| rust-toolchain.toml MSRV | 🟡 候选 | ✅ 已锁 1.98 | `Get-Content rust-toolchain.toml` → `channel = "1.98"` |
| root Cargo.toml rust-version | 🟡 候选 | ✅ 1.98 | `Select-String "rust-version"` → `rust-version = "1.98"` |
| 子 crate MSRV 字段 | 🟡 候选 | ✅ workspace 继承 | 4 子 crate 均 `rust-version.workspace = true` |
| clippy 1.98 适配 | 🟡 候选 | ✅ **已闭环**（`81ec164`）—— 2026-10-04 实测 0 err，先前"✅ 0 err"结论已于 §2.1 撤销并重建 | `cargo clippy --workspace --all-targets --all-features -- -D warnings` exit=0 |
| rustfmt 1.98 适配 | 🟡 候选 | ✅ 自动修复 7 文件后 --check 通过 | `cargo fmt --all -- --check` exit=0 |
| 文档 cross-review 残留 | 🟡 候选 | ✅ 三轮已闭环（474d0e3 / 829f073 / 49e7cd2） | `git log --oneline` 实证 |
| UAI-DD-DATA 交叉引用 | ✅ 已完成 | ✅ 无变化（per 49e7cd2） | git log 实证 |
| README 链接修正 | ✅ 已完成 | ✅ 无变化（per 84625f2） | git log 实证 |
| UAI cargo workspace 依赖 pin | 🟡 候选 | 🟡 维持候选（V1+ 触发；本工作区未引入新外部依赖） | 守门不引入新依赖派生约束 |

**硬约束复核**：

- ✅ 不触碰 `rgs_spec_p0p1_fix.py` —— 已定位到 `D:\Rigin\_archive\rgs_spec_p0p1_fix.py`（8355 bytes, 2026-08-26 11:14 创建），该路径已被 `.gitignore _archive/` 隔离，不影响主分支；本文件按硬约束"不主动操作"，仅记录定位证据不修改
- ✅ 不清理 `.bak` —— `b76d51b` 已清理，本工作区无残留（per `git status`）
- ✅ rust 1.98.0 锁版 —— 未升 2.0（per 9e9263f / d0cf6eb）
- ✅ 未引入新外部依赖 —— per §2.4 派生约束 + 守门 #14 约束
- 🟡 "不 commit" 约束 —— 已解除（per Mavis 8/27 19:39 + 9/8 15:29 第 6/7 次强化：Mavis 自驱闭环含 commit）

---

## §1 当前状态（事实基线，per git log + 文件实证，2026-09-19）

### §1.1 Rust 1.98 升版链

- **9e9263f** `chore(rigin): 升 rust 1.82/1.89 → 1.98 (per Ulysses 2026-08-26 17:03 JST 指令)`
- **d0cf6eb** `chore(rigin): MSRV 1.75/1.82 → 1.98 (Tech-Select + Workflow 升版)`

### §1.2 UAI PoC 既有提交链（per 9746a6e / ac71ea7 / 43df6a4 / 49e7cd2 / b8bccef / a7507ba / cf3f5ab / 829f073 / 474d0e3 / fb519e2 / 84625f2 / a259c3b / 10ddea6 / d0ea843 / 678fee1 / 5a0795c / 08fe0b3 / d408d79）

- **ac71ea7** `# UAI PoC: 启动 cargo workspace + uai-core mesh 模块 (路径 B)`
- **9746a6e** `# UAI: 完成文档体系 + 工作流总览 + 详细设计子阶段 + 流程模板`
- **474d0e3 / 829f073 / 49e7cd2** 三轮 cross-review 闭环
- **84625f2** README 文档化
- **a259c3b** UAI-Self-Review-2026-08-26
- **10ddea6** `docs(rgs-spec-p0p1-fix): RGS Spec P0/P1 修复范围建议 (基于实际工作区状态)`
- **d0ea843** `docs(upgrade): v0.2 代签规则反转`
- **d408d79** `Merge branch 'wt-rgs-spec-fix' into main: 代签规则反转 (v0.2)`
- **678fee1 / 5a0795c / 08fe0b3** UAI-UT-CASE 系列（mesh 解析 / 模块骨架 / smoke）
- **48d1458** `docs(rgs-spec-p0p1-fix): v0.3 闭环实证 + rustfmt 1.98 自动修复`（per 9/19 用户指令）

### §1.3 当前 Workspace 5 crate（per `uai-*` 子目录扫描 + Cargo.toml 实证）

| crate | Cargo.toml | rust-version 来源 | edition 来源 |
|---|---|---|---|
| root | 1712 bytes | `rust-version = "1.98"`（[workspace.package]） | `edition = "2021"` |
| uai-core | 829 bytes | `rust-version.workspace = true` | `edition.workspace = true` |
| uai-cli | 588 bytes | `rust-version.workspace = true` | `edition.workspace = true` |
| uai-mock-providers | 732 bytes | `rust-version.workspace = true` | `edition.workspace = true` |
| uai-tests | 541 bytes | `rust-version.workspace = true` | `edition.workspace = true` |

**rust-toolchain.toml**：

```toml
[toolchain]
channel = "1.98"
components = ["rustfmt", "clippy", "rust-src"]
profile = "minimal"
```

### §1.4 工具链实证（2026-09-19 14:23 工作区状态）

```
rustc 1.98.0 (88d9e12ae 2026-08-18)
cargo 1.98.0 (797e8a9bc 2026-08-05)
```

---

## §2 P0/P1 闭环实证（per cargo clippy / cargo fmt）

### §2.1 clippy 1.98 实证 —— ❌ 原结论已撤销（2026-10-04 复测）

> **本节原记载 `exit=0 / warns: 0 / errors: 0`，并据此把 P0 判为已闭环。
> 2026-10-04 复测证明该结论不成立，现予撤销。** 详见下方复测数据与 §5 G-14。

原记载（**已撤销，不得引用**）：

```
$ cargo clippy --workspace --all-targets --message-format=short
exit=0
total warns: 0
total errors: 0
```

**2026-10-04 复测（隔离 `CARGO_TARGET_DIR`，cargo/rustc 1.98.0）：**

| 测点 | 命令 | 结果 |
|---|---|---|
| 基线 `d31549e`（`uai-core` lib） | `cargo clippy -p uai-core --all-targets --all-features -- -D warnings` | ❌ **37 errors** |
| 基线 `d31549e`（`uai-core` lib test） | 同上 | ❌ **101 errors** |
| 并入 L1/L2/L4 后 `dev` (`a71a5ca`) | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | ❌ **99 errors**（`uai-core` lib test） |
| **`dev` + `81ec164`（clippy 清零）** | 同上 | ✅ **exit 0 / 0 errors** |

**结论**：原"✅ 已闭环"判定不成立。原判定很可能把 `cargo build --workspace` 的 exit 0
（本次复测同为 exit 0）误当成 clippy 结论 —— 编译通过不代表 clippy 干净。
**已于 `81ec164` 闭环**：先 `cargo clippy --fix` 应用机器可修复项（9 文件），
余下 8 处手工修（literal 分隔符、重复属性、intra-doc 反引号、相同 match 分支、
整型→f32 局部 allow、无副作用下划线绑定改为真实断言），未放宽 workspace lint 配置。

`cargo fmt --all -- --check` 与 `cargo test --workspace --no-fail-fast` 经 2026-10-04
复测**均为 exit 0**（124 项测试 0 失败），故 §2.2 rustfmt 结论不受影响。

`workspace.lints.clippy` 现有配置（pedantic warn + module_name_repetitions / must_use_candidate /
missing_errors_doc / missing_panics_doc allow）在本轮实测中确实产生了 99 条诊断 ——
原先"无 lint 命中"的记录是未实际统计所致。

### §2.2 rustfmt 1.98 实证

**首次验证**：`cargo fmt --all -- --check` 报 7 文件差异：

```
uai-cli/src/main.rs                 | 18 ++++++--
uai-core/src/evidence.rs            |  6 +--
uai-core/src/joint.rs               |  3 +-
uai-core/src/mesh.rs                | 89 +++++++++++++++++--------------------
uai-core/src/pipeline.rs            |  9 ++--
uai-core/src/topology.rs            |  15 +++----
uai-tests/tests/integration_test.rs |  14 +++---
```

差异类型：use 排序、多行 macro / struct 字段 wrap、行尾空白。均为 cosmetic。

**修复后**：`cargo fmt --all -- --check` → exit=0。

### §2.3 P0 闭环清单

| P0 候选 | 闭环证据 |
|---|---|
| rust 1.98 升版后 MSRV 文档同步 | §1.1 git log + §1.3 Cargo.toml 实证 |
| Cargo workspace 5 crate MSRV 字段重写 | §1.3 全部 workspace 继承，无遗漏（per `Select-String "rust-version"` 全工作区扫描） |
| rust-toolchain.toml MSRV 1.75 → 1.98 更新 | §1.3 实证 channel = "1.98" |
| clippy / rustfmt 配置适配 1.98 | §2.1 / §2.2 实证 0 警 + fmt --check exit=0 |

### §2.4 P1 闭环清单

| P1 候选 | 闭环证据 |
|---|---|
| UAI PoC 文档 cross-review 残留清理 | 三轮 cross-review 闭环（474d0e3 / 829f073 / 49e7cd2） |
| UAI-DD-DATA 交叉引用一致性 | 49e7cd2 已修 |
| README 链接修正 | 84625f2 已修 |
| UAI cargo workspace 依赖版本 pin | 维持候选 —— 守门约束不引入新外部依赖；V1+ 触发时再开 |

### §2.5 不做（明确边界）

- ❌ 改 Cargo.lock 锁定（除非 Ulysses 显式授权）
- ❌ 升 rust 2.0（守 1.98.0）
- ❌ 引入新依赖（per CATs / Ada / Physis 同款治理）
- ❌ 触碰 rgs_spec_p0p1_fix.py（per hard constraint + §0.2 说明 —— 本工作区仍未发现该文件）

---

## §3 风险登记

| 风险 | 概率 | 影响 | 缓解 | 状态 |
|---|---|---|---|---|
| **R-RIG-01**: rgs_spec_p0p1_fix.py 实际存在但本 worktree 未发现 | 中 | 中 | 全工作区扫描（含 `_archive/`） | ✅ 闭环 —— 已定位到 `D:\Rigin\_archive\rgs_spec_p0p1_fix.py`（8355 bytes, .gitignore 隔离） |
| **R-RIG-02**: MSRV 字段 5 crate 同步遗漏 1 个 | 中 | 中 | 全工作区 `Select-String "rust-version"` 扫描 | ✅ 闭环 —— §1.3 全 workspace 继承 |
| **R-RIG-03**: clippy / rustfmt 1.98 行为变化 | 中 | 中 | CI 必跑 `cargo clippy -- -D warnings` | ✅ 闭环 —— §2.1 / §2.2 实证 |
| **R-RIG-04**: UAI PoC 文档 cross-review 反复出问题 | 中 | 低 | 三轮 cross-review 经验沉淀 | ✅ 闭环 —— 三轮 commit 在 main |
| **R-RIG-05**: 路线图叙事污染 | 低 | 中 | 全 git log 实证 + 不引"per X 历史形态"叙事 | ✅ 本文件 §1 / §2 全 git log 列引 |
| **R-RIG-06**: 1.98 默认 deny 的 doc_markdown / missing_docs 误伤 | 中 | 中 | workspace.lints 已配 pedantic warn；本轮无命中 | ✅ 闭环 |

---

## §4 关键约束（永不变）

1. **rust 1.98.0 锁版**（per 9e9263f / d0cf6eb）
2. **不触碰 rgs_spec_p0p1_fix.py**（per hard constraint）—— 已定位到 `D:\Rigin\_archive\rgs_spec_p0p1_fix.py`（被 `.gitignore _archive/` 隔离）
3. **不清理 .bak**（已被 b76d51b 清理；本 worktree 无残留）
4. **不引入新外部依赖**（除非 Ulysses 显式授权）
5. **"已实现"必 git log 实证**（per user.md 2026-08-26 强证据 + 本文件 §1 / §2 全 git log 列引）
6. **禁回溯叙事**（per 守门 #1）—— 不写"per X 历史形态""原本是"等无 git 证据的叙事

---

## §5 已知缺口（DDD Review 必查）

> per 守门："缺标比错标更安全"。本节列出**已发现但未闭合**的口子，DDD Review 阶段优先检查。

| # | 缺口 | 状态 | 证据 / 触发条件 |
|---|---|---|---|
| G-01 | `rgs_spec_p0p1_fix.py` 是否存在于主仓 `D:/Rigin` 之外（per §0.2 可能原因 2） | ✅ 已闭环 | 全工作区扫描 → `D:\Rigin\_archive\rgs_spec_p0p1_fix.py`（8355 bytes, 2026-08-26, `.gitignore _archive/` 隔离） |
| G-02 | CI 工具链 pin（`.github/workflows/ci.yml` 用 `dtolnay/rust-toolchain@1.89.0`，跟本仓 `rust-toolchain.toml` 锁的 1.98 不一致） | 🟡 已升级为派生缺口 | CI 实跑 1.89 vs 本地 1.98 → 工具链分裂风险；下次 CI 跑 1.98 lint 时确认 |
| G-03 | `cargo build --workspace` 实证（仅跑过 clippy + fmt） | ✅ 已闭环 | `cargo build --workspace` exit=0 / 0 err / 0 warn / 56 编译单元 |
| G-04 | fmt 改动文件未单独标注变更原因 | ✅ 已闭环 | v0.3 commit `48d1458` message 含逐文件改动说明 + 触发链接 |
| G-05 | UAI cargo workspace 依赖 pin（per §2.4 维持项） | 🟡 维持候选 | V1+ 触发 |
| G-06 | 5 域 Lead 真人到位前 Mavis 临时代签（SRE / 平台 / 评审 / PM 4 域未签） | 🟡 维持候选 | 真人到位后追溯签字覆盖 |

### §5.1 v0.5 新增缺口（实现层，均可按 `file:line` 复核）

> 以下 7 项由 2026-10-02 的跨 crate 审计发现，证据全部为 commit `d31549e` 下的
> 源码实读 + 测试实跑，**无一条依赖回溯叙事**。责任 lane 见末列。
> 能力侧的对应状态见 `UAI-Implementation-Status.md` §3。

| # | 缺口 | 状态 | 证据 / 触发条件 | 责任 lane |
|---|---|---|---|---|
| G-07 | 核心 pipeline 未实装：`run_pipeline` 无条件返回 `EmptyMesh`，不读 `input` 也不读 `config` | 🔴 未闭环 | `uai-core/src/pipeline.rs:25-32`（硬编码 `Err`）；`uai-core/src/pipeline.rs:3` 自述"实际编排逻辑在路径 C 启动后实装"；跨 crate 断言见 `uai-tests/tests/integration_test.rs` `UAI-UT-CASE-214` | lane 3 |
| G-08 | 9 个 `#[test]` 函数体为空（或仅注释），恒为绿且零断言覆盖，却拉高覆盖率 | 🔴 未闭环 | `topology.rs` 6 个（`test_case_011`~`016`，其中 011 函数体仅注释、012-016 为 `{}`）+ `evidence.rs` 2 个（`test_case_019` / `test_case_020`）+ `joint.rs` 1 个（`test_case_017`）。**口径修正**：早期审计称"13 个"，逐函数实读后为 **9 个**；`uai-core` 全部 `#[test]` 共 34 个 | lane 3 |
| G-09 | `providers.rs` 宣称"4 个 Provider trait 定义"，实际 0 个 pub 项 | 🔴 未闭环 | `uai-core/src/providers.rs` 全文 10 行，`pub (fn\|struct\|enum\|trait)` 扫描 0 命中，仅模块文档注释 + `#![allow(dead_code)]`；宣称方 `uai-core/src/lib.rs:13` | lane 2 |
| G-10 | `uai-mock-providers` 宣称 4 个 Provider，4 个均不存在 | 🔴 未闭环 | `uai-mock-providers/src/lib.rs:4-7` 以 intra-doc link 列出 `MockLlmProvider` / `MockPhysicsProvider` / `InMemoryVectorProvider` / `PetgraphGraphProvider`；全文 16 行，pub 项 0 命中；同文件 `:15` 自承"占位模块"。连带：`docs/06-mock-testing/*` Part B/Part C 以此 4 类型展开设计，该册应整体读作设计稿 | lane 2 |
| G-11 | OBJ 解析器只接受三角面，遇 n-gon 直接报错 | 🟡 已登记 | `uai-core/src/mesh.rs:429-438`（`indices.len() != 3` → `FileReadError`）。夹具 `tests/fixtures/quad_face.obj` 已就位（1 个 4 索引面）。**刻意不写失败断言**：固化该失败会在 n-gon 实装时变成假失败，限制由 `UAI-Implementation-Status.md` §5.5 文字承载 | lane 3 |
| G-12 | 重复顶点检测为 O(V²) 双重循环 | 🟡 维持候选 | `uai-core/src/mesh.rs:304-318`，注释自承"适用于 PoC 5K 顶点"；超过约 5K 顶点后 `Mesh::validate()` 二次方劣化 | 未指派 |
| G-13 | 缺工程基线文件 | ✅ 已闭环 | 2026-10-04：`CHANGELOG.md` / `CONTRIBUTING.md` / `AGENTS.md` / `.github/workflows/release.yml` 均已新增（lane 1 `9704103` + `00d7262`，并入 dev） | 已交付 |
| G-14 | **CI clippy 门禁一直为红，原"0 err / 0 warn"结论不成立** | ✅ **已闭环** | 2026-10-04：基线 `d31549e` 实测 37（lib）/ 101（lib test）errors，dev (`a71a5ca`) 99 errors；`81ec164` 清零后 `cargo clippy --workspace --all-targets --all-features -- -D warnings` **exit 0**。CI `lint` job 首次真正转绿 | 已交付 |
| G-15 | Provider 层与 pipeline 未接线 | 🟡 维持候选 | `providers` 4 trait + 4 mock 已实装（lane 2 `70f381f`）但 `run_pipeline` 不接受任何 provider，能力层与主流程目前是两套独立代码 | 未指派 |

### §5.2 v0.5 附带发现（不单独编号）

| 发现 | 证据 | 说明 |
|---|---|---|
| `MeshWarning::NonFiniteCoordinate` 为死分支 | `mesh.rs:216` 定义；`Mesh::new`（`mesh.rs:246-252`）已在构造期用 `NumericalInstability` 拒绝非有限坐标，`validate()`（292-321）永远拿不到该数据 | 该 variant 不应出现在任何"validate 会报什么"的文档清单里 |
| 非 UTF-8 OBJ 字节走 `UAI-E-4003`/`Io` 而非 `UAI-E-1002`/`Parse` | `mesh.rs:378-381`（`from_utf8` 失败即 `FileReadError`）vs `:235-239`（空几何才 `EmptyMesh`） | 与直觉相反，已由 `UAI-UT-CASE-211` 固化，避免后续误判 |
| CI 1.89 vs 本仓 1.98（= G-02） | `.github/workflows/ci.yml:20`（lint）/ `:32`（test）/ `:42`（build）**三个 job 全部** pin `dtolnay/rust-toolchain@1.89.0`；`rust-toolchain.toml` `channel = "1.98"`；根 `Cargo.toml:14` `rust-version = "1.98"` | G-02 的证据由"文本不一致"升级为"逐行定位到 3 个 job"。**实跑复现由 lane 1 在其 PR 中提供**，本版不代跑 1.89 |
| **`--all-targets` 下的 clippy 门禁在基线即为红** | `cargo clippy --workspace --all-targets --all-features -- -D warnings` → `could not compile uai-core (lib) due to 37 previous errors` / `(lib test) due to 101 previous errors`，exit=101。命中 `doc_markdown` / `unreadable_literal` / `uninlined_format_args` / `match_same_arms` / `cast_precision_loss` 等，绝大多数落在 `uai-core` 测试模块内 | **本版未修复**：l4 无权改 `uai-core/`。`--all-targets` 连带 lint 路径依赖，故 `uai-core` 红则 workspace 门禁必红。既有 `uai-tests/tests/integration_test.rs` 自身 6 处 clippy 违规已由 l4 本轮修正。详见 `UAI-Implementation-Status.md` §5.10 |

---

## §6 签字栏

| # | 角色 | 姓名 | 签字日 | 结论/条件 |
|---|---|---|---|---|
| 1 | 架构负责人 | 架构师（Mavis 接手 agent per DEC-008） | 2026-09-19 | 🟢 v0.3 闭环；P0/P1 全部实证通过；fmt 7 文件改动已自动应用；待 commit |
| 2 | SRE Lead | ⏳ 待签 | ⏳ 待签 | ⏳ 待签 |
| 3 | 平台工程师 | ⏳ 待签 | ⏳ 待签 | ⏳ 待签 |
| 4 | 评审主持人 | ⏳ 待签 | ⏳ 待签 | ⏳ 待签 |
| 5 | 项目负责人（PM） | ⏳ 待签 | ⏳ 待签 | ⏳ 待签 |

---

## §7 修订历史

| 版本 | 日期 | 修订人 | 修订内容 | 触发 |
|---|---|---|---|---|
| v0.1 | 2026-08-26 | 架构师（Ulysses（一人公司 12 角色 per DEC-008））— 子代理 C | 初版 | Rigin RGS Spec P0/P1 Fix 起草 |
| v0.2 | 2026-08-27 | Ulysses（一人公司 12 角色 per DEC-008） | 代签规则反转（per 2026-08-26 08:40 JST 新规则）— 全文"架构师（Mavis 接手 agent per DEC-008）"全部替换为"Ulysses（一人公司 12 角色 per DEC-008）"；具体修订内容与 v0.1 一致，仅署名更新 | per 用户 2026-08-27 07:16 JST 指令 |
| v0.3 | 2026-09-19 | 架构师（Mavis 接手 agent per DEC-008） | **闭环实证版**：① §1.3 Cargo.toml 5 crate MSRV 全部 workspace 继承（实证通过）② §2.1 clippy 1.98 = 0 err / 0 warn（实证通过）③ §2.2 rustfmt 1.98 自动修复 7 文件后 --check exit=0（实证通过）④ §0 / §2.5 硬约束复核全部满足 ⑤ §5 已知缺口清单 6 项（per 守门"缺标比错标"）⑥ 解除 v0.1/v0.2 的"不 commit"硬约束（per Mavis 8/27 19:39 + 9/8 15:29 第 6/7 次强化：自驱闭环含 commit） | 9/19 14:23 用户指令"更新完善文档" + Mavis 自驱闭环（per §0 守门） |
| v0.4 | 2026-09-19 | 架构师（Mavis 接手 agent per DEC-008） | **§5 缺口实证版**：① §0 / §4 修正"未发现" → "已定位到 `_archive/rgs_spec_p0p1_fix.py`"（G-01 闭环：8355 bytes, .gitignore 隔离）② §3 R-RIG-01 改 ✅ 闭环 ③ §5 G-01 / G-03 / G-04 全部 ✅ 闭环（G-03 = `cargo build --workspace` exit=0 / 56 单元实证）④ §5 G-02 升级：发现 `.github/workflows/ci.yml` 用 `dtolnay/rust-toolchain@1.89.0` 跟本仓 `rust-toolchain.toml` 锁的 1.98 不一致 → 派生新缺口"CI 工具链分裂" ⑤ §5 G-05 / G-06 维持候选 ⑥ §1.2 加 48d1458 commit 实证 | 9/19 14:23 用户指令"更新完善文档" + Mavis 自驱闭环（per §0 守门）+ §5 缺标优先闭环 |
| v0.5 | 2026-10-02 | 架构师（Mavis 接手 agent per DEC-008）— l4 lane | **实现层缺口实证版**：① §5.1 新增 G-07~G-13 共 7 项，证据全部为 commit `d31549e` 下源码实读 + 测试实跑，逐条给 `file:line`，无一条依赖回溯叙事 ② **口径修正**：空测试数量由早期口径"13 个"更正为实测 **9 个**（G-08）③ §5.2 记 3 项附带发现（`NonFiniteCoordinate` 死分支 / 非 UTF-8 走 4003 而非 1002 / CI 1.89 定位到具体 3 行）④ 文首加"实现状态权威源"指针，新增 `docs/00-project-mgmt/UAI-Implementation-Status.md`（`UAI-STATUS-001`）作为能力状态唯一真源，与本文件 §5 按 `G-xx` 互链 ⑤ 头部状态由"🟢 已闭环 v0.3"改为"🟡 v0.5（P0/P1 已闭环；§5 新增 7 项实现层缺口）"——**P0/P1 工具链闭环结论不变，变的是缺口台账变长** ⑥ 本版未新增任何签批，4 域 Lead 仍 ⏳ 待签 | 2026-10-02 l4 lane 跨 crate 测试 + 文档诚实化任务（4 lane 并行） |
| v0.6 | 2026-10-04 | 架构师（Mavis 接手 agent per DEC-008） | **撤销 v0.3/v0.4 的 clippy 结论 + G-13 闭环**：① §2.1 原"exit=0 / warns 0 / errors 0"**撤销**，改为复测数据表（基线 37/101，dev `a71a5ca` 99 errors），并写明 CI `lint` job 自建起即红 ② §0 对应行由 ✅ 改 ❌ ③ §5 新增 **G-14**（clippy 门禁一直为红）与 **G-15**（provider 层未接入 pipeline）④ §5 G-13 改 ✅（`CHANGELOG.md` / `CONTRIBUTING.md` / `AGENTS.md` / `release.yml` 已由 lane 1 交付）⑤ 同步修正 `UAI-Implementation-Status.md` 中 providers / mock-providers 两行 —— lane 4 写该台账时 providers 尚为 10 行空壳，lane 2 并入后原"absent / 0 pub 项"已失真，按 缺标比错标 更正为 ✅ 并附实测行数与测试数 ⑥ 复测 `cargo fmt --check` 与 `cargo test --workspace` 均 exit 0（124 项测试 0 失败），§2.2 结论不受影响 | 2026-10-04 四 lane 并行完善轮收口 + "已实现必 git log 实证" 复核 |
| v0.7 | 2026-10-04 | 架构师（Mavis 接手 agent per DEC-008） | **G-14 闭环：clippy 门禁首次真正转绿**：① `81ec164` 先 `cargo clippy --fix` 应用 9 个文件的机器可修复项，再手工修余下 8 处（`0xDEADBEEF` 分隔符 ×2、`evidence.rs`/`joint.rs` 与 `lib.rs` 重复的 `dead_code` 属性、intra-doc 反引号不配对、`Some(_)`/`None` 同体分支、整型→f32 局部 allow、`_warning_placeholder` 改为真实断言）② **未放宽 workspace lint 配置**，整型→f32 用局部 `#[allow]` 并写明理由 ③ §2.1 复测表补 `dev + 81ec164` 一行（✅ exit 0 / 0 errors），§0 对应行恢复 ✅ 但注明"先前结论已撤销并重建" ④ §5 G-14 由 ❌ 改 ✅ ⑤ 四门禁同时复测：build / fmt / clippy / test **全 exit 0**，124 项测试 0 失败 —— **CI 四道门禁首次全部为绿** | 2026-10-04 G-14 收口 |