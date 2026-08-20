# §2. 对象范围

> 📄 **来源**: `UAI-IT-001 §2` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [01-purpose](01-purpose.md) | ➡️ 下一节: [03-terms](03-terms.md)

---


### 2.1 范围内 (Scope-in)

- 13 个核心模块的相邻两两集成测试（UAI-DD-MOD-001↔002/003, 002↔004, 003↔004, 004↔005, 005↔007, 007↔008, 008↔009, 009↔010, 010↔013, 等）
- Provider 集成（LLM/Physics/Vector/Graph/DCC）的契约切换与一致性测试
- 跨模块数据结构传递（GeometryEvidence → TopologyEvidence → RegionGraph → PartGraph → ArticulationHypothesis → RigHypothesis → ValidationReport → ConfidenceData → CLI Response）
- 降级路径跨模块传播（LlmDegraded/PhysicsSkipped 在下游模块如何被识别和降权）
- Knowledge Graph 集成（Instance/Experience/Pattern Graph 的写入与查询）
- 端到端链路集成（CLI submit → result，模块 1-10 串联，但仅模块交互层面，不涉及真实业务场景）
- DCC 集成层（V1+）
- V1+ 新输入类型 + 新输出原语集成（Point Cloud/3DGS/Video/Mocap + Muscle/Tendon/Cable/Soft）

### 2.2 范围外 (Scope-out)

- 单元测试（见 UAI-UT-001）
- 端到端业务场景与验收测试（见 UAI-ST-001）
- 性能/负载/稳定性压测（见 UAI-ST-001）
- 安全渗透测试（见 UAI-ST-001）

### 2.3 非目标 (Non-Goals)

- 不重复单元测试范畴（模块内函数/结构体测试，见 UAI-UT-001）
- 不覆盖端到端 CLI/API 全链路业务场景（见 UAI-ST-001）
- 不锁定集成测试框架（test-harness / integration-test crate / 自建 harness，能力方向）
- 不包含性能压测（见 UAI-ST-001）

---
