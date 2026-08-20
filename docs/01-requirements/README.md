# Universal Articulation Intelligence — 需求定义书 — 拆分索引

> 📄 **文档 ID**: `UAI-REQ-001` &nbsp;|&nbsp; **版本**: v0.3
> 📁 **完整原文**: [`docs/01-requirements/UAI-Requirements-Definition.md`](../01-requirements/UAI-Requirements-Definition.md)（保留，作为单文件总览/PDF 来源）
> 📂 **本目录**: `01-requirements/` — 按 §N / Part 拆分为独立 md 文件

**文档目的**: 定义系统正式需求边界，提供完整、可追踪、可验收的需求基线。

## 章节索引

| 章节引用 | 文件 | 摘要 |
|---|---|---|
| §0 | [`00-document-mgmt.md`](00-document-mgmt.md) | 文档管理信息（改订履历/承認体系/参照文档/用語集位置/适用范围） |
| §1 | [`01-purpose.md`](01-purpose.md) | 文档目的 |
| §2 | [`02-background.md`](02-background.md) | 项目背景 |
| §3 | [`03-problem-definition.md`](03-problem-definition.md) | 问题定义 |
| §4 | [`04-vision.md`](04-vision.md) | 产品愿景 |
| §5 | [`05-terms.md`](05-terms.md) | 术语定义 |
| §6 | [`06-goals.md`](06-goals.md) | 项目目标（G1~G8） |
| §7 | [`07-non-goals.md`](07-non-goals.md) | 非目标（Non-Goals） |
| §8 | [`08-stakeholders.md`](08-stakeholders.md) | Stakeholder 利益相关方 |
| §9 | [`09-core-users.md`](09-core-users.md) | 核心用户 |
| §10 | [`10-user-journey.md`](10-user-journey.md) | User Journey（示例 A/B） |
| §11 | [`11-use-cases.md`](11-use-cases.md) | Use Case 列表（UC-01~UC-09） |
| §12 | [`12-system-boundary.md`](12-system-boundary.md) | 系统边界（系统内/外/排除） |
| §13 | [`13-input-requirements.md`](13-input-requirements.md) | 输入数据需求（见附录 A.1） |
| §14 | [`14-output-requirements.md`](14-output-requirements.md) | 输出数据需求（见附录 A.2） |
| §15 | [`15-geometry-requirements.md`](15-geometry-requirements.md) | Geometry Requirements（UAI-FR-GEO-001~006） |
| §16 | [`16-topology-requirements.md`](16-topology-requirements.md) | Topology Requirements（UAI-FR-TOP-001~006，含 Bottleneck≠Joint 约束） |
| §17 | [`17-decomposition-requirements.md`](17-decomposition-requirements.md) | Structural Decomposition & Grammar Requirements（UAI-FR-DEC/GRAM） |
| §18 | [`18-dsl-requirements.md`](18-dsl-requirements.md) | Structural DSL Requirements（UAI-FR-DSL-001~004） |
| §19 | [`19-graph-knowledge-requirements.md`](19-graph-knowledge-requirements.md) | Graph Knowledge Requirements（UAI-FR-GRAPH-001~005） |
| §20 | [`20-vector-retrieval-requirements.md`](20-vector-retrieval-requirements.md) | Vector Retrieval Requirements（UAI-FR-VEC-001~004） |
| §21 | [`21-llm-reasoning-requirements.md`](21-llm-reasoning-requirements.md) | LLM Reasoning Requirements（UAI-FR-AI-001~006） |
| §22 | [`22-physics-validation-requirements.md`](22-physics-validation-requirements.md) | Physics Validation Requirements（UAI-FR-PHY-001~009） |
| §23 | [`23-rig-generation-requirements.md`](23-rig-generation-requirements.md) | Rig Generation Requirements（UAI-FR-RIG-001~006） |
| §24 | [`24-confidence-requirements.md`](24-confidence-requirements.md) | Confidence Requirements（UAI-FR-CONF-001~003） |
| §25 | [`25-human-in-loop-requirements.md`](25-human-in-loop-requirements.md) | Human-in-the-loop Requirements（UAI-FR-HIL-001~005） |
| §26 | [`26-learning-loop-requirements.md`](26-learning-loop-requirements.md) | Learning Loop Requirements（UAI-FR-LEARN-001~003） |
| §27 | [`27-functional-summary.md`](27-functional-summary.md) | Functional Requirements 汇总（交叉索引） |
| §28 | [`28-non-functional-requirements.md`](28-non-functional-requirements.md) | Non-functional Requirements 通用/可扩展/部署（UAI-NFR-GEN/EXT/DEPLOY） |
| §29 | [`29-performance-requirements.md`](29-performance-requirements.md) | Performance Requirements（UAI-NFR-PERF-001~005） |
| §30 | [`30-security-requirements.md`](30-security-requirements.md) | Security Requirements（UAI-NFR-SEC-001~003） |
| §31 | [`31-observability-requirements.md`](31-observability-requirements.md) | Observability Requirements（UAI-NFR-OBS-001~003） |
| §32 | [`32-rust-constraints.md`](32-rust-constraints.md) | Rust Technical Constraints（UAI-NFR-RUST-001~003） |
| §33 | [`33-deployment-constraints.md`](33-deployment-constraints.md) | Deployment Constraints（UAI-NFR-DEPLOY-004） |
| §34 | [`34-data-requirements.md`](34-data-requirements.md) | Data Requirements（UAI-DATA-001~004） |
| §35 | [`35-api-integration-requirements.md`](35-api-integration-requirements.md) | API/Integration Requirements（UAI-API-001~005，含 DCC 预留） |
| §36 | [`36-error-handling-requirements.md`](36-error-handling-requirements.md) | Error Handling Requirements（UAI-ERR-001~003） |
| §37 | [`37-acceptance-criteria.md`](37-acceptance-criteria.md) | Acceptance Criteria 总体（AC-01~AC-08） |
| §38 | [`38-kpi.md`](38-kpi.md) | KPI（结构拆分/关节/物理/商业等 13 项） |
| §39 | [`39-mvp-scope.md`](39-mvp-scope.md) | MVP Scope（最小可释放范围） |
| §40 | [`40-out-of-scope.md`](40-out-of-scope.md) | Out of Scope（阶段/文档整体） |
| §41 | [`41-risk.md`](41-risk.md) | Risk（R-01~R-09） |
| §42 | [`42-open-issues.md`](42-open-issues.md) | Open Issues（OI-01~OI-05） |
| §43 | [`43-assumptions.md`](43-assumptions.md) | Assumptions（A-01~A-04） |
| §44 | [`44-future-expansion.md`](44-future-expansion.md) | Future Expansion |
| 附录 A | [`appendix-a-io-scope.md`](appendix-a-io-scope.md) | 附录 A. 输入/输出范围分级（A.1 输入分级 / A.2 输出分级） |
| §45 | [`45-traceability-matrix.md`](45-traceability-matrix.md) | Requirement Traceability Matrix（需求 ↔ UC/KPI/Risk 追踪） |
| §46 | [`46-self-review.md`](46-self-review.md) | 需求成熟度评估 Self-Review（含 IPA 标准符合性自审） |
| §47 | [`47-ipa-supplement.md`](47-ipa-supplement.md) | IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾避免破坏交叉引用） |

## 使用说明

- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。
- 若需查阅完整上下文，请打开 [`../01-requirements/UAI-Requirements-Definition.md`](../01-requirements/UAI-Requirements-Definition.md) 原文。
- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。
