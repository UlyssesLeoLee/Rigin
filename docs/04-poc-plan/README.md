# Universal Articulation Intelligence — PoC 最小闭环开发计划书 — 拆分索引

> 📄 **文档 ID**: `UAI-POC-001` &nbsp;|&nbsp; **版本**: v0.1
> 📁 **完整原文**: [`docs/04-poc-plan/UAI-PoC-Development-Plan.md`](../04-poc-plan/UAI-PoC-Development-Plan.md)（保留，作为单文件总览/PDF 来源）
> 📂 **本目录**: `04-poc-plan/` — 按 §N / Part 拆分为独立 md 文件

**文档目的**: 定义 MVP 最小闭环的开发范围、任务分解、里程碑、退出准则，作为 PoC 阶段的执行依据。

## 本目录的补充 UAI 文档

| 文档 | 大小 | 说明 |
|---|---|---|
| [`UAI-CI-CD-Pipeline.md`](UAI-CI-CD-Pipeline.md) | 10.7 KB | 补充文档 |
| [`UAI-Coding-Standards.md`](UAI-Coding-Standards.md) | 11.9 KB | 补充文档 |
| [`UAI-Pre-Implementation-QA.md`](UAI-Pre-Implementation-QA.md) | 17.9 KB | 补充文档 |

## 章节索引

| 章节引用 | 文件 | 摘要 |
|---|---|---|
| §0 | [`00-document-mgmt.md`](00-document-mgmt.md) | 文档管理信息（改订履历/承认体系/参照文档） |
| §1 | [`01-purpose-policy.md`](01-purpose-policy.md) | 目的与基本方针（最小闭环 ⊂ MVP） |
| §2 | [`02-scope-definition.md`](02-scope-definition.md) | 最小闭环范围定义 UAI-POC-SCOPE-*（范围内/外，与 MVP 差异说明） |
| §3 | [`03-wbs.md`](03-wbs.md) | 工作分解结构 WBS UAI-POC-WBS-001~015（含依赖与可并行段） |
| §4 | [`04-milestones.md`](04-milestones.md) | 里程碑 M1~M6 UAI-POC-MS-* |
| §5 | [`05-exit-criteria.md`](05-exit-criteria.md) | 退出准则 UAI-POC-EXIT-001~008（含 Bottleneck≠Joint 反例验证） |
| §6 | [`06-team-resources.md`](06-team-resources.md) | 团队与资源假设 UAI-POC-RES-* |
| §7 | [`07-followup-roadmap.md`](07-followup-roadmap.md) | 后续路线（真实 Provider 替换顺序等） |
| §8 | [`08-risk.md`](08-risk.md) | 风险 UAI-POC-RISK-001~003 |
| §9 | [`09-self-review.md`](09-self-review.md) | 自审 |
| §10 | [`10-ipa-supplement.md`](10-ipa-supplement.md) | IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾） |

## 使用说明

- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。
- 若需查阅完整上下文，请打开 [`../04-poc-plan/UAI-PoC-Development-Plan.md`](../04-poc-plan/UAI-PoC-Development-Plan.md) 原文。
- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。
