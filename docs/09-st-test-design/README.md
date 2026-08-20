# Universal Articulation Intelligence — 系统测试设计书 — 拆分索引

> 📄 **文档 ID**: `UAI-ST-001` &nbsp;|&nbsp; **版本**: v0.1
> 📁 **完整原文**: [`docs/09-st-test-design/UAI-System-Test-Design.md`](../09-st-test-design/UAI-System-Test-Design.md)（保留，作为单文件总览/PDF 来源）
> 📂 **本目录**: `09-st-test-design/` — 按 §N / Part 拆分为独立 md 文件

**文档目的**: 为端到端业务场景、验收标准（AC-01~08）、非功能需求（性能/安全/兼容性/可用性）、V1+ 扩展（DCC/新输入/新输出）定义系统级测试设计基线。

## 章节索引

| 章节引用 | 文件 | 摘要 |
|---|---|---|
| §0 | [`00-document-mgmt.md`](00-document-mgmt.md) | 文档管理信息 |
| §1 | [`01-purpose.md`](01-purpose.md) | 目的 |
| §2 | [`02-scope.md`](02-scope.md) | 对象范围（in/out + Non-Goals） |
| §3 | [`03-terms.md`](03-terms.md) | 用语定义（业务场景/验收/KPI/降级/Soak/Chaos/Provider 切换回归等 7 条） |
| §4 | [`04-preconditions-constraints.md`](04-preconditions-constraints.md) | 前提条件·制约条件 |
| §5 | [`05-strategy.md`](05-strategy.md) | 测试策略 (系统) |
| §6 | [`06-business-scenarios.md`](06-business-scenarios.md) | 业务场景 (UC-01~09 + Journey A/B) |
| §7 | [`07-acceptance.md`](07-acceptance.md) | 验收测试 (AC-01~08, ★ Bottleneck≠Joint AC-02) |
| §8 | [`08-non-functional.md`](08-non-functional.md) | 非功能要件测试 (性能/安全/兼容性/可用性 4 子节) |
| §9 | [`09-degraded-paths.md`](09-degraded-paths.md) | 降级路径 E2E (LLM/Physics/Retrieval/DCC RPA) |
| §10 | [`10-environment.md`](10-environment.md) | 测试环境（含 UT/IT 分工 + 测试设施） |
| §11 | [`11-data.md`](11-data.md) | 测试数据 |
| §12 | [`12-acceptance-kpi.md`](12-acceptance-kpi.md) | 完了基准 (Acceptance Criteria / KPI 集成) |
| §13 | [`13-cicd.md`](13-cicd.md) | CI/CD 集成（PR/nightly/weekly/release 4 档） |
| §14 | [`14-traceability.md`](14-traceability.md) | 需求追踪矩阵（按场景类型/按需求/按 KPI） |
| §15 | [`15-self-review.md`](15-self-review.md) | 自评（IPA 合规检查） |

## 使用说明

- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。
- 若需查阅完整上下文，请打开 [`../09-st-test-design/UAI-System-Test-Design.md`](../09-st-test-design/UAI-System-Test-Design.md) 原文。
- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。
