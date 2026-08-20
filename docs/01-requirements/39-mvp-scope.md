# §39. MVP Scope

> 📄 **来源**: `UAI-REQ-001 §39` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [38-kpi](38-kpi.md) | ➡️ 下一节: [40-out-of-scope](40-out-of-scope.md)

---


**MVP 必须支持的链路：**

Static Mesh → Geometry Feature Extraction → Topology Feature Extraction → Region Graph → Hierarchical Structural Decomposition → Graph / Vector Retrieval（最小子集）→ LLM Structural Hypothesis → Joint Candidate → Simple Physics Validation

**MVP 输入范围**：仅 Static Mesh（单一网格）。

**MVP 输出范围**：Structural Part Graph、Articulation Graph（简化版）、Joint Candidate（含 Confidence/Evidence）、Skeleton（基础 Bone/Hinge/Ball Joint 子集导出）、Validation Report（简化：Penetration/Stretching/Joint Instability 三项）。

**MVP 暂不强制**：

- Muscle / Cloth / Fluid 等高级形变系统
- Dynamic 3DGS 输入
- 全自动动画生成（Full Auto Animation）
- 完整 Retarget 系统
- 完整 DCC 集成
- Pattern/Rule Graph 的自动挖掘（MVP 可用人工/半自动初始化最小规则集，自动挖掘留待 V1）
