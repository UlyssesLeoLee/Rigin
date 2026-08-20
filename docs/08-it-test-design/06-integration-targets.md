# §6. 结合对象与集成点

> 📄 **来源**: `UAI-IT-001 §6` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [05-strategy](05-strategy.md) | ➡️ 下一节: [07-techniques](07-techniques.md)

---


### 6.1 与 UT/ST 的分工

| 维度 | 单元测试 (UAI-UT-001) | 集成测试 (本文档) | 系统测试 (UAI-ST-001) |
|---|---|---|---|
| 测试对象 | 模块内部函数 | 模块间接口 + 数据流 | 端到端业务场景 |
| Mock 范围 | 外部 Provider + 跨模块依赖 | 跨模块真实调用, 仅 Mock 外部 Provider | 全部真实 (含真实 Provider) |
| 失败定位 | 函数级 | 模块/接口级 | 场景/链路级 |
| 数量 | 170 条 | 92 条 | 38 场景 |
| 执行时间 | < 5 min (fast) | < 30 min | 小时级 |

### 6.2 集成点清单

| 编号 | 集成方向 | 接口契约 |
|---|---|---|
| IP-01 | Ingestion → Geometry | InternalMesh → GeometryEvidence |
| IP-02 | Ingestion → Topology | InternalMesh → TopologyEvidence + RegionAdjacency |
| IP-03 | Geometry+Topology → Decomposition | Evidence → Structural Part Graph |
| IP-04 | Decomposition → Retrieval | Region Vector → Similar Pattern |
| IP-05 | Retrieval + LLM Adapter → Hypothesis | Evidence + Pattern → DSL Hypotheses |
| IP-06 | Hypothesis → Rig Compiler | DSL → Universal Rig Graph |
| IP-07 | Rig → Physics | Universal Rig → ValidationReport |
| IP-08 | Physics + Rule + LLM → Confidence | 4 源 → ConfidenceData |
| IP-09 | Confidence → CLI | Data → CLI/HTTP Response |
| IP-10 | HIL → Experience → Learning | Correction → Experience → Pattern |
| IP-11 | DCC 集成层 (V1+) | USOP → DCC session |
| IP-12 | V1+ 新输入/输出 | Multi-type → Universal Rig (含 Soft) |

**关键集成点约束 (强)**:
- UAI-FR-TOP-006 (Bottleneck≠Joint) — IT-CASE-010 专门验证 (集成层级)
- UAI-FR-DSL-003 (编译确定性) — IT-CASE-041 专门验证 (编译失败不产部分 Rig)
- UAI-FR-AI-001 (严禁原始数据) — IT-CASE-032 专门验证 (EvidenceSummarizer 跨模块压缩)
- UAI-FR-PHY-008 (验证驱动修正) — IT-CASE-061 专门验证 (失败假设降权)
- UAI-FR-LEARN-002 (失败不丢弃) — IT-CASE-074 专门验证 (失败案例参与挖掘)

---
