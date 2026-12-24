# Universal Articulation Intelligence — 部署方案书 — 拆分索引

> 📄 **文档 ID**: `UAI-DEPLOY-001` &nbsp;|&nbsp; **版本**: v0.1
> 📁 **完整原文**: [`docs/05-deployment/UAI-Deployment-Plan.md`](../05-deployment/UAI-Deployment-Plan.md)（保留，作为单文件总览/PDF 来源）
> 📂 **本目录**: `05-deployment/` — 按 §N / Part 拆分为独立 md 文件

**文档目的**: 定义 PoC/MVP 阶段的运行环境、进程拓扑、配置管理、构建发布、监控运维方针。

## 本目录的补充 UAI 文档

| 文档 | 大小 | 说明 |
|---|---|---|
| [`UAI-Operations-Runbook.md`](UAI-Operations-Runbook.md) | 6.3 KB | 补充文档 |

## 章节索引

| 章节引用 | 文件 | 摘要 |
|---|---|---|
| §0 | [`00-document-mgmt.md`](00-document-mgmt.md) | 文档管理信息（改订履历/参照文档） |
| §1 | [`01-deployment-scope.md`](01-deployment-scope.md) | 部署范围与分级（PoC/MVP/V1+） |
| §2 | [`02-runtime-environment.md`](02-runtime-environment.md) | 运行环境需求 UAI-DEPLOY-ENV-*（OS/Rust/GPU/存储/网络） |
| §3 | [`03-process-topology.md`](03-process-topology.md) | 进程拓扑设计 UAI-DEPLOY-TOPO-*（PoC/MVP 拓扑图 + 数据存储简化） |
| §4 | [`04-build-release.md`](04-build-release.md) | 构建与发布流程 UAI-DEPLOY-BUILD-* |
| §5 | [`05-configuration.md`](05-configuration.md) | 配置管理 UAI-DEPLOY-CONF-*（Provider 切换 + 密钥隔离） |
| §6 | [`06-monitoring-ops.md`](06-monitoring-ops.md) | 监控与运维方针 UAI-DEPLOY-OPS-* |
| §7 | [`07-v1-reservation.md`](07-v1-reservation.md) | V1+ 方向性预留（不展开设计） |
| §8 | [`08-self-review.md`](08-self-review.md) | 自审 |
| §9 | [`09-ipa-supplement.md`](09-ipa-supplement.md) | IPA 合规补充（前提/制約/仮设/IPA 自评，追加于末尾） |

## 使用说明

- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。
- 若需查阅完整上下文，请打开 [`../05-deployment/UAI-Deployment-Plan.md`](../05-deployment/UAI-Deployment-Plan.md) 原文。
- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。
