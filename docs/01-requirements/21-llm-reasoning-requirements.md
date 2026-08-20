# §21. LLM Reasoning Requirements

> 📄 **来源**: `UAI-REQ-001 §21` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [20-vector-retrieval-requirements](20-vector-retrieval-requirements.md) | ➡️ 下一节: [22-physics-validation-requirements](22-physics-validation-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-AI-001 | 输入为 Structural Evidence | LLM 输入须为结构化 Structural Evidence（几何/拓扑/运动/物理摘要 + 历史相似度），禁止直接输入原始顶点/百万级几何数据 | MUST |
| UAI-FR-AI-002 | 角色限定为结构推理者 | LLM 职责限定为 Evidence → Rule Selection → Structural Hypothesis → Alternative Hypothesis → Confidence，不承担 Geometry Engine 职责 | MUST |
| UAI-FR-AI-003 | 多假设输出 | LLM/推理层须输出至少一个主假设与至少一个备选假设（Alternative Hypothesis） | MUST |
| UAI-FR-AI-004 | 可解释输出 | 每个假设须附带触发它的证据列表与规则引用 | MUST |
| UAI-FR-AI-005 | LLM Provider 可替换 | LLM 推理层须通过抽象接口调用，不得与具体厂商 API 强绑定在核心领域逻辑中 | MUST |
| UAI-FR-AI-006 | 禁止默认正确假设 | 系统不得假设 LLM 输出默认正确；所有输出须经后续物理验证或规则校验 | MUST |
