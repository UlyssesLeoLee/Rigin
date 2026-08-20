# §23. Rig Generation Requirements

> 📄 **来源**: `UAI-REQ-001 §23` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [22-physics-validation-requirements](22-physics-validation-requirements.md) | ➡️ 下一节: [24-confidence-requirements](24-confidence-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-RIG-001 | Universal Rig Graph 表示 | 系统须提供能够抽象 Bone、Rigid、Hinge、Ball Joint、Slider、Spring、Muscle、Tendon、Cable、Elastic Chain、Soft Structure、Procedural Deformation 的统一图表示 | MUST（MVP 覆盖 Bone/Rigid/Hinge/Ball Joint 子集，其余 V1/Research，见 附录 A.2） |
| UAI-FR-RIG-002 | 非默认骨骼假设 | 系统不得默认所有对象必须输出传统 Skeleton；Skeleton 为 Universal Rig 的一种导出形式 | MUST |
| UAI-FR-RIG-003 | Skeleton 导出 | 系统须能将 Universal Rig Graph 导出为传统 Skeleton + Joint + Axis + DOF + Range of Motion 表示 | MUST |
| UAI-FR-RIG-004 | Skinning 区域与权重 | 系统须能产出 Skinning Region 划分与 Skin Weights（MVP 可用简化算法） | SHOULD（MVP 简化版，V1 生产级） |
| UAI-FR-RIG-005 | 物理约束导出 | 系统须能导出 Physics Constraint 描述 | SHOULD |
| UAI-FR-RIG-006 | Retarget 映射 | 系统须能产出 Retarget Mapping | COULD（V1/Research） |
