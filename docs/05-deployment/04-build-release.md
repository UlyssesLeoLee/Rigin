# §4. 构建与发布流程（UAI-DEPLOY-BUILD-*）

> 📄 **来源**: `UAI-DEPLOY-001 §4` ([返回原文](../05-deployment/UAI-Deployment-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 部署方案书  
> ⬅️ 上一节: [03-process-topology](03-process-topology.md) | ➡️ 下一节: [05-configuration](05-configuration.md)

---


| 编号 | 项目 | 方针 |
|---|---|---|
| UAI-DEPLOY-BUILD-001 | 构建产物 | 单一可执行文件（CLI），静态或最小动态依赖，便于本地分发 |
| UAI-DEPLOY-BUILD-002 | CI 构建门禁 | 每次提交须通过：编译检查、单元测试（对应 UAI-BD-TEST-001）、集成测试（对应 PoC 计划书 §5 退出准则对应的自动化用例） |
| UAI-DEPLOY-BUILD-003 | 版本标识 | 可执行文件须内嵌版本号与构建时间，便于 `ProcessingRun` 记录中标注产出版本（呼应 UAI-NFR-OBS-002 可追溯性） |
| UAI-DEPLOY-BUILD-004 | 发布物范围 | PoC 阶段不建立正式发布/分发渠道，构建产物仅供内部验证使用 |

---
