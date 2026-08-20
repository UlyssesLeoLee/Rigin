# §17. Structural Decomposition Requirements

> 📄 **来源**: `UAI-REQ-001 §17` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [16-topology-requirements](16-topology-requirements.md) | ➡️ 下一节: [18-dsl-requirements](18-dsl-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-DEC-001 | 层级化递归拆分 | 系统须支持 Object → Major Part → Sub Part → Segment 的递归结构拆分 | MUST |
| UAI-FR-DEC-002 | 拆分终止判断 | 每一层拆分须显式判断"当前 Region 是否应继续拆分"，而非固定深度 | MUST |
| UAI-FR-DEC-003 | 非模板依赖 | 拆分逻辑不得仅依赖 Human/Dog/Robot 等预定义模板作为唯一判据 | MUST |
| UAI-FR-DEC-004 | 未知类别支持 | 系统须能对训练/规则库中未出现过的类别对象执行拆分（见 KPI: Unknown Category Generalization） | MUST |
| UAI-FR-GRAM-001 | Structural Grammar 规则集 | 系统须定义并应用 Bottleneck Rule、Motion Independence Rule、Deformation Continuity Rule、Symmetry Rule、Repetition Rule、Chain Rule、Hub Rule、Physics Override Rule 作为拆分/连接判据 | MUST |
| UAI-FR-GRAM-002 | 规则可解释性 | 每条拆分/连接决策须能追溯到触发它的具体 Grammar 规则与证据 | MUST |
| UAI-FR-GRAM-003 | 规则可扩展性 | Structural Grammar 规则集须可增量扩展，不要求重新设计核心拆分引擎 | SHOULD |
