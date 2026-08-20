# §0. 文档管理信息

> 📄 **来源**: `UAI-MOCK-001 §0` ([返回原文](../06-mock-testing/UAI-Mock-Test-Project-Design.md))  
> 📑 **所属文档**: UAI Mock 测试项目设计书  
> ⬅️ 上一节: [00-document-mgmt](00-document-mgmt.md) | ➡️ 下一节: [part-a-requirements](part-a-requirements.md)

---


### 0.1 改订履历

| 版本 | 日期 | 变更内容 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-18 | 初版发布 | AI Research / Architecture |

### 0.2 定位说明

Mock 测试项目**不是**产品功能的一部分，不会随产品发布。它的唯一目的是：在真实 LLM/Physics/Vector/Graph Provider 尚未接入之前，让 UAI 核心闭环（详细设计书 §5.1 主时序）可以被端到端运行、验证与回归测试。所有 Mock 组件在真实 Provider 接入后应被弃用而非长期维护为生产路径。

---
