# §6. Structural DSL 详细语法设计（UAI-DD-DSL-*，对应 UAI-BD-DSL-001~004）

> 📄 **来源**: `UAI-DD-001 §6` ([返回原文](../03-detailed-design/UAI-Detailed-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 详细设计书  
> ⬅️ 上一节: [05-processing-sequence](05-processing-sequence.md) | ➡️ 下一节: [07-algorithm-design](07-algorithm-design.md)

---


以 EBNF 概要描述（非实现代码，属语法规格）：

```
structure   := "STRUCTURE" identifier "{" part+ "}"
part        := "PART" identifier "{" part_attr* segment* joint* "}"
part_attr   := "role" ":" role_value
role_value  := "hub" | "appendage" | "trunk" | "extremity"
segment     := "SEGMENT" identifier
joint       := "JOINT" joint_type
joint_type  := "rotational" | "hinge" | "ball" | "slider" | "fixed"
```

设计约束：
- UAI-DD-DSL-005：每个 `part`/`joint` 节点在序列化时须携带 `source_rule_refs` 元数据（非核心语法但为必需扩展属性），保证编译后仍可追溯至 §2.4 GrammarRuleEngine 的触发规则（落实 UAI-FR-GRAM-002 端到端可解释性）。
- UAI-DD-DSL-006：DSL 语义校验须在编译前独立执行（`DslValidator`），区分"语法错误"（结构不合法）与"语义错误"（如 JOINT 出现在没有相邻 SEGMENT 的位置），两类错误须有不同错误码（见 §8）。

---
