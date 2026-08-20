# §35. API / Integration Requirements

> 📄 **来源**: `UAI-REQ-001 §35` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [34-data-requirements](34-data-requirements.md) | ➡️ 下一节: [36-error-handling-requirements](36-error-handling-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-API-001 | 资产提交接口 | 系统须提供提交资产（含类型标注）并触发处理流程的接口能力 | MUST |
| UAI-API-002 | 结果查询接口 | 系统须提供查询处理结果（Structural Part Graph、Rig Graph、Confidence 数据）的接口能力 | MUST |
| UAI-API-003 | 人工修正提交接口 | 系统须提供提交人工修正并触发经验记录的接口能力 | MUST |
| UAI-API-004 | CLI 支持 | 系统须提供 CLI 形态以支持批处理与脚本化调用 | MUST（MVP） |
| UAI-API-005 | DCC 集成接口预留 | 需求阶段仅预留未来 DCC 插件对接的接口能力方向，不在 MVP 中实现 | COULD（Research/V1+） |
