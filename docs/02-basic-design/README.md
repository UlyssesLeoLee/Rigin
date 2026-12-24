# Universal Articulation Intelligence — 基本设计书 — 拆分索引

> 📄 **文档 ID**: `UAI-BD-001` &nbsp;|&nbsp; **版本**: v0.3
> 📁 **完整原文**: [`docs/02-basic-design/UAI-Basic-Design.md`](../02-basic-design/UAI-Basic-Design.md)（保留，作为单文件总览/PDF 来源）
> 📂 **本目录**: `02-basic-design/` — 按 §N / Part 拆分为独立 md 文件

**文档目的**: 基于需求定义转化为系统基本设计（外部设计）：模块划分、数据概念模型、接口契约、核心处理流程、非功能设计方针。

## 本目录的补充 UAI 文档

| 文档 | 大小 | 说明 |
|---|---|---|
| [`UAI-Architecture-Decision-Records.md`](UAI-Architecture-Decision-Records.md) | 12.2 KB | 补充文档 |
| [`UAI-Technology-Selection.md`](UAI-Technology-Selection.md) | 37.7 KB | 补充文档 |

## 章节索引

| 章节引用 | 文件 | 摘要 |
|---|---|---|
| §0 | [`00-document-mgmt.md`](00-document-mgmt.md) | 文档管理信息（改订履历/承认体系/参照文档） |
| §1 | [`01-purpose.md`](01-purpose.md) | 文档目的 |
| §2 | [`02-scope.md`](02-scope.md) | 基本设计范围与非目标 |
| §3 | [`03-system-summary.md`](03-system-summary.md) | 系统概要 |
| §4 | [`04-system-architecture.md`](04-system-architecture.md) | 系统构成设计 UAI-BD-ARC-*（逻辑构成图 + 13 个模块一览 + 配置方针） |
| §5 | [`05-function-design.md`](05-function-design.md) | 机能设计 UAI-BD-FUNC-*（13 个核心处理阶段：特征抽取/拆分/检索/推理/验证/解释/修正/学习/导出/校验等） |
| §6 | [`06-data-design.md`](06-data-design.md) | 数据设计 UAI-BD-DATA-*（概念模型/ER/职责边界/版本化） |
| §7 | [`07-external-interface.md`](07-external-interface.md) | 外部接口设计 UAI-BD-IF-*（资产提交/结果查询/修正提交/CLI/Provider 抽象） |
| §8 | [`08-processing-flow.md`](08-processing-flow.md) | 处理流程设计 UAI-BD-FLOW-*（主时序 + 失败/降级路径） |
| §9 | [`09-non-functional-design.md`](09-non-functional-design.md) | 非功能设计 UAI-BD-NFR-*（性能/可扩展/部署/安全/可观测） |
| §10 | [`10-rust-constraints.md`](10-rust-constraints.md) | Rust 技术约束落实 UAI-BD-RUST-* |
| §11 | [`11-dsl-syntax-design.md`](11-dsl-syntax-design.md) | Structural DSL 语法设计方针 UAI-BD-DSL-* |
| §12 | [`12-error-handling-design.md`](12-error-handling-design.md) | 错误处理设计 UAI-BD-ERR-* |
| §13 | [`13-migration.md`](13-migration.md) | 移行方针 Migration（Green-field） |
| §14 | [`14-test-policy.md`](14-test-policy.md) | 测试方针 UAI-BD-TEST-*（含 Bottleneck 反例集要求） |
| §15 | [`15-risk-design-response.md`](15-risk-design-response.md) | 风险与设计层应对 UAI-BD-RISK-* |
| §16 | [`16-terms.md`](16-terms.md) | 用语表 |
| §17 | [`17-traceability-matrix.md`](17-traceability-matrix.md) | 需求-设计追踪矩阵 |
| §18 | [`18-self-review.md`](18-self-review.md) | 自审 Self-Review |
| §19 | [`19-ipa-supplement.md`](19-ipa-supplement.md) | IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾） |

## 使用说明

- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。
- 若需查阅完整上下文，请打开 [`../02-basic-design/UAI-Basic-Design.md`](../02-basic-design/UAI-Basic-Design.md) 原文。
- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。
