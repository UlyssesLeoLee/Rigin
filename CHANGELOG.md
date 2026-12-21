# Changelog

本文件遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 格式，
版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

**记录规则**: 本文件只记录可由仓库实证的内容（`git log` / `git tag` / 源码现状）。
凡无法用 `git log --oneline` 追溯的条目一律不写。每条记录括号内为证据 commit。

## [Unreleased]

> 当前 draft。下一版本号待定。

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
