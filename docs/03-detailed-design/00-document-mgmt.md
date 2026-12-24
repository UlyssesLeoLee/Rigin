# §0. 文档管理信息

> 📄 **来源**: `UAI-DD-001 §0` ([返回原文](../03-detailed-design/UAI-Detailed-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 详细设计书  
> ⬅️ 上一节: [00-document-mgmt](00-document-mgmt.md) | ➡️ 下一节: [01-purpose-scope](01-purpose-scope.md)

---


### 0.1 改订履历

| 版本 | 日期 | 变更内容 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-18 | 初版发布 | AI Research / Architecture |
| v0.2 | 2026-08-18 | 三级文档交叉审核（§13.0）：将 DCC 模块回填编号由 `UAI-BD-ARC-014` 改为 `UAI-BD-ARC-015`（避免与基本设计书 §4.3 冲突）；同步基本设计书参照版本号至 v0.2；登记 Open Issue 编号空间未统一问题 | AI Research / Architecture |
| v0.3 | 2026-08-18 | 第二轮三级文档交叉审核（§13.0.2）：运行时错误码前缀由 `UAI-ERR-nnnn` 改为 `UAI-ERRC-nnnn`，与需求 ID `UAI-ERR-001~003` 命名空间分离；§11.5.7 分级引用改指需求定义书附录 A.1/A.2；记录本轮 4 类发现及审核方法论改进 | AI Research / Architecture |

### 0.2 承认体系（Approval Matrix）

| 角色 | 姓名 | 承认状态 | 日期 |
|---|---|---|---|
| 技术负责人（Technical Lead） | （待指定） | 未承认 | — |
| Rust Core 负责人 | （待指定） | 未承认 | — |
| AI 研究负责人 | （待指定） | 未承认 | — |
| QA/测试负责人 | （待指定） | 未承认 | — |

### 0.3 参照文档一览

| 文档 ID | 文档名 | 关系 |
|---|---|---|
| UAI-REQ-001 | 《Universal Articulation Intelligence 需求定义书》v0.3 | 上上游依据 |
| UAI-BD-001 | 《Universal Articulation Intelligence 基本设计书》v0.3 | 直接上游依据 |
| UAI-DD-001 | 本文档 | 自身 |
| （未定） | PoC 实装计划书 / 测试设计书 | 下游文档 |

### 0.4 用語集位置 (用語集)

本文档专有术语定义于本文档用语表小节; UAI 项目跨文档通用术语见 `UAI-REQ-001 §5 用语定义` (要件定义书)。

### 0.5 适用范围与读者

面向：Rust/AI 实装工程师、QA/测试设计人员、Code Review 负责人。本文档描述"如何构造"（模块内部结构、字段、时序、算法方针、错误码），是 PoC 与实装阶段编码的直接依据；但本文档本身不是可编译代码，编码时仍需工程师做具体语言绑定与库选型决策。

---
