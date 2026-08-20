# §2. 运行环境需求（UAI-DEPLOY-ENV-*）

> 📄 **来源**: `UAI-DEPLOY-001 §2` ([返回原文](../05-deployment/UAI-Deployment-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 部署方案书  
> ⬅️ 上一节: [01-deployment-scope](01-deployment-scope.md) | ➡️ 下一节: [03-process-topology](03-process-topology.md)

---


| 编号 | 项目 | 要求 |
|---|---|---|
| UAI-DEPLOY-ENV-001 | 操作系统 | 主流 Linux 发行版（x86_64/aarch64）为首要目标；macOS/Windows 作为开发环境支持，非本阶段部署验证目标 |
| UAI-DEPLOY-ENV-002 | Rust 工具链 | 稳定版 Rust（具体最低版本留待实装时依据所选 crate 依赖确定，不在本文档锁定） |
| UAI-DEPLOY-ENV-003 | GPU（可选） | PoC 阶段不要求 GPU（Mock Physics/几何计算走 CPU 路径）；预留 GPU 抽象接口以便 V1+ 启用 |
| UAI-DEPLOY-ENV-004 | 存储 | 本地文件系统用于原始 Mesh/资产存储；Graph/Vector Store 的 PoC 阶段实现方式见 §3.3 |
| UAI-DEPLOY-ENV-005 | 网络 | PoC 阶段默认不要求出网；仅当配置切换为真实云端 LLM Provider 时才需要出网权限（对应需求 UAI-NFR-SEC-003） |

---
