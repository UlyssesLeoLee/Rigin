# §1. 目的

> 📄 **来源**: `UAI-IT-001 §1` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [00-document-mgmt](00-document-mgmt.md) | ➡️ 下一节: [02-scope](02-scope.md)

---


为 UAI Rust Core 模块间接口、跨模块数据流、Provider 集成、知识库集成、错误传播、端到端链路（不含完整 E2E）定义集成测试设计基线。集成测试位于单元测试（UAI-UT-001）与系统测试（UAI-ST-001）之间，关注"模块协作"而非"模块内部"或"完整业务场景"。

本文档依据日本 IPA 共通フレーム2013 (SLCP-JCF2013) 之「結合テスト过程」编制, 不描述测试代码实现, 只定义"模块间如何协作测试、合格标准"。

---
