# 附录 A. 输入/输出范围分级

> 📄 **来源**: `UAI-REQ-001 附录 A` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [44-future-expansion](44-future-expansion.md) | ➡️ 下一节: [45-traceability-matrix](45-traceability-matrix.md)

---


> 本附录承载 §13 输入数据需求 与 §14 输出数据需求 的分级明细。

### A.1 输入范围分级

| 输入类型 | 分级 |
|---|---|
| Static Mesh | MVP |
| Existing Skeleton（作为参考输入辅助验证） | V1 |
| Existing Animation | V1 |
| Physics Metadata（如密度/材质提示） | V1 |
| Multi Mesh | V1 |
| Point Cloud | V1 |
| Mesh Sequence | V1 |
| Video / Multi-view Video | Research → V1 |
| Mocap | Research → V1 |
| 3DGS（静态） | Research |
| Dynamic 3DGS | Research |

### A.2 输出范围分级

| 输出类型 | 分级 |
|---|---|
| Structural Part Graph | MVP |
| Articulation Graph（简化） | MVP |
| Joint / Joint Candidate | MVP |
| Confidence Data | MVP |
| Validation Report（简化三项） | MVP |
| Skeleton（基础子集） | MVP |
| Joint Axis / DOF / Range of Motion | V1 |
| Skinning Region / Skin Weights（生产级） | V1 |
| Universal Rig Graph（完整原语集） | V1 → Research |
| Physics Constraint（完整） | V1 |
| Retarget Mapping | Research → V1 |

---
