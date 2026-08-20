# §18. Structural DSL Requirements

> 📄 **来源**: `UAI-REQ-001 §18` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [17-decomposition-requirements](17-decomposition-requirements.md) | ➡️ 下一节: [19-graph-knowledge-requirements](19-graph-knowledge-requirements.md)

---


| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-FR-DSL-001 | 高层结构描述语言 | 系统须提供 Structural DSL，使 AI 输出高层结构描述而非直接骨骼坐标 | MUST |
| UAI-FR-DSL-002 | DSL 语义覆盖 | DSL 须能表达 PART、ROLE（如 hub）、SEGMENT、JOINT 类型等结构元素 | MUST |
| UAI-FR-DSL-003 | 确定性编译 | 系统须提供由 Rust 实现的确定性 Compiler，将 DSL 编译为 Structural Graph / Articulation Graph / Rig Graph / Skeleton / Constraints / Skinning Regions | MUST |
| UAI-FR-DSL-004 | DSL 与 LLM 解耦 | LLM 仅负责生成/选择 DSL 层描述，不直接生成最终坐标级 Rig 数据 | MUST |

业务意义：DSL 作为 LLM（不确定性系统）与 Compiler（确定性系统）之间的契约边界，使得"结构决策"可解释、可版本化、可回归测试，同时把坐标级精度计算交给确定性 Rust 代码，降低 LLM 数值幻觉风险。

---
