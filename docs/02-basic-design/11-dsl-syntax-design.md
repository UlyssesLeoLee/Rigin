# §11. Structural DSL 语法设计方针（UAI-BD-DSL-*，对应 UAI-FR-DSL-001~002）

> 📄 **来源**: `UAI-BD-001 §11` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [10-rust-constraints](10-rust-constraints.md) | ➡️ 下一节: [12-error-handling-design](12-error-handling-design.md)

---


> 仅给出语法层设计方向，不给出 Parser/Compiler 实现代码。

- UAI-BD-DSL-001：DSL 顶层结构为 `STRUCTURE <name> { PART ... }` 嵌套形式，PART 可嵌套 SEGMENT/JOINT 子元素。
- UAI-BD-DSL-002：PART 须支持 `role` 属性（如 `hub`、`appendage`），用于承载 Structural Grammar 中 Hub Rule 等规则的语义。
- UAI-BD-DSL-003：JOINT 元素须支持类型标注（如 `rotational`），作为 Rig Compiler 映射至 Universal Rig Graph 关节原语（Hinge/Ball Joint 等）的依据。
- UAI-BD-DSL-004：DSL 文本须可无损映射回其触发的 Structural Grammar 规则引用，保证 UAI-FR-GRAM-002（可解释性）在编译后依然可追溯。

---
