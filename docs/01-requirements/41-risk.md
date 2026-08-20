# §41. Risk

> 📄 **来源**: `UAI-REQ-001 §41` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [40-out-of-scope](40-out-of-scope.md) | ➡️ 下一节: [42-open-issues](42-open-issues.md)

---


| ID | 风险 | 影响 | 应对方向 |
|---|---|---|---|
| R-01 | LLM 输出不稳定/幻觉，导致结构假设不可靠 | 高 | 强制物理验证闭环 + 多假设 + 置信度机制；DSL 边界隔离 LLM 与坐标计算 |
| R-02 | Topological Bottleneck 被误用为关节充分条件 | 高 | 明确规则约束（UAI-FR-TOP-006）+ 反例测试集 |
| R-03 | 图数据库退化为存储原始几何数据，导致性能与职责失焦 | 中 | 明确职责边界需求（UAI-FR-GRAPH-004）与设计评审 checkpoint |
| R-04 | Python AI 生态的开发便利性诱导核心逻辑迁移出 Rust | 高 | 架构约束条款（UAI-NFR-GEN-001~003）+ 代码审查门禁 |
| R-05 | MVP 范围蔓延（Scope Creep），一次性追求过多输入/输出类型 | 高 | 严格 MVP 边界（§39）+ 版本化路线图 |
| R-06 | 物理仿真验证成本过高，影响迭代速度 | 中 | 简化验证子集优先（MVP 三项），复杂验证延后至 V1 |
| R-07 | 未知类别泛化能力不足，实际表现接近模板匹配 | 高（研究风险） | 专设 KPI（Unknown Category Generalization）与专门测试集，作为核心创新验证点 |
| R-08 | Structural Grammar 规则集主观性强，缺乏客观校准 | 中 | 规则须关联 Pattern Graph 中的 Confidence/Support/Counterexample 数据驱动演化 |
| R-09 | 人机协作数据未被有效利用，学习闭环形同虚设 | 中 | 明确人工修正须写入 Experience Graph 并有 Pattern Mining 消费路径的验收标准 |
