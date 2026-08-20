# §14. 测试方针（结合レベル，Integration-level，UAI-BD-TEST-*）

> 📄 **来源**: `UAI-BD-001 §14` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [13-migration](13-migration.md) | ➡️ 下一节: [15-risk-design-response](15-risk-design-response.md)

---


- UAI-BD-TEST-001：模块 2/3（Geometry/Topology）须有独立于 Structural Decomposition 的单元级验证入口，满足需求 §15 验收标准"可独立测试"要求。
- UAI-BD-TEST-002：须构造"高 Bottleneck 但非关节"反例资产集合，作为模块 4 与模块 6 集成测试的回归用例（对应需求 UAI-FR-TOP-006、AC-02）。
- UAI-BD-TEST-003：端到端集成测试须覆盖 §8.1 全链路（Static Mesh 输入 → 最终 Rig 输出），作为 MVP 验收（对应需求 AC-08）的技术验证载体。
- UAI-BD-TEST-004：LLM/Physics/Vector/Graph 四类外部依赖须可替换为测试替身（Test Double/Mock），保证核心链路可在无外部服务条件下进行确定性回归测试。

具体测试用例设计、覆盖率目标留待详细设计/测试设计阶段。

---
