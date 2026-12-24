# §0. 文档管理信息

> 📄 **来源**: `UAI-BD-001 §0` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [00-document-mgmt](00-document-mgmt.md) | ➡️ 下一节: [01-purpose](01-purpose.md)

---


### 0.1 改订履历

| 版本 | 日期 | 变更内容 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-18 | 初版发布 | AI Research / Architecture |
| v0.2 | 2026-08-18 | 三级文档交叉审核修订：(1) §17 追踪矩阵拆分 UAI-API-001~004 与 UAI-API-005（DCC 集成预留），避免过度声称本文档已设计 DCC 接口；(2) 澄清 UAI-BD-ARC-014 编号仅限部署配置设计方针，DCC 相关正式编号回填时须使用 UAI-BD-ARC-015 以避免冲突；(3) §6.1/§6.2 实体命名由 ValidationRecord 统一改为 ValidationReport，与详细设计书 §3.4/§4 字段级设计保持术语一致 | AI Research / Architecture |
| v0.3 | 2026-08-18 | 第二轮三级文档交叉审核（详见详细设计书 §13.0.2）：修正 §4.1 逻辑构成图与 §4.2 模块一览表的编号不一致——LLM Reasoning Adapter 独立编号为 [7]、Rig Compiler 改为 [8]、Physics Validation Coordinator 改为 [9]，并删除模块表中不存在的幻影模块「Universal Rig Graph Store」；§5.11 输出分级引用改指需求定义书附录 A.2 | AI Research / Architecture |

### 0.2 承认体系（Approval Matrix）

| 角色 | 姓名 | 承认状态 | 日期 |
|---|---|---|---|
| 需求负责人（Requirements Owner） | （待指定） | 未承认 | — |
| 技术负责人（Technical Lead） | （待指定） | 未承认 | — |
| AI 研究负责人 | （待指定） | 未承认 | — |

### 0.3 参照文档一览

| 文档 ID | 文档名 | 关系 |
|---|---|---|
| UAI-REQ-001 | 《Universal Articulation Intelligence 需求定义书》v0.3 | 上游依据 |
| UAI-BD-001 | 本文档 | 自身 |
| （未定） | 《Universal Articulation Intelligence 详细设计书》 | 下游文档，本文档进入下一阶段的输入 |

### 0.4 用語集位置 (用語集)

本文档专有术语定义于本文档用语表小节; UAI 项目跨文档通用术语见 `UAI-REQ-001 §5 用语定义` (要件定义书)。

### 0.5 适用范围与读者

面向：架构师、Rust/AI 工程师、Pipeline 工程师、评审委员会。本文档描述系统的外部设计（模块划分、接口、数据概念模型、处理流程），不描述内部类结构、算法实现细节或数据库物理设计，这些内容留待详细设计阶段。

---
