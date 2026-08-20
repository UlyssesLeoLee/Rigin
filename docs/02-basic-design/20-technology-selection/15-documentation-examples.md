# §15. 文档与示例

> 📄 **来源**: `UAI-TECH-001 §15` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [14-cicd-quality-gates](14-cicd-quality-gates.md) | ➡️ 下一节: [16-dependency-management](16-dependency-management.md)

---


> **本节摘要**: rustdoc (官方) + mdBook (可选, 面向用户) + 仓库内 .md 文档。

### rustdoc (内置)

> **选用** ✅

**版本范围**: `—`

**选型理由**:

1) 官方文档生成; 2) cargo doc --no-deps; 3) CI 必过 doc tests (cargo test --doc)。

**使用制约**: 公共 API 须有 /// 注释; doc tests 覆盖关键用法。

---

### mdBook

> **备选 / V1+ 评估** ⏳

**版本范围**: `4.x (V1+ 评估)`

**选型理由**:

V1+ 评估, 面向 Artist/Rig Artist 的用户文档 (Quick Start / Tutorial / FAQ); PoC 阶段仓库内 .md 已足够。

**使用制约**: V1+ 评估; 与 UAI-DD-001 / UAI-DEPLOY-001 等设计文档协同。

---

---
