# §7. 后续路线（超出最小闭环范围，仅作路线标注，非本计划承诺范围）

> 📄 **来源**: `UAI-POC-001 §7` ([返回原文](../04-poc-plan/UAI-PoC-Development-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — PoC 最小闭环开发计划书  
> ⬅️ 上一节: [06-team-resources](06-team-resources.md) | ➡️ 下一节: [08-risk](08-risk.md)

---


最小闭环完成后，建议按以下顺序推进（具体范围与验收标准留待各自阶段的计划文档）：

1. 真实 Provider 逐一替换 Mock（建议顺序：Vector/Graph → LLM → Physics，从低风险到高风险）。
2. 补全需求 §39 MVP 范围中被本轮排除的部分（Human-in-the-loop、Learning Loop、API Gateway 网络层）。
3. 补全需求定义书附录 A 中标注为 V1 的输入/输出类型。
4. 视核心研究风险（R-01/R-07，需求 §41）验证结果决定是否继续投入详细设计书 §11.5 的 DCC/RPA 集成层。

---
