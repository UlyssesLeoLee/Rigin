# §14. CI/CD 与质量门禁工具

> 📄 **来源**: `UAI-TECH-001 §14` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [13-testing-toolchain](13-testing-toolchain.md) | ➡️ 下一节: [15-documentation-examples](15-documentation-examples.md)

---


> **本节摘要**: GitHub Actions (CI) + cargo 工具链 + pre-commit (本地)。

### GitHub Actions

> **选用** ✅

**版本范围**: `—`

**选型理由**:

1) 与 GitHub 仓集成; 2) 多 OS 矩阵 (ubuntu/macos/windows) 简单; 3) 大量 Rust 模板可复用。

**备选评估 (排除理由)**:

| 备选 | 排除理由 |
|---|---|
| GitLab CI | V1+ 评估, 适合自托管。 |
| Drone / Buildkite | 评估中, 适合复杂流水线。 |

**使用制约**: PR/merge/nightly/release 四档; 缓存 cargo target/; 多 OS 矩阵按需启用。

---

### cargo clippy / fmt

> **选用** ✅

**版本范围**: `rust stable`

**选型理由**:

1) 官方 linter + formatter, CI 必过 (-D warnings); 2) 与 rustc 同步升级。

**使用制约**: CI 必过: cargo clippy --all-targets -- -D warnings; cargo fmt --check。

---

### pre-commit (git hook)

> **选用** ✅

**版本范围**: `—`

**选型理由**:

1) 本地 pre-commit 跑 cargo fmt / clippy / 文档检查; 2) 减少 CI 反馈循环。

**使用制约**: .pre-commit-config.yaml; 在 Windows 需 WSL/Git Bash (或仅依赖 CI)。

---
