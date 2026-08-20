# UAI Mock 测试项目设计书 — 拆分索引

> 📄 **文档 ID**: `UAI-MOCK-001` &nbsp;|&nbsp; **版本**: v0.1
> 📁 **完整原文**: [`docs/06-mock-testing/UAI-Mock-Test-Project-Design.md`](../06-mock-testing/UAI-Mock-Test-Project-Design.md)（保留，作为单文件总览/PDF 来源）
> 📂 **本目录**: `06-mock-testing/` — 按 §N / Part 拆分为独立 md 文件

**文档目的**: 为 PoC 最小闭环提供 Mock Provider（LLM/Physics/Vector/Graph）、测试资产集与集成测试规格的完整设计（需求/基本/详细三级合并为一份）。

## 章节索引

| 章节引用 | 文件 | 摘要 |
|---|---|---|
| §0 | [`00-document-mgmt.md`](00-document-mgmt.md) | 文档管理信息（改订履历 + 定位说明：非产品功能，真实 Provider 接入后应弃用） |
| Part A | [`part-a-requirements.md`](part-a-requirements.md) | Part A. 需求（UAI-MOCK-FR-001~006 + 验收标准） |
| Part B | [`part-b-basic-design.md`](part-b-basic-design.md) | Part B. 基本设计（系统构成 + 5 个模块 + 接口关系 + 测试资产规格 FIX-001~005） |
| Part C | [`part-c-detailed-design.md`](part-c-detailed-design.md) | Part C. 详细设计（MockLlmProvider/MockPhysicsProvider/MockVectorStore/ScenarioRunner + 错误码与断言区分） |
| 自审 | [`zz-self-review.md`](zz-self-review.md) | 自审（含 PoC EXIT-001~006 覆盖确认） |
| §1 | [`01-ipa-supplement.md`](01-ipa-supplement.md) | IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾） |

## 使用说明

- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。
- 若需查阅完整上下文，请打开 [`../06-mock-testing/UAI-Mock-Test-Project-Design.md`](../06-mock-testing/UAI-Mock-Test-Project-Design.md) 原文。
- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。
