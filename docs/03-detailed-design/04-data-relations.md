# §4. 数据关系详细设计（UAI-DD-REL-*）

> 📄 **来源**: `UAI-DD-001 §4` ([返回原文](../03-detailed-design/UAI-Detailed-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 详细设计书  
> ⬅️ 上一节: [03-data-design](03-data-design.md) | ➡️ 下一节: [05-processing-sequence](05-processing-sequence.md)

---


在 `UAI-BD-001` §6.2 概念 ER 基础上细化基数与引用完整性方针：

| 关系 | 基数 | 完整性方针 |
|---|---|---|
| Asset → Region | 1:N | Region 必须归属唯一 Asset，Asset 删除（若支持）须级联标记 Region 为 orphaned，而非物理级联删除（保留审计） |
| Region ↔ Region（RelationEdge） | N:N | 边须携带 `relation_type` 枚举（CONNECTS/PART_OF/SYMMETRIC_WITH/MOVES_RELATIVE_TO/ATTACHED_VIA）与置信度分数 |
| Region → ArticulationHypothesis | 1:N | 一个 Region 可产生多个假设（主+备选） |
| ArticulationHypothesis → ValidationReport | 1:N | 一次假设可被多次验证（如重试不同 Motion Probe 参数） |
| ArticulationHypothesis → CorrectionRecord | 0..1:N | 允许多次修正迭代，保留全部历史（不覆盖） |
| Pattern ↔ ArticulationHypothesis | N:N | 引用关系，Pattern 删除（弃用）须转为 `deprecated` 状态而非物理删除，保证历史假设仍可追溯其曾经依据的 Pattern |

---
