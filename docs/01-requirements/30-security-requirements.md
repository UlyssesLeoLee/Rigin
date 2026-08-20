# §30. Security Requirements

> 📄 **来源**: `UAI-REQ-001 §30` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [29-performance-requirements](29-performance-requirements.md) | ➡️ 下一节: [31-observability-requirements](31-observability-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-NFR-SEC-001 | 输入校验 | 所有外部输入（资产文件、DSL 文本、API 请求）须在边界处校验，防止畸形数据导致崩溃或未定义行为 | MUST |
| UAI-NFR-SEC-002 | 密钥与凭据隔离 | LLM/云服务调用密钥须与核心领域数据隔离存储，不写入版本库或日志 | MUST |
| UAI-NFR-SEC-003 | 本地数据默认不外传 | Local-first 模式下，资产几何数据默认不应上传至外部服务，除非用户显式配置云端 LLM/服务 | MUST |
