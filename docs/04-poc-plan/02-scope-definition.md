# §2. 最小闭环范围定义（UAI-POC-SCOPE-*）

> 📄 **来源**: `UAI-POC-001 §2` ([返回原文](../04-poc-plan/UAI-PoC-Development-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — PoC 最小闭环开发计划书  
> ⬅️ 上一节: [01-purpose-policy](01-purpose-policy.md) | ➡️ 下一节: [03-wbs](03-wbs.md)

---


### 2.1 范围内

| 编号 | 内容 | 对应需求/设计 |
|---|---|---|
| UAI-POC-SCOPE-001 | 单一静态网格输入（内置 3-5 个测试资产，覆盖：人形、非人形已知类别、至少 1 个未知/虚构类别） | UAI-FR-DEC-004, KPI: Unknown Category Generalization |
| UAI-POC-SCOPE-002 | Geometry + Topology 特征抽取（真实实现，非 Mock） | UAI-BD-ARC-002/003, UAI-DD-MOD-002/003 |
| UAI-POC-SCOPE-003 | 层级化结构拆分 + 最小 Structural Grammar 规则子集（至少实现 Bottleneck Rule、Chain Rule、Hub Rule 三条，其余规则以"待启用"占位） | UAI-BD-ARC-004, UAI-DD-MOD-004 |
| UAI-POC-SCOPE-004 | Structural DSL 语法解析与确定性 Compiler（真实实现） | UAI-BD-ARC-006/008, UAI-DD-MOD-006/008 |
| UAI-POC-SCOPE-005 | Retrieval（Vector/Graph）—— **Mock 实现**，返回预置的相似案例，验证接口契约而非算法效果 | UAI-DD-001 §8.5 Provider 契约 |
| UAI-POC-SCOPE-006 | LLM Reasoning Adapter —— **Mock 实现**，支持三种预置行为模式：正常返回多假设、超时/失败（验证降级路径）、返回不可解析 DSL（验证 DslValidator） | UAI-DD-MOD-007, §5.2 降级路径 |
| UAI-POC-SCOPE-007 | Physics Validation —— **Mock 实现**，返回预置的 Penetration/Stretching/Joint Instability 分数（含至少一个"验证失败"用例，驱动假设重排序） | UAI-DD-MOD-009 |
| UAI-POC-SCOPE-008 | Confidence & Explanation（真实实现） | UAI-DD-MOD-010 |
| UAI-POC-SCOPE-009 | CLI 最小子集：`submit` / `status` / `result`（真实实现，无需 API Gateway 网络层，本地进程内调用即可） | UAI-DD-IF-004 |
| UAI-POC-SCOPE-010 | 端到端可追溯性：`ProcessingRun.stage_timeline` 真实记录 | UAI-DD-001 §3.7 |

### 2.2 明确排除（本轮不做）

- Human-in-the-loop 修正流程（模块 011）——闭环验证的是"AI 判断链路"，人工修正留到下一轮。
- Learning Loop / Pattern Mining（模块 012）——无足够 Experience Graph 数据支撑，无意义。
- 网络层 API Gateway（真实 HTTP/gRPC 服务）——CLI 直接进程内调用即可验证核心逻辑。
- 任何真实的 LLM/Physics/Vector/Graph Provider 接入——全部 Mock，真实接入是下一阶段任务（见 §7 后续路线）。
- DCC/RPA 集成层（详细设计书 §11.5）——明确标注为 Research/V1+，不在最小闭环内。

### 2.3 与需求 MVP 范围的差异说明

需求定义书 §39 MVP 范围本身已经是克制的范围，但仍要求"Graph/Vector Retrieval 最小子集"与"LLM Structural Hypothesis"为真实调用。最小闭环进一步收窄为全 Mock 外部依赖，原因：
1. 真实 Provider 选型/账号/密钥等属于 §6 部署方案范畴，会显著拉长本阶段周期且与架构验证目标无关；
2. 先验证"Provider 抽象接口契约是否好用"，比"先验证某个具体 LLM 输出质量"更符合当前阶段的架构验证目的；
3. 该收窄有明确退出路径（§7），不改变最终 MVP 范围本身。

---
