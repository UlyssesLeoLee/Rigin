# §2. 项目背景

> 📄 **来源**: `UAI-REQ-001 §2` ([返回原文](../01-requirements/UAI-Requirements-Definition.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 需求定义书  
> ⬅️ 上一节: [01-purpose](01-purpose.md) | ➡️ 下一节: [03-problem-definition](03-problem-definition.md)

---


传统 Auto-Rigging 工具的共同假设是：给定一个已知类别（人形、四足动物等）的网格，将预定义模板（Human Template、Dog Template 等）拟合到网格上，产出骨骼。这类方法本质上是**模板匹配**，无法处理：

- 未知类别的对象（怪物、AI 生成角色、非对称生物、混合机械结构、从未存在过的虚构对象）；
- 需要根据几何、拓扑、运动、物理证据**推导**其结构与关节关系的对象，而非查表；
- 结构可能不是传统骨骼形式（软体、腱、弹性链、程序化形变）的对象。

行业中同时缺少一个统一框架，把 Geometry、Topology、Motion、Semantics、Physics、历史结构经验综合起来，进行可解释、可验证、可自我修正的结构推理。
