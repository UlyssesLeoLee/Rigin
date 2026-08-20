# §1. 目的

> 📄 **来源**: `UAI-TECH-001 §1` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [00-document-mgmt](00-document-mgmt.md) | ➡️ 下一节: [02-scope](02-scope.md)

---


为 UAI 系统补充专门的技术选型文档, 在 UAI-REQ-001 §32 / UAI-BD-001 §10 给出的 'Rust 核心 + Python 边界' 原则基础上, 给出具体的 crate 选型、能力方向、版本策略、风险评估与决策记录, 作为 PoC 阶段实装与 V1+ 演进的工程基线。

本文档依据日本 IPA 共通フレーム2013 (SLCP-JCF2013) 之「システム方式设计」+「ソフトウェア方式设计」编制, 是 UAI-REQ-001 §32 与 UAI-BD-001 §10 提出的'Rust 核心 + Python 边界'原则的工程化展开, 给出具体 crate 选型、能力方向、版本策略、风险评估与决策记录 (ADR), 作为 PoC 阶段实装与 V1+ 演进的工程基线。

---
