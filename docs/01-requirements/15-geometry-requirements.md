# §15. Geometry Requirements

> 📄 **来源**: `UAI-REQ-001 §15` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [14-output-requirements](14-output-requirements.md) | ➡️ 下一节: [16-topology-requirements](16-topology-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-GEO-001 | 曲率特征抽取 | 系统须能计算网格表面曲率（Curvature）分布作为结构证据输入 | MUST |
| UAI-FR-GEO-002 | 厚度/体积特征抽取 | 系统须能估计局部厚度（Thickness）与体积（Volume）分布 | MUST |
| UAI-FR-GEO-003 | 形状与伸长度特征 | 系统须能计算 Elongation、Shape 描述子，用于识别"肢体状"结构 | MUST |
| UAI-FR-GEO-004 | 对称性检测 | 系统须能检测部件间的 Symmetry 关系 | SHOULD |
| UAI-FR-GEO-005 | 空间关系与测地距离 | 系统须能计算 Spatial Relation 与 Geodesic Distance 作为区域邻接证据 | MUST |
| UAI-FR-GEO-006 | 中轴/骨架结构提取 | 系统须能提取 Medial Structure（中轴面/骨架线）辅助结构分解 | SHOULD |

验收标准：以上特征须以结构化 Structural Evidence 形式输出，且可独立于 Topology 模块单独测试（见 §46.1 自审「Geometry 与 Topology 是否真正分离」一项）。
