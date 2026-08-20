# §34. Data Requirements

> 📄 **来源**: `UAI-REQ-001 §34` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [33-deployment-constraints](33-deployment-constraints.md) | ➡️ 下一节: [35-api-integration-requirements](35-api-integration-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-DATA-001 | 资产原始数据存储职责 | 原始 Mesh/点云/序列数据由文件存储或专用几何存储承载，不进入图数据库 | MUST |
| UAI-DATA-002 | 结构化证据的可持久化 | Structural Evidence 须可序列化并持久化，支持复现推理过程 | MUST |
| UAI-DATA-003 | 版本化数据契约 | Instance Graph / Experience Graph / Pattern Graph 的 Schema 须版本化，允许向后兼容演进 | SHOULD |
| UAI-DATA-004 | 数据保留策略 | Experience Graph 中的失败案例须有明确保留策略（不因存储成本被自动清除，除非显式归档） | SHOULD |
