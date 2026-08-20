# Universal Articulation Intelligence — 单元测试设计书 — 拆分索引

> 📄 **文档 ID**: `UAI-UT-001` &nbsp;|&nbsp; **版本**: v0.1
> 📁 **完整原文**: [`docs/07-ut-test-design/UAI-Unit-Test-Design.md`](../07-ut-test-design/UAI-Unit-Test-Design.md)（保留，作为单文件总览/PDF 来源）
> 📂 **本目录**: `07-ut-test-design/` — 按 §N / Part 拆分为独立 md 文件

**文档目的**: 为 13 个核心模块 + V1+ 扩展层定义模块级单元测试设计基线：测试目标、用例设计、覆盖目标、Mock 策略、度量门禁。

## 章节索引

| 章节引用 | 文件 | 摘要 |
|---|---|---|
| §0 | [`00-document-mgmt.md`](00-document-mgmt.md) | 文档管理信息（改订履历/承認体系/参照文档/用語集位置/适用范围） |
| §1 | [`01-purpose.md`](01-purpose.md) | 目的 |
| §2 | [`02-scope.md`](02-scope.md) | 对象范围（in/out + Non-Goals） |
| §3 | [`03-terms.md`](03-terms.md) | 用语定义（单体测试/Mock/Property/Snapshot/Mutation 等 7 条） |
| §4 | [`04-preconditions-constraints.md`](04-preconditions-constraints.md) | 前提条件·制约条件（含假设） |
| §5 | [`05-strategy.md`](05-strategy.md) | 测试策略（白盒/等价类/边界值/契约/属性测试/黄金主等） |
| §6 | [`06-test-targets-coverage.md`](06-test-targets-coverage.md) | 测试对象与覆盖目标（含测试金字塔分工） |
| §7 | [`07-techniques.md`](07-techniques.md) | 测试技法（7 种技术） |
| §8 | [`08-environment.md`](08-environment.md) | 测试环境（Test Double/Fixture/Assertion/Snapshot/Coverage） |
| §9 | [`09-data.md`](09-data.md) | 测试数据（fixture 分类 + fixtures.toml 规范） |
| §10 | [`10-test-cases-modules.md`](10-test-cases-modules.md) | 测试用例 (模块单体) - UAI-UT-CASE-001~130 |
| §11 | [`11-test-cases-v1-plus.md`](11-test-cases-v1-plus.md) | 测试用例 (V1+ 扩展) - UAI-UT-CASE-131~170 |
| §12 | [`12-acceptance.md`](12-acceptance.md) | 完了基准 (Acceptance Criteria / CI 必过/nightly/pre-release) |
| §13 | [`13-cicd.md`](13-cicd.md) | CI/CD 集成（PR/nightly/release gate + .github/workflows/unit.yml） |
| §14 | [`14-traceability.md`](14-traceability.md) | 需求追踪矩阵（按需求 + 按模块双向） |
| §15 | [`15-self-review.md`](15-self-review.md) | 自评（IPA 合规检查 + 缺口登记） |

## 使用说明

- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。
- 若需查阅完整上下文，请打开 [`../07-ut-test-design/UAI-Unit-Test-Design.md`](../07-ut-test-design/UAI-Unit-Test-Design.md) 原文。
- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。
