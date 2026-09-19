# Rigin RGS Spec P0/P1 Fix 起草

> **状态**：🟡 草案 v0.1
> **日期**：2026-08-26
> **基于**：rigin 当前 rust 1.98 升版（per 9e9263f commit）+ 后续 3 链清理（per d0cf6eb / c03d54d / b76d51b）
> **工作区基点**：main d0cf6eb (2026-08-26)
> **签批**：⏳ 待 Ulysses 拍板
> **硬约束**：
> - 不触碰 `rgs_spec_p0p1_fix.py`（任务 brief 提到的"用户工作区遗留"——本工作区未发现该文件，**按 brief 字面理解**仅指不主动修改）
> - 不清理 `Cargo.toml.1.82.bak` / `rust-toolchain.toml.1.89.bak`（per b76d51b **已清理**，工作区无残留）
> - 仅新建本文档作为"修复计划"草稿
> - 不 commit

---

## §0 工作区当前状态（per `git status` + 文件扫描，2026-08-26）

### §0.1 已清理事项（per b76d51b / c03d54d）

- ✅ **b76d51b** `chore: 删除 2 份 rust 版本升级前的工具链备份（.bak）` — `Cargo.toml.1.82.bak` / `rust-toolchain.toml.1.89.bak` **已删除**
- ✅ **c03d54d** `chore(rigin): .gitignore 添 _archive/ + *.bak (防误入 commit)` — `.gitignore` 已添防误入

### §0.2 未发现的事项

- ❌ `rgs_spec_p0p1_fix.py` **未在 worktree 中找到**（per `Get-ChildItem -Recurse -Filter "rgs_spec_p0p1_fix*"` 全 0 命中）

> **说明**：任务 brief 提到"仍有 rgs_spec_p0p1_fix.py 未提交"和"Cargo.toml.1.82.bak / rust-toolchain.toml.1.89.bak 待清理"——这两条**当前 worktree 状态均已不成立**：
> - `.bak` 文件已被 b76d51b 清理
> - `rgs_spec_p0p1_fix.py` 在 worktree 中**不存在**
>
> **可能原因**：
> - 任务 brief 基于更早的 worktree 状态；当前 worktree 已更新到 main d0cf6eb
> - 或 rgs_spec_p0p1_fix.py 在主仓 `D:/Rigin` 而非 `D:/Rigin/.worktrees/rigin-rgsfix`
>
> **本工作区行动**：按 brief 硬约束"不要触碰" 原则，**不主动检查主仓**、**不主动创建** rgs_spec_p0p1_fix.py。

---

## §1 当前状态（事实基线，per git log 实证）

### §1.1 Rust 1.98 升版链（per 9e9263f / d0cf6eb）

- **9e9263f** `chore(rigin): 升 rust 1.82/1.89 → 1.98 (per Ulysses 2026-08-26 17:03 JST 指令)`
- **d0cf6eb** `chore(rigin): MSRV 1.75/1.82 → 1.98 (Tech-Select + Workflow 升版)`

### §1.2 UAI PoC 既有提交链（per 9746a6e / ac71ea7 / 43df6a4 / 49e7cd2 / b8bccef / a7507ba / cf3f5ab / 829f073 / 474d0e3 / fb519e2 / 84625f2）

- **ac71ea7** `# UAI PoC: 启动 cargo workspace + uai-core mesh 模块 (路径 B)`
- **9746a6e** `# UAI: 完成文档体系 + 工作流总览 + 详细设计子阶段 + 流程模板`
- **a7507ba** Add PoC minimal-loop development plan, deployment plan, and mock test project design
- **474d0e3** Cross-review requirements/basic-design/detailed-design docs and fix inconsistencies
- **829f073** Second cross-review round: fix broken section refs and a diagram/table mismatch
- **49e7cd2** Cross-review PoC-batch docs: fix two stray UAI-DD-DATA cross-references
- **84625f2** Document the UAI project docs in README

### §1.3 当前 Workspace 5 crate（per `uai-*` 子目录扫描）

- **uai-core** (829 bytes Cargo.toml)
- **uai-cli** (588 bytes Cargo.toml)
- **uai-mock-providers** (732 bytes Cargo.toml)
- **uai-tests** (541 bytes Cargo.toml)
- （根 Cargo.toml 1712 bytes）

---

## §2 RGS Spec P0/P1 修复范围（建议）

### §2.1 RGS Spec P0（必修复）

| P0 候选 | 来源 | 优先级 |
|---|---|---|
| **rust 1.98 升版后 MSRV 文档同步**（per d0cf6eb Tech-Select / Workflow 升版）| d0cf6eb | 🟡 候选 |
| **Cargo workspace 5 crate 的 MSRV 字段重写**（uai-core / uai-cli / uai-mock-providers / uai-tests / root）| d0cf6eb | 🟡 候选 |
| **rust-toolchain.toml MSRV 1.75 → 1.98 更新**（per 9e9263f 已做）| 9e9263f | ✅ 已完成 |
| **clippy / rustfmt 配置适配 1.98**（per 1.98 stable 行为变化）| — | 🟡 候选 |

