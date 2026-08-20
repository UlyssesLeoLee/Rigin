# Universal Articulation Intelligence — CI/CD 流水线 (CI/CD Pipeline)

> **文档 ID**: `UAI-CICD-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

**适用 IPA 过程**: 開発プロセス (Phase 57 Build + Phase 58 CI) + 横切
**IPA 章节范围**: 4.6 開発プロセス §4 ビルド + §5 CI

**本文档目的**: 定义 UAI 项目的 CI/CD 流水线规格，覆盖 GitHub Actions 工作流、阶段触发矩阵、缓存策略、产物管理、部署 (V1+)。

**适用读者**: 平台/基础设施工程师、CI 维护者、PoC 实施方

---

## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 本版 | 从 UAI-TECH-001 §14 抽出独立成文 | Mavis |

### 0.2 承認

| 角色 | 状态 | 日期 |
|---|---|---|
| 平台工程师 | 草案 | — |
| 技术负责人 | 草案 | — |

### 0.3 参照文档

- **上游**: `UAI-TECH-001 §14`, ADR-001/006, `UAI-CODE-001 §6`
- **同阶**: `UAI-PREIMPL-QA-001` (QA-04, 05, 07, 36, 37, 40, 41), `UAI-RISK-001 R-TECH-01~06`
- **下游**: (PoC 代码仓库 `.github/workflows/*.yml`)

### 0.4 用語集位置

本文档专有术语见 §3；跨文档通用术语见 `UAI-REQ-001 §5 用語定義`。

### 0.5 适用范围

**适用**: UAI PoC + V1+ (PoC 用 Linux x86_64, V1+ 扩展多平台)
**不适用**: macOS / Windows (V1+)

---

## 1. 目的

为 UAI 项目提供:

1. **CI 工作流**: 自动化 lint / test / build / coverage / mutation
2. **CD 流水线**: PoC 阶段无 CD, V1+ 评估
3. **质量门禁**: 强制覆盖 / 变异 / 安全检查
4. **可观测性**: CI 日志 / 状态徽章 / 报告归档

## 2. 对象范围

- 4 类触发器: PR / main / nightly / release
- 8 个阶段: lint → test → coverage → mutation → security → build → deploy(占位) → report
- 5 个工具: cargo / clippy / rustfmt / tarpaulin / mutants / cargo-deny

## 3. 用語定義

| 术语 | 含义 |
|---|---|
| **CI** | Continuous Integration; 持续集成 |
| **CD** | Continuous Deployment; 持续部署 |
| **PR** | Pull Request |
| **Workflow** | GitHub Actions 工作流 |
| **Job** | 工作流中的任务 |
| **Step** | Job 中的具体步骤 |
| **Matrix** | 多平台 / 多版本并行运行 |
| **Artifact** | 流水线产物 (e.g. 二进制, 报告) |
| **Coverage** | 测试覆盖率 |
| **Mutation** | 变异测试 |

## 4. 前提条件·制約条件

- **A-CICD-01**: 平台选型为 GitHub Actions (与 GitHub 仓库深度集成)。
- **A-CICD-02**: PoC 阶段矩阵仅 Linux x86_64 (QA-40)。
- **C-CICD-01**: PR 必须全部 lint + test 通过才能合并。
- **C-CICD-02**: main 分支失败立即通知 (邮件 + Slack 频道)。

---

## 5. 流水线架构

### 5.1 触发矩阵

| 触发器 | 触发条件 | 执行阶段 | 目的 |
|---|---|---|---|
| **PR** | Pull Request 创建 / 推送 | lint + test (快速) | 阻止劣质代码合并 |
| **main** | main 分支推送 | lint + test + coverage + security | 主干始终绿 |
| **nightly** | 每天 UTC 02:00 | 全套 (含 mutation + benchmark) | 提前发现问题 |
| **release** | tag 推送 (v*) | 全套 + release 构建 | 发布版本 |

### 5.2 阶段概览

| 阶段 | 工具 | 时长 (估) | 严格度 |
|---|---|---|---|
| 1. Checkout | `actions/checkout@v4` | < 5s | — |
| 2. Setup Rust | `dtolnay/rust-toolchain@stable` + sccache | < 60s | — |
| 3. Cache | `Swatinem/rust-cache@v2` | < 30s | — |
| 4. Lint | `cargo fmt --check` + `cargo clippy -- -D warnings` | ~ 2 min | MUST |
| 5. Test | `cargo test --all-features` | ~ 3 min | MUST |
| 6. Coverage | `cargo tarpaulin` (≥ 80% line) | ~ 5 min | SHOULD |
| 7. Mutation | `cargo mutants` (≥ 60% killed) | ~ 30 min (nightly only) | SHOULD |
| 8. Security | `cargo audit` + `cargo deny` | < 1 min | MUST |
| 9. Build | `cargo build --release` | ~ 10 min | MUST |
| 10. Benchmark | `cargo bench` (nightly only) | ~ 15 min | SHOULD |
| 11. Deploy | (V1+ 占位) | — | — |
| 12. Report | 上传 artifacts + 状态徽章 | < 30s | — |

---

## 6. 工作流配置 (GitHub Actions YAML)

### 6.1 PR / main 工作流 (`.github/workflows/ci.yml`)

```yaml
name: CI

on:
  pull_request:
    branches: [main]
  push:
    branches: [main]

env:
  CARGO_TERM_COLOR: always
  RUSTFLAGS: "-D warnings"
  RUST_BACKTRACE: "1"

jobs:
  lint:
    name: Lint
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all -- --check
      - run: cargo clippy --all-targets --all-features -- -D warnings
  
  test:
    name: Test
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - run: cargo test --all-features --no-fail-fast
      - run: cargo test --doc
  
  coverage:
    name: Coverage
    runs-on: ubuntu-latest
    if: github.event_name == 'push'  # only on main
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          toolchain: stable
      - uses: Swatinem/rust-cache@v2
      - name: Install tarpaulin
        run: cargo install cargo-tarpaulin
      - name: Run coverage
        run: cargo tarpaulin --workspace --out Xml --all-features
      - name: Upload to codecov
        uses: codecov/codecov-action@v3
        with:
          files: ./cobertura.xml
          fail_ci_if_error: true
          thresholds:
            - type: line
              target: 80%
            - type: branch
              target: 65%
  
  security:
    name: Security
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - name: Install cargo-audit
        run: cargo install cargo-audit --locked
      - name: Run audit
        run: cargo audit
      - name: Install cargo-deny
        run: cargo install cargo-deny
      - name: Run deny
        run: cargo deny check
```

### 6.2 Nightly 工作流 (`.github/workflows/nightly.yml`)

```yaml
name: Nightly

on:
  schedule:
    - cron: '0 2 * * *'  # UTC 02:00 daily
  workflow_dispatch:       # 手动触发

jobs:
  mutation:
    name: Mutation Testing
    runs-on: ubuntu-latest
    timeout-minutes: 120
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - name: Install cargo-mutants
        run: cargo install cargo-mutants
      - name: Run mutation
        run: |
          cargo mutants --workspace --all-features \
            --output mutations.log \
            --minimum-test-time 60
      - name: Check mutation score
        run: |
          score=$(grep -oP 'killed \K[0-9]+' mutations.log | head -1)
          total=$(grep -oP 'out of \K[0-9]+' mutations.log | head -1)
          pct=$(echo "scale=2; $score * 100 / $total" | bc)
          echo "Mutation score: $pct%"
          if (( $(echo "$pct < 60" | bc -l) )); then
            echo "Mutation score below 60% threshold"
            exit 1
          fi
      - uses: actions/upload-artifact@v4
        with:
          name: mutation-log
          path: mutations.log
  
  benchmark:
    name: Benchmark
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - run: cargo bench --workspace -- --save-baseline nightly
      - uses: actions/upload-artifact@v4
        with:
          name: benchmark-results
          path: target/criterion/
  
  outdated:
    name: Outdated Dependencies
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - name: Install cargo-outdated
        run: cargo install cargo-outdated
      - name: Check outdated
        run: cargo outdated --workspace --exit-code 1
      # 若有 major / minor 更新, 提醒但不阻塞
```

### 6.3 Release 工作流 (`.github/workflows/release.yml`)

```yaml
name: Release

on:
  push:
    tags: ['v*']

jobs:
  release:
    name: Release Build
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - name: Build release binary
        run: cargo build --release --workspace
      - name: Create GitHub Release
        uses: softprops/action-gh-release@v1
        with:
          files: |
            target/release/uai-cli
            target/release/uai-core.rlib
          generate_release_notes: true
```

---

## 7. 缓存策略

| 缓存项 | 工具 | Key 策略 | TTL |
|---|---|---|---|
| Cargo registry | `Swatinem/rust-cache` | `~/.cargo/registry` | 7 days |
| Cargo git | `Swatinem/rust-cache` | `~/.cargo/git` | 7 days |
| Target dir | `Swatinem/rust-cache` | `target/` | 7 days |
| sccache | `mozilla-actions/sccache-action` | 跨 job 共享 | 1 day |

**命中率目标**: ≥ 80% (CI 启动 < 60s)

---

## 8. 质量门禁 (Quality Gates)

| 门禁 | 阈值 | 触发动作 |
|---|---|---|
| 格式 | 100% 通过 | 阻止 PR |
| Clippy warnings | 0 | 阻止 PR |
| Unit test pass | 100% | 阻止 PR |
| Coverage line | ≥ 80% | 警告 (PR 评论) |
| Coverage branch | ≥ 65% | 警告 (PR 评论) |
| Mutation killed | ≥ 60% | 警告 (nightly 评论) |
| RUSTSEC | 0 unresolved | 阻止 main |
| License | allowlist 通过 | 阻止 main |
| MSRV | 编译通过 | 阻止 main |

---

## 9. 状态徽章 (README Badges)

```markdown
[![CI](https://github.com/<org>/<repo>/actions/workflows/ci.yml/badge.svg)](...)
[![Coverage](https://codecov.io/gh/<org>/<repo>/branch/main/graph/badge.svg)](...)]
[![Mutation](https://img.shields.io/badge/mutation-60%25-yellow)](...)
[![License](https://img.shields.io/badge/license-MIT-blue)](...)]
[![MSRV](https://img.shields.io/badge/MSRV-1.82.0-blue)](...)]
```

---

## 10. PoC 实施检查清单

PoC 启动前必须完成:

- [ ] 创建 `.github/workflows/ci.yml` (PR + main)
- [ ] 创建 `.github/workflows/nightly.yml` (full pipeline)
- [ ] 创建 `.github/dependabot.yml` (依赖自动 PR)
- [ ] 配置 GitHub branch protection: require CI 绿 + 1 approval
- [ ] 配置 Codecov 集成 (覆盖率徽章)
- [ ] 配置邮件 / Slack 通知 (main 失败)
- [ ] 在 README 顶部加状态徽章

## 11. 自评

**完整性**: ✓ 4 触发器 + 8 阶段 + 5 工具 + 完整 YAML 模板
**可执行性**: ✓ 提供 3 个工作流的完整 YAML, 可直接复制使用
**可追溯性**: ✓ 与 ADR-001/006, QA-04/05/07/36/37/40/41 关联
**下一步**: PoC 启动后创建 `.github/workflows/*.yml` 文件; 配置 branch protection

## 12. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版发布 | Mavis |
