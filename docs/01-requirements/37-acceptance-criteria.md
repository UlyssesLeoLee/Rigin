# §37. Acceptance Criteria（总体）

> 📄 **来源**: `UAI-REQ-001 §37` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [36-error-handling-requirements](36-error-handling-requirements.md) | ➡️ 下一节: [38-kpi](38-kpi.md)

---


系统级验收标准（细则见各需求条目及 §44 追踪矩阵）：

1. AC-01：对至少一个训练库外的未知类别资产，系统能产出非空 Structural Part Graph 与至少一个 Articulation Hypothesis。
2. AC-02：对存在 Topological Bottleneck 但已知非关节的构造测试用例，系统不得将其误判为 Joint（结合其他证据后置信度应显著低于真实关节案例）。
3. AC-03：每个输出的 Joint Candidate 均附带 Confidence、Evidence、Alternative。
4. AC-04：至少 60%（MVP 目标，具体数值随基准调整）的 Rig Hypothesis 能通过基础 Physics Validation（无严重穿透/关节失稳）。
5. AC-05：人工修正可被提交、存储，并可在 Experience Graph 中查询到。
6. AC-06：核心领域逻辑代码（几何/拓扑/图/DSL/Compiler/验证协调）以 Rust 实现，Python 代码（如有）仅存在于隔离的 AI Adapter 层，可通过代码审查验证。
7. AC-07：失败案例在系统中可查询，不因处理失败而被丢弃。
8. AC-08：MVP 全链路（Static Mesh → Geometry/Topology 特征 → Region Graph → 层级拆分 → 检索 → LLM 假设 → Joint Candidate → 简化物理验证）可端到端跑通并产出结果。
