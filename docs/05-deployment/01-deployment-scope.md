# §1. 部署范围与分级

> 📄 **来源**: `UAI-DEPLOY-001 §1` ([返回原文](../05-deployment/UAI-Deployment-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 部署方案书  
> ⬅️ 上一节: [00-document-mgmt](00-document-mgmt.md) | ➡️ 下一节: [02-runtime-environment](02-runtime-environment.md)

---


沿用需求 §28.3 的部署单元角色划分（Library/Process/Worker/Service/GPU Worker）与 §33 的"避免过早服务拆分"约束。本文档只定义 **PoC/MVP 阶段（Local-first）** 的部署方案；V1+ 云端/k3s 拓扑不在本文档范围内，仅在 §7 做方向性预留说明。

| 阶段 | 部署形态 | 状态 |
|---|---|---|
| PoC（最小闭环） | 单机单进程 + Mock Provider（进程内） | 本文档主要范围 |
| MVP（需求 §39） | 单机单进程 + 可切换真实/Mock Provider（本地或远程调用） | 本文档次要范围，标注差异点 |
| V1+ | 部分模块拆分为独立 Service/GPU Worker，可选 k3s | 仅方向性说明（§7），不展开设计 |

---
