# §5. 配置管理（UAI-DEPLOY-CONF-*）

> 📄 **来源**: `UAI-DEPLOY-001 §5` ([返回原文](../05-deployment/UAI-Deployment-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 部署方案书  
> ⬅️ 上一节: [04-build-release](04-build-release.md) | ➡️ 下一节: [06-monitoring-ops](06-monitoring-ops.md)

---


### 5.1 Provider 切换配置

落实 UAI-BD-001 §7.5 与 UAI-DD-001 §8.5 的 Provider 抽象契约，配置须能独立控制四类 Provider 的实现选择：

```
[providers]
llm      = "mock" | "<future: real provider identifier>"
physics  = "mock" | "<future: real provider identifier>"
vector   = "mock" | "<future: real provider identifier>"
graph    = "mock" | "<future: real provider identifier>"
```

设计约束（UAI-DEPLOY-CONF-001）：切换配置项不得要求重新编译核心模块代码——Provider 选择是运行时/构建时的组装决策，不是核心逻辑的分支逻辑（对应 UAI-NFR-EXT-001）。

### 5.2 密钥与敏感配置

| 编号 | 方针 |
|---|---|
| UAI-DEPLOY-CONF-002 | 真实 Provider 的密钥/凭据通过独立配置源（环境变量或本地密钥文件，不提交版本库）注入，落实 UAI-BD-NFR-008 / UAI-DD-NFR-004 |
| UAI-DEPLOY-CONF-003 | PoC 阶段（全 Mock）不涉及任何真实密钥，`.env`/密钥文件示例应以占位符形式提供，不包含真实凭据 |

---
