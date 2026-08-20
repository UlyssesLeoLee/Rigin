# §6. 监控与运维方针（UAI-DEPLOY-OPS-*，PoC 阶段简化版）

> 📄 **来源**: `UAI-DEPLOY-001 §6` ([返回原文](../05-deployment/UAI-Deployment-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 部署方案书  
> ⬅️ 上一节: [05-configuration](05-configuration.md) | ➡️ 下一节: [07-v1-reservation](07-v1-reservation.md)

---


| 编号 | 项目 | 方针 |
|---|---|---|
| UAI-DEPLOY-OPS-001 | 日志 | 结构化日志输出到本地文件/标准输出，落实 UAI-NFR-OBS-001；PoC 阶段不要求集中式日志收集 |
| UAI-DEPLOY-OPS-002 | 健康检查 | PoC 阶段为 CLI 形态，无需常驻健康检查端点；MVP 阶段若转为长驻进程，须提供最小健康检查接口 |
| UAI-DEPLOY-OPS-003 | 回滚方针 | PoC/MVP 阶段回滚等价于"切换回上一构建版本的可执行文件"，不涉及数据库迁移回滚（本阶段无真实数据库） |
| UAI-DEPLOY-OPS-004 | 故障响应 | 参照详细设计书 §5.2 降级路径与 §9 错误码体系（`UAI-ERRC-*`）；运维人员通过 `ProcessingRun.degraded_mode_flags` 与错误码定位问题类别 |

---
