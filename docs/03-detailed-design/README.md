# Universal Articulation Intelligence — 详细设计书 — 拆分索引

> 📄 **文档 ID**: `UAI-DD-001` &nbsp;|&nbsp; **版本**: v0.3
> 📁 **完整原文**: [`docs/03-detailed-design/UAI-Detailed-Design.md`](../03-detailed-design/UAI-Detailed-Design.md)（保留，作为单文件总览/PDF 来源）
> 📂 **本目录**: `03-detailed-design/` — 按 §N / Part 拆分为独立 md 文件

**文档目的**: 将基本设计的 13 个逻辑模块展开为内部构造、字段级数据结构、字段级接口契约、处理时序、算法方针、错误码体系。

## 本目录的补充 UAI 文档

| 文档 | 大小 | 说明 |
|---|---|---|
| [`UAI-API-Reference.md`](UAI-API-Reference.md) | 13.8 KB | 补充文档 |
| [`UAI-Class-Hierarchy-Design.md`](UAI-Class-Hierarchy-Design.md) | 17.5 KB | 补充文档 |
| [`UAI-Data-Dictionary.md`](UAI-Data-Dictionary.md) | 15.9 KB | 补充文档 |
| [`UAI-DB-Detailed-Design.md`](UAI-DB-Detailed-Design.md) | 13.3 KB | 补充文档 |
| [`UAI-Error-Code-Catalog.md`](UAI-Error-Code-Catalog.md) | 20.5 KB | 补充文档 |
| [`UAI-Log-Design.md`](UAI-Log-Design.md) | 11.1 KB | 补充文档 |
| [`UAI-Logic-Design.md`](UAI-Logic-Design.md) | 20.2 KB | 补充文档 |
| [`UAI-Program-Structure-Design.md`](UAI-Program-Structure-Design.md) | 13.3 KB | 补充文档 |

## 章节索引

| 章节引用 | 文件 | 摘要 |
|---|---|---|
| §0 | [`00-document-mgmt.md`](00-document-mgmt.md) | 文档管理信息（改订履历/承认体系/参照文档） |
| §1 | [`01-purpose-scope.md`](01-purpose-scope.md) | 文档目的与范围 |
| §2 | [`02-module-internal-design.md`](02-module-internal-design.md) | 模块内部设计 UAI-DD-MOD-001~013（13 个模块的内部组件/处理契约） |
| §3 | [`03-data-design.md`](03-data-design.md) | 数据详细设计 UAI-DD-DATA-*（字段级逻辑结构：InternalMesh/Evidence/Hypothesis/Validation/Correction/Pattern/ProcessingRun） |
| §4 | [`04-data-relations.md`](04-data-relations.md) | 数据关系详细设计 UAI-DD-REL-* |
| §5 | [`05-processing-sequence.md`](05-processing-sequence.md) | 处理时序详细设计 UAI-DD-SEQ-*（主时序 + 降级路径） |
| §6 | [`06-dsl-grammar.md`](06-dsl-grammar.md) | Structural DSL 详细语法设计 UAI-DD-DSL-*（EBNF） |
| §7 | [`07-algorithm-design.md`](07-algorithm-design.md) | 关键算法设计方针 UAI-DD-ALG-001~004（伪代码：Bottleneck 评分/拆分终止/多假设排序/Pattern 抽象） |
| §8 | [`08-interface-design.md`](08-interface-design.md) | 接口详细设计 UAI-DD-IF-*（字段级 Schema + Provider 抽象契约） |
| §9 | [`09-error-code-system.md`](09-error-code-system.md) | 错误码体系 UAI-ERRC-*（输入错误/内部失败/验证结果/降级通知） |
| §10 | [`10-non-functional-design.md`](10-non-functional-design.md) | 非功能详细设计 UAI-DD-NFR-*（并行/异步/可追溯/凭据隔离） |
| §11 | [`11-traceability-matrix.md`](11-traceability-matrix.md) | 需求/设计/详细设计三级追踪矩阵 |
| §11.5 | [`11.5-dcc-integration-design.md`](11.5-dcc-integration-design.md) | DCC 通用集成设计 UAI-DD-DCC-*（双通道：原生脚本 + RPA 兜底；USOP 抽象层） |
| §12 | [`12-terms.md`](12-terms.md) | 用语表 |
| §13 | [`13-self-review.md`](13-self-review.md) | 自审与三级文档交叉审核（含两轮交叉审核记录） |
| §14 | [`14-ipa-supplement.md`](14-ipa-supplement.md) | IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾） |

## 使用说明

- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。
- 若需查阅完整上下文，请打开 [`../03-detailed-design/UAI-Detailed-Design.md`](../03-detailed-design/UAI-Detailed-Design.md) 原文。
- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。
