# §3. 系统概要

> 📄 **来源**: `UAI-BD-001 §3` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [02-scope](02-scope.md) | ➡️ 下一节: [04-system-architecture](04-system-architecture.md)

---


UAI 系统接收三维资产（MVP：Static Mesh）与可选运动证据，经由 Rust 核心运行时执行几何/拓扑特征抽取、层级化结构拆分、图/向量联合检索、LLM 结构推理（经 Structural DSL 中介）、物理验证闭环，最终产出 Universal Rig Graph 及其派生表示（Skeleton/Skinning/Constraints），并将处理过程与人工修正结果沉淀至三层知识图谱，形成自学习闭环。

---
