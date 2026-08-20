# §7. V1+ 方向性预留（不展开设计，仅标注）

> 📄 **来源**: `UAI-DEPLOY-001 §7` ([返回原文](../05-deployment/UAI-Deployment-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 部署方案书  
> ⬅️ 上一节: [06-monitoring-ops](06-monitoring-ops.md) | ➡️ 下一节: [08-self-review](08-self-review.md)

---


- 模块 5（Retrieval）、7（LLM Adapter）、9（Physics）可拆分为独立 Service，经网络接口调用，具体协议（REST/gRPC）留待届时选型（呼应需求 UAI-NFR-DEPLOY-004，避免本阶段过早决定）。
- 引入真实 Graph/Vector 数据库产品后，§3.3 的本地文件模拟方案将被替换，需另行制定数据迁移方案（对应基本设计书 §13 移行方针的实际触发时机）。
- 云端/k3s 部署（需求 UAI-NFR-DEPLOY-002）的拓扑、弹性伸缩、多租户等设计留待专门的 V1 部署方案书，不在本文档预先设计。

---
