# Changelog

本文件遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 格式，
版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

**记录规则**: 本文件只记录可由仓库实证的内容（`git log` / `git tag` / 源码现状）。
凡无法用 `git log --oneline` 追溯的条目一律不写。每条记录括号内为证据 commit。

## [Unreleased]

### Added

- CI 工具链对齐仓库 `rust-toolchain.toml` 的 1.98，消除 `ci.yml` 仍钉在 1.89.0 的漂移。
- CI 触发分支从仅 `main` 扩展到 `main` + `dev`（push 与 pull_request 均生效）。
- CI 新增 `MSRV` job，用 `cargo +1.98.0 build --workspace` 实证 `rust-version = "1.98"` 真的能构建。
- CI 新增 `windows` job（`windows-latest` + `cargo test --workspace`），覆盖 Linux CI 覆盖不到的
  路径分隔符与 fixture 相对路径行为。
- CI 新增 `concurrency` 组，同一 PR 的过期 run 自动取消。
- CI 新增 `doc` 门禁（`cargo doc --no-deps --workspace`）。**故意不加**
  `RUSTDOCFLAGS: "-D warnings"`: 实测该选项会让 CI 直接变红（4 处既存断链，见
  `uai-mock-providers` 的 Known issues）。等断链修完再收紧。
- 新增 `CHANGELOG.md`（本文件）与 `CONTRIBUTING.md`。
- 新增 `.github/workflows/release.yml`: `v*` tag 触发的 matrix 构建 + `cargo publish --dry-run` 门禁。

### Fixed

- CI `build` job 的 artifact 上传: 原先在 Linux runner 上传 `target/release/uai-cli.exe`，
  而 Linux 产物名无 `.exe`，该 artifact 恒为空并被 `if-no-files-found: warn` 静默放过。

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
