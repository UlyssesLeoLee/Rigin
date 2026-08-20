# Universal Articulation Intelligence — 集成测试设计书 — 拆分索引

> 📄 **文档 ID**: `UAI-IT-001` &nbsp;|&nbsp; **版本**: v0.1
> 📁 **完整原文**: [`docs/08-it-test-design/UAI-Integration-Test-Design.md`](../08-it-test-design/UAI-Integration-Test-Design.md)（保留，作为单文件总览/PDF 来源）
> 📂 **本目录**: `08-it-test-design/` — 按 §N / Part 拆分为独立 md 文件

**文档目的**: 为模块间接口契约、跨模块数据流、Provider 集成、知识库集成、错误传播、端到端链路（不含完整 E2E）定义集成测试设计基线。

## 章节索引

| 章节引用 | 文件 | 摘要 |
|---|---|---|
| §0 | [`00-document-mgmt.md`](00-document-mgmt.md) | 文档管理信息 |
| §1 | [`01-purpose.md`](01-purpose.md) | 目的 |
| §2 | [`02-scope.md`](02-scope.md) | 对象范围（in/out + Non-Goals） |
| §3 | [`03-terms.md`](03-terms.md) | 用语定义（集成点/接口契约/数据流/降级传播/Provider 切换等 6 条） |
| §4 | [`04-preconditions-constraints.md`](04-preconditions-constraints.md) | 前提条件·制约条件 |
| §5 | [`05-strategy.md`](05-strategy.md) | 测试策略 (结合) |
| §6 | [`06-integration-targets.md`](06-integration-targets.md) | 结合对象与集成点（12 IP 清单 + UT/ST 分工） |
| §7 | [`07-techniques.md`](07-techniques.md) | 测试技法（8 种） |
| §8 | [`08-environment.md`](08-environment.md) | 测试环境（in-memory store / spy / schema 校验） |
| §9 | [`09-data.md`](09-data.md) | 测试数据 |
| §10 | [`10-test-cases.md`](10-test-cases.md) | 测试用例 (按集成点) - UAI-IT-CASE-001~092 |
| §11 | [`11-error-propagation.md`](11-error-propagation.md) | 错误传播专题（11 条源-终端传播路径） |
| §12 | [`12-acceptance.md`](12-acceptance.md) | 完了基准 (Acceptance Criteria / CI 必过/nightly/pre-release) |
| §13 | [`13-cicd.md`](13-cicd.md) | CI/CD 集成 |
| §14 | [`14-traceability.md`](14-traceability.md) | 需求追踪矩阵 |
| §15 | [`15-self-review.md`](15-self-review.md) | 自评（IPA 合规检查） |

## 使用说明

- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。
- 若需查阅完整上下文，请打开 [`../08-it-test-design/UAI-Integration-Test-Design.md`](../08-it-test-design/UAI-Integration-Test-Design.md) 原文。
- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。
