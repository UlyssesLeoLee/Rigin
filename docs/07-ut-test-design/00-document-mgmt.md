# §0. 文档管理信息

> 📄 **来源**: `UAI-UT-001 §0` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ➡️ 下一节: [01-purpose](01-purpose.md)

---


### 0.1 改订履历

| 版本 | 日期 | 变更内容 | 作成者 |
|---|---|---|---|
| v0.1 | 本版 | 初版发布 | AI Research / Architecture (assisted) |

### 0.2 承認体系 (承認欄)

| 角色 | 姓名 | 承認状态 | 日期 |
|---|---|---|---|
| 文档负责 (UAI 担当) | （待指定） | 未承認 | — |
| 技术负责人 | （待指定） | 未承認 | — |
| 项目负责人 | （待指定） | 未承認 | — |
| 业务方代表 | （待指定） | 未承認 | — |

> **注**: 本文档为 Draft 状态, 进入下一阶段前需由承認体系中的相应角色完成正式承認。承認完成后, 本文档视为基线 (ベースライン) 确立。

### 0.3 参照文档一覧 (参照文書一覧)

| 文档 ID | 文档名 | 关系 |
|---|---|---|
| `UAI-REQ-001` | 《Universal Articulation Intelligence 需求定义书》v0.3 | 上游依据 |
| `UAI-BD-001` | 《Universal Articulation Intelligence 基本设计书》v0.3 | 上游依据（系统构成/模块划分/§14 测试方针） |
| `UAI-DD-001` | 《Universal Articulation Intelligence 详细设计书》v0.3 | 上游依据（模块内部/数据结构/接口契约/错误码/DCC §11.5） |
| `UAI-POC-001` | 《UAI PoC 最小闭环开发计划书》v0.1 | 下游关联（§5 退出准则 EXIT-007 单元测试独立性） |
| `UAI-MOCK-001` | 《UAI Mock 测试项目设计书》v0.1 | 下游关联（Mock Provider 行为契约） |

### 0.4 用語集位置 (用語集)

本文档使用 UAI 项目通用术语, 详见 `UAI-REQ-001 §5 用语定义`。

### 0.5 适用范围与读者

**适用范围**: 为各模块及 V1+ 扩展层定义单体测试设计基线: 测试目标、用例设计、覆盖目标、Mock 策略、度量门禁。

**适用读者**: Rust Core 工程师、QA、架构师、CI 平台维护者

---
