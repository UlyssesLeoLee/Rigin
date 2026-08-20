# §16. 依赖管理策略

> 📄 **来源**: `UAI-TECH-001 §16` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [15-documentation-examples](15-documentation-examples.md) | ➡️ 下一节: [17-risk-register](17-risk-register.md)

---


### 16.1 Cargo.lock 策略

**策略**: Cargo.lock 提交到版本库 (与 UAI 项目性质: 库 + 二进制 + 工具集相关; 锁定版本确保 PoC 阶段结果可复现)

**例外**: 对于工具脚本 (scripts/) 可不提交, 但主项目必须提交

**理由**: PoC 阶段需精确锁定依赖版本, 避免 'works on my machine' 问题; V1+ 持续维护, 锁定仍必要

### 16.2 依赖审计

**工具**: cargo-audit (与 cargo-deny 互补)

**频率**: CI nightly

**告警处理 SLA**: 发现 RUSTSEC 高危告警须 7 天内修复或显式 ignore (记录 ignore 原因); 中危 30 天; 低危评估

### 16.3 版本升级策略

| 升级类型 | 策略 | 频率 |
|---|---|---|
| **patch** | 安全更新, 自动应用 | 持续 |
| **minor** | 跟随官方发布, 季度批量; 验证全部测试通过 | 季度 |
| **major** | 独立 PR, 评估 breaking changes; 至少 1 个完整 PoC 跑通后才合并 | 按需, 独立 PR |

### 16.4 其他约束

**Lockfile 格式**: Cargo.lock (TOML, git diff 友好)

**Feature flag 策略**: feature flag 集中管理; CI matrix 覆盖常用 feature 组合; 避免 feature 组合爆炸

---