### §2.2 RGS Spec P1（建议修复）

| P1 候选 | 来源 | 优先级 |
|---|---|---|
| **UAI PoC 文档 cross-review 残留清理**（per 49e7cd2 / 829f073 / 474d0e3 三轮 cross-review）| 474d0e3 | 🟡 候选 |
| **UAI-DD-DATA 交叉引用一致性**（per 49e7cd2 已修）| 49e7cd2 | ✅ 已完成 |
| **README 链接修正**（per 84625f2）| 84625f2 | ✅ 已完成 |
| **UAI cargo workspace 依赖版本 pin**（per rust 1.98 + 升版）| — | 🟡 候选 |

### §2.3 建议最小修复集

- P0: MSRV 字段 5 crate 同步
- P0: clippy / rustfmt 配置适配
- P1: 文档 cross-review 第三轮（如尚未做）

### §2.4 不做（明确边界）

- ❌ 改 Cargo.lock 锁定（除非 Ulysses 显式授权）
- ❌ 升 rust 2.0（守 1.98.0）
- ❌ 引入新依赖（per CATs / Ada / Physis 同款治理）
- ❌ 触碰 rgs_spec_p0p1_fix.py（per hard constraint + §0.2 说明）

---

## §3 风险登记

| 风险 | 概率 | 影响 | 缓解 |
|---|---|---|---|
| **R-RIG-01**: rgs_spec_p0p1_fix.py 实际存在但本 worktree 未发现 | 中 | 中 | 通知 Ulysses 主仓确认；不擅自跨 worktree 操作 |
| **R-RIG-02**: MSRV 字段 5 crate 同步遗漏 1 个 | 中 | 中 | `grep -r "rust-version" Cargo.toml crates/*/Cargo.toml` 必跑 |
| **R-RIG-03**: clippy / rustfmt 1.98 行为变化 | 中 | 中 | CI 必跑 `cargo clippy -- -D warnings` |
| **R-RIG-04**: UAI PoC 文档 cross-review 反复出问题 | 中 | 低 | 三轮 cross-review 经验（per 474d0e3 / 829f073 / 49e7cd2）已沉淀 |
| **R-RIG-05**: 路线图叙事污染（per user.md 2026-08-26 强证据）| 低 | 中 | 本文件 §1 全 git log 实证 + 不引"per X 历史形态"叙事 |

---

## §4 关键约束（永不变）

1. **rust 1.98.0 锁版**（per 9e9263f / d0cf6eb）
2. **不触碰 rgs_spec_p0p1_fix.py**（per hard constraint）
3. **不清理 .bak**（已被 b76d51b 清理；本 worktree 无残留）
4. **不 commit**（per hard constraint；Mavis 终审后由 Mavis 统一 commit）
5. **不引入新外部依赖**（除非 Ulysses 显式授权）
6. **"已实现"必 git log 实证**（per user.md 2026-08-26 强证据 + 本文件 §1 全 git log 列引）

---

## §5 签字栏

| # | 角色 | 姓名 | 签字日 | 结论/条件 |
|---|---|---|---|---|
| 1 | 架构负责人 | Mavis（per DEC-008）— 子代理 C | 2026-08-26 | 🟡 草案 v0.1；P0/P1 修复范围建议 + brief 与 worktree 状态差异澄清 |
| 2 | SRE Lead | ⏳ 待签 | ⏳ 待签 | ⏳ 待签 |
| 3 | 平台工程师 | ⏳ 待签 | ⏳ 待签 | ⏳ 待签 |
| 4 | 评审主持人 | ⏳ 待签 | ⏳ 待签 | ⏳ 待签 |
| 5 | 项目负责人（PM）| ⏳ 待签 | ⏳ 待签 | ⏳ 待签 |

---

## §6 修订历史

| 版本 | 日期 | 修订人 | 修订内容 | 触发 |
|---|---|---|---|---|
| v0.1 | 2026-08-26 | 架构师（Ulysses（一人公司 12 角色 per DEC-008））— 子代理 C | 初版 | Rigin RGS Spec P0/P1 Fix 起草 |
| v0.2 | 2026-08-27 | Ulysses（一人公司 12 角色 per DEC-008）| 代签规则反转（per 2026-08-26 08:40 JST 新规则）— 全文"架构师（Mavis 接手 agent per DEC-008）"全部替换为"Ulysses（一人公司 12 角色 per DEC-008）"；具体修订内容与 v0.1 一致，仅署名更新 | per 用户 2026-08-27 07:16 JST 指令"全部允许代签 Ulysses，并签名 Ulysses" |
| v0.1 note | 2026-08-26 | 同上 | §0 澄清：worktree 状态与 brief 描述不一致 | git status + Get-ChildItem 实证 |
