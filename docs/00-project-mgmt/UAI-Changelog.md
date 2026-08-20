# Universal Articulation Intelligence — 变更日志 (Changelog)

> **文档 ID**: `UAI-CHANGELOG-001` &nbsp;|&nbsp; **版本**: v0.1
> **作成日**: 2026-08-20

**适用 IPA 过程**: 終結プロセス (Phase 148 振り返り) + 横切
**IPA 章节范围**: 4.14 終結 §3 振り返り

**本文档目的**: 记录 UAI 项目所有可交付件的版本变更历史，按 [Keep a Changelog 1.1](https://keepachangelog.com/) 规范组织，遵循 [语义化版本 (SemVer 2.0)](https://semver.org/lang/zh-CN/)。

**适用读者**: 全体项目参与者、客户方、用户

---

## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 本版 | 初版 (包含至今为止的文档版本历史) | Mavis |

### 0.2 承認

| 角色 | 状态 | 日期 |
|---|---|---|
| 项目负责人 | 草案 | — |
| 技术负责人 | 草案 | — |

### 0.3 参照文档

- **上游**: 全部 11 份 UAI 文档 (变更来源)
- **同阶**: `UAI-WORKFLOW-001` (阶段状态), `UAI-RISK-001` (风险状态)
- **下游**: 客户方 / 用户的版本同步

### 0.4 用語集位置

本文档专有术语见 §3；跨文档通用术语见 `UAI-REQ-001 §5 用語定義`。

### 0.5 适用范围

**适用**: UAI 项目全部可交付件 (12 份文档 + PoC 代码)
**不适用**: 内部草稿 / 临时笔记

---

## 1. 目的

为 UAI 项目提供:

1. **版本可追溯**: 每次变更都有记录
2. **语义化版本**: 主版本 (破坏性) / 次版本 (新功能) / 修订号 (修复)
3. **变更影响**: 明确哪些下游文档 / 代码需要同步更新
4. **可审计**: 历史变更可被审计和回溯

## 2. 对象范围

- 11 份 UAI 文档的版本历史
- PoC 代码仓库的 release 标签
- 客户方交付物版本

## 3. 用語定義

| 术语 | 含义 |
|---|---|
| **SemVer** | 语义化版本 (Semantic Versioning) |
| **MAJOR** | 主版本: 破坏性变更 (不向后兼容) |
| **MINOR** | 次版本: 新功能 (向后兼容) |
| **PATCH** | 修订号: Bug 修复 (向后兼容) |
| **Added** | 新增 |
| **Changed** | 变更 |
| **Deprecated** | 弃用 (将在未来移除) |
| **Removed** | 移除 |
| **Fixed** | 修复 |
| **Security** | 安全 |

## 4. 前提条件·制約条件

- **A-CHG-01**: 文档版本遵循 SemVer 2.0。
- **C-CHG-01**: 任何变更必须更新本文档 + 源文档的 `§0.1 改订履历`。
- **C-CHG-02**: 主版本变更须项目负责人批准。

---

## 5. 版本策略

| 阶段 | 版本号 | 含义 |
|---|---|---|
| 草案 | 0.0.x | 内部 draft, 频繁变更 |
| 内部评审 | 0.1.x | 已发布评审版, 接受反馈 |
| 客户方评审 | 0.5.0 | 客户方初步评审 |
| PoC 完成 | 0.9.0 | PoC 退出 (AC-01 通过) |
| 正式发布 | 1.0.0 | 首次正式发布 |
| 后续迭代 | x.y.z | SemVer |

---

## 6. 变更历史

### [Unreleased]

> 当前 draft, 等待 PoC 实施 + 反馈后整理

#### Planned

- PoC 实施: 13 模块 Rust 代码骨架
- PoC 实施: 170 UT + 92 IT + 38 ST 用例执行结果
- PoC 退出: AC-01 (结构证据生成) 验收
- 新增 `UAI-ADR-001` (本批) / `UAI-RISK-001` / `UAI-DICT-001` / `UAI-ERR-001` / `UAI-CODE-001` / `UAI-CICD-001` / `UAI-CHANGELOG-001` / `UAI-QA-001` / `UAI-OPS-001` / `UAI-MIG-001` / `UAI-INV-001`

---

### [0.5.0] - 2026-08-20

> 客户方初步评审版：完整 12 份文档 + 工作流总览 + 实施前 QA 清单

#### Added

- **新文档 (8 份)**:
  - `UAI-ADR-001` (架构决策记录, 6 项 ADR 已锁定)
  - `UAI-RISK-001` (风险登记册, 30 条风险)
  - `UAI-DICT-001` (数据字典, 8 类 30 类型)
  - `UAI-ERR-001` (错误码目录, 30+ 错误码, 6 大类)
  - `UAI-CODE-001` (编码规范, 9 大类 30+ 规则)
  - `UAI-CICD-001` (CI/CD 流水线规格, 4 触发器 + 8 阶段)
  - `UAI-CHANGELOG-001` (本文件)
- **工作流总览**:
  - `UAI-WORKFLOW-001` (15 大阶段 / 150 子阶段映射矩阵)
- **实施前 QA**:
  - `UAI-PREIMPL-QA-001` (50 项, 16P + 34D + 0✓)

#### Changed

- **README.md** 更新:
  - 增加"实施前 QA 清单"小节
  - 增加"项目工作流总览"小节
  - 目录树补充新文档
- **`UAI-TECH-001`** 拆分:
  - 6 项 ADR 抽出到独立 `UAI-ADR-001`
  - 风险抽出到独立 `UAI-RISK-001`
  - CI/CD 规格抽出到独立 `UAI-CICD-001`

#### Documentation

- 12 份 UAI 文档全部对齐 IPA 共通フレーム2013 (SLCP-JCF2013)
- 跨文档 §N 引用保持稳定
- 拆分目录 10 个, 拆分文件 191 个 + 1 个 README 索引

---

### [0.1.0] - 2026-08-19

> 内部评审版：核心 10 份设计文档

#### Added

- **需求与设计 (6 份)**:
  - `UAI-Requirements-Definition.md` (48.4KB, 48 章)
  - `UAI-Basic-Design.md` (39.2KB, 19 章)
  - `UAI-Detailed-Design.md` (52.3KB, 15 章)
  - `UAI-PoC-Development-Plan.md` (17.7KB, 10 章)
  - `UAI-Deployment-Plan.md` (14.2KB, 9 章)
  - `UAI-Mock-Test-Project-Design.md` (14.1KB, Part A/B/C)
- **测试设计 (3 份)**:
  - `UAI-Unit-Test-Design.md` (119.5KB, 16 章, 170 用例)
  - `UAI-Integration-Test-Design.md` (81.6KB, 16 章, 92 用例)
  - `UAI-System-Test-Design.md` (49.5KB, 16 章, 38 场景)
- **技术选型 (1 份)**:
  - `UAI-Technology-Selection.md` (38.5KB, 21 章, 6 ADR)

#### Documentation

- 全部 10 份文档 IPA 标准化 (头部 / 章节顺序 / 术语)
- 拆分 / 索引 / 标准化脚本 (`scripts/*.py`) 完整

---

### [0.0.1] - 2026-08-18

> 草案版：6 份核心文档初始版本

#### Added

- 6 份原始 UAI 文档初版 (未经 IPA 标准化)

---

## 7. 文档版本对照表

| 文档 | 当前版本 | 创建日期 | 状态 |
|---|---|---|---|
| UAI-Requirements-Definition | v0.1 | 2026-08-19 | ✅ 内部评审 |
| UAI-Basic-Design | v0.1 | 2026-08-19 | ✅ 内部评审 |
| UAI-Detailed-Design | v0.1 | 2026-08-19 | ✅ 内部评审 |
| UAI-PoC-Development-Plan | v0.1 | 2026-08-19 | ✅ 内部评审 |
| UAI-Deployment-Plan | v0.1 | 2026-08-19 | ✅ 内部评审 |
| UAI-Mock-Test-Project-Design | v0.1 | 2026-08-19 | ✅ 内部评审 |
| UAI-Unit-Test-Design | v0.1 | 2026-08-19 | ✅ 内部评审 |
| UAI-Integration-Test-Design | v0.1 | 2026-08-19 | ✅ 内部评审 |
| UAI-System-Test-Design | v0.1 | 2026-08-19 | ✅ 内部评审 |
| UAI-Technology-Selection | v0.1 | 2026-08-19 | ✅ 内部评审 |
| UAI-ADR-001 | v0.1 | 2026-08-20 | ✅ 内部评审 |
| UAI-RISK-001 | v0.1 | 2026-08-20 | ✅ 内部评审 |
| UAI-DICT-001 | v0.1 | 2026-08-20 | ✅ 内部评审 |
| UAI-ERR-001 | v0.1 | 2026-08-20 | ✅ 内部评审 |
| UAI-CODE-001 | v0.1 | 2026-08-20 | ✅ 内部评审 |
| UAI-CICD-001 | v0.1 | 2026-08-20 | ✅ 内部评审 |
| UAI-CHANGELOG-001 | v0.1 | 2026-08-20 | ✅ 内部评审 |
| UAI-WORKFLOW-001 | v0.1 | 2026-08-20 | ✅ 内部评审 |
| UAI-PREIMPL-QA-001 | v0.1 | 2026-08-19 | ✅ 内部评审 |

---

## 8. 变更影响矩阵

| 变更类型 | 影响范围 | 更新要求 |
|---|---|---|
| **需求变更** | REQ-001 → BD/DD/UT/IT/ST → 代码 | 6 份文档 + 代码同步 |
| **设计变更** | BD/DD → 代码 → UT/IT/ST | 3 份文档 + 代码 + 3 份测试 |
| **Bug 修复** | 代码 → 对应 UT | 代码 + UT |
| **ADR 新增** | TECH-001 + ADR-001 | 2 份文档 |
| **风险新增** | 源文档 + RISK-001 | 2 份文档 |
| **错误码新增** | ERR-001 + 对应模块代码 | 2 处 |

---

## 9. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：整合至今 0.0.1 / 0.1.0 / 0.5.0 三个版本 | Mavis |
