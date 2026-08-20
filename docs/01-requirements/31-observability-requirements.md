# §31. Observability Requirements

> 📄 **来源**: `UAI-REQ-001 §31` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [30-security-requirements](30-security-requirements.md) | ➡️ 下一节: [32-rust-constraints](32-rust-constraints.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-NFR-OBS-001 | 结构化日志 | 关键处理阶段（拆分、检索、推理、验证）须输出结构化日志，可关联到具体资产与假设 ID | MUST |
| UAI-NFR-OBS-002 | 可追溯的推理链 | 每个最终 Rig 结果须能追溯回其证据、假设、验证过程与（如有）人工修正 | MUST |
| UAI-NFR-OBS-003 | 指标采集 | 系统须能采集 §38 KPI 相关的评估指标数据 | SHOULD |

---
