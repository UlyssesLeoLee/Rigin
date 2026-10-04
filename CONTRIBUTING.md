# Contributing to Rigin (UAI)

Rigin = **UAI（Universal Articulation Intelligence）**，一个 Rust workspace。
结构与设计文档见 `README.md` 与 `docs/`。

## 1. 前置条件

| 项目 | 要求 |
|---|---|
| Rust | **1.98**，由仓库根的 `rust-toolchain.toml` 锁定，**不要**手动 `rustup default` 覆盖 |
| 组件 | `rustfmt` / `clippy` / `rust-src`（已在 `rust-toolchain.toml` 声明，装好 rustup 后自动拉取） |
| `Cargo.lock` | **已提交**。本仓库发布二进制，锁文件必须进版本库；改动它需要说明理由 |

进入仓库目录后 `rustc --version` 应输出 `1.98.x`。若不是，说明 `rust-toolchain.toml`
被绕过或本地 toolchain 未安装，先修工具链再改代码。

## 2. 常用命令

```bash
cargo build --workspace                                  # 调试构建
cargo build --release --workspace                         # 发布构建
cargo test  --workspace --no-fail-fast                    # 单元 + 集成测试
cargo test  --doc                                        # 文档测试
cargo fmt   --all -- --check                             # 格式门禁（只读检查）
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc   --no-deps --workspace                         # 文档门禁
```

本地全量门禁（与 CI 的 `lint` + `test` + `build` job 等价）：

```bash
cargo fmt --all -- --check && \
cargo clippy --workspace --all-targets --all-features -- -D warnings && \
cargo test --workspace --no-fail-fast && \
cargo test --doc
```

Windows 专属说明: `uai-core` 的单元测试通过相对路径 `../tests/fixtures/*.obj` 读 fixture。
`cargo test` 会把测试进程的 CWD 设为 package 根目录，所以该路径能正确解析到 `<repo>/tests/fixtures/`。
**不要**把这些 fixture 路径改成绝对路径或加入 `.gitignore`。

## 3. 分支模型

| 分支 | 角色 |
|---|---|
| `main` | 稳定线，只接受已通过 CI 的集成结果；从这里打 release tag |
| `dev` | 集成分支，各 lane 的成果先汇到这里 |
| `agent/*` | 单个 agent lane 的工作分支，**每个 lane 一个独立 git worktree** |

规则:

- 一条 lane = 一个分支 = 一个 worktree。不要在两个 lane 之间共享工作目录。
- 不在 `main` 上直接提交。
- 不 `push` 到 `main` / `dev`，合入走 PR / MR，由 CI 判定。
- 不对已经推送的公共历史做 `rebase` / 改写；需要整理就新开分支。

## 4. 依赖规则

- **不新增外部 Rust 依赖**，除非在 PR 里显式说明理由并获得 review 同意。
- 不修改任何 crate 的 `[dependencies]` 来绕过编译错误。
- 优先用标准库。引入第三方 crate 要同时更新根 `Cargo.toml` 的 `[workspace.dependencies]`，
  由各成员用 `xxx = { workspace = true }` 引用，保持版本统一。

## 5. 证据规则（重要）

> **已实现必 `git log` 实证。**

- 任何"已完成 / 已实现 / 已修复"的结论，必须附 `git log` 证据（commit sha + 标题）。
- 没有 commit 实证的说法按未完成处理。
- 禁止用文档或计划文档里的描述代替实际实现证据 —— `docs/` 里的设计文档描述的是**计划**，
  不是现状。
- 报告缺陷时给 `file:line`，不要给模糊描述。
- 不确定是否已发布 / 已完成时，**写"未验证"或干脆不写**，不要补全故事。

## 6. 提交规范

Conventional Commits，scope 用 crate 名或 `rigin`：

```
<type>(<scope>): <简短祈使句摘要>

<body: 为什么这么改 + 验证结果>
```

type 取值：`feat` / `fix` / `docs` / `refactor` / `perf` / `test` / `ci` / `chore` / `build`。

示例：

```
ci(rigin): CI 工具链对齐 1.98 + 补 MSRV/Windows 门禁

原 ci.yml 三个 job 都钉在 dtolnay/rust-toolchain@1.89.0，与 rust-toolchain.toml
的 1.98 矛盾。改为 1.98，新增 MSRV 与 windows job，修复 Linux runner 上传
uai-cli.exe 的空 artifact 缺陷。

验证: cargo build/test/clippy/fmt/doc 全部本地通过（37 tests ok）。
```

## 7. 提交前自检

1. `git status --short` 确认没有误入的临时文件（`.bak` / `_archive/` 已被 `.gitignore` 拦）。
2. 本地跑完第 2 节的四条门禁命令。
3. 提交信息里带验证结果。
4. 涉及文件类型变更时同步 `CHANGELOG.md` 的 `## [Unreleased]`。

## 8. 发布流程

1. 在 `dev` 上完成并合入，确认 CI 全绿。
2. 更新 `CHANGELOG.md`：把 `[Unreleased]` 的条目归入新的版本段。
3. 更新根 `Cargo.toml` 的 `[workspace.package] version`。
4. 合入 `main`。
5. 打 tag（**SemVer**，带 `v` 前缀）：

   ```bash
   git tag -a v0.1.0 -m "UAI 0.1.0"
   git push origin v0.1.0
   ```

6. `v*` tag 推送会触发 `.github/workflows/release.yml`，跑 matrix 构建 +
   `cargo publish --dry-run` 门禁，并上传各平台 `uai-cli` 产物。
7. 真正的 `cargo publish` **不由 CI 自动执行**（需要 registry token 与人工确认），
   由 maintainer 本地执行。

发布前已知待办（详见 `CHANGELOG.md` 的 Known issues）: `LICENSE`（AGPL-3.0）与
`Cargo.toml` 声明的 `MIT OR Apache-2.0` 不一致；`uai-mock-providers` / `uai-cli` 的
path 依赖缺 `version` 字段，`cargo publish` 会拒绝。
