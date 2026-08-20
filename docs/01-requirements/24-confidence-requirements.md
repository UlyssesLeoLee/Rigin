# §24. Confidence Requirements

> 📄 **来源**: `UAI-REQ-001 §24` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [23-rig-generation-requirements](23-rig-generation-requirements.md) | ➡️ 下一节: [25-human-in-loop-requirements](25-human-in-loop-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-CONF-001 | 结构化置信度输出 | 每个重要 AI 判断须返回 Confidence、Evidence、Alternative、Reason、Validation Result | MUST |
| UAI-FR-CONF-002 | 正负证据区分 | 置信度说明须区分支持证据（Positive Evidence）与不利证据（Negative Evidence） | MUST |
| UAI-FR-CONF-003 | 置信度可校准性 | 系统须支持对 Confidence Calibration 进行离线评估（预测置信度 vs 实际正确率） | SHOULD |
