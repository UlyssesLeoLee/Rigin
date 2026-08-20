# Part A. 需求（对应 UAI-REQ-001 层级）

> 📄 **来源**: `UAI-MOCK-001 Part A` ([返回原文](../06-mock-testing/UAI-Mock-Test-Project-Design.md))  
> 📑 **所属文档**: UAI Mock 测试项目设计书  
> ⬅️ 上一节: [00-document-mgmt](00-document-mgmt.md) | ➡️ 下一节: [part-b-basic-design](part-b-basic-design.md)

---


## A.1 目的

为 PoC 最小闭环开发计划（`UAI-POC-001`）提供：
1. 四类 Provider（LLM/Physics/Vector/Graph）的确定性、可配置 Mock 实现；
2. 一组覆盖已知类别、未知类别、反例（高 Bottleneck 非关节）的最小测试资产集；
3. 一套将 PoC 计划书 §5 退出准则转化为可运行断言的集成测试规格。

## A.2 需求边界

**范围内**：Mock Provider 的行为契约定义、测试资产规格、断言规格。
**范围外**：Mock Provider 的具体实现代码（属于 Part C 详细设计与后续实装阶段）、真实 Provider 的选型与接入（不在本文档范围，属于 PoC 计划书 §7 后续路线）。

## A.3 功能需求

| ID | 标题 | 描述 | 优先级 |
|---|---|---|---|
| UAI-MOCK-FR-001 | LLM Mock 三模式 | Mock LLM 须支持「正常返回多假设」「超时/失败」「返回不可解析 DSL」三种可配置响应模式，覆盖 UAI-DD-001 §5.2 降级路径全部触发条件 | MUST |
| UAI-MOCK-FR-002 | Physics Mock 可控分数 | Mock Physics 须支持按测试用例预置 Penetration/Stretching/Joint Instability 分数，包括至少一个"验证失败"用例 | MUST |
| UAI-MOCK-FR-003 | Vector/Graph Mock 预置相似案例 | Mock Vector/Graph 须返回预置的 Top-K 相似结构候选，用于验证 §8.5 接口契约而非算法效果 | MUST |
| UAI-MOCK-FR-004 | Provider 契约一致性 | 全部 Mock 实现须严格实现 UAI-DD-001 §8.5 定义的接口签名，替换为真实 Provider 时调用方代码不需修改 | MUST |
| UAI-MOCK-FR-005 | 测试资产集 | 须提供至少 5 个静态网格测试资产：≥1 个人形类、≥1 个非人形已知类（如四足/机械臂类）、≥1 个未知/虚构类别、≥1 个用于反例验证的"高瓶颈非关节"专用构造资产（如哑铃形状的单一刚体） | MUST |
| UAI-MOCK-FR-006 | 断言规格覆盖退出准则 | 每条 PoC 计划书 §5 退出准则须对应至少一个可自动执行的断言 | MUST |

## A.4 验收标准

- 全部 Mock Provider 可在无网络、无真实外部服务的环境下独立运行。
- 测试资产集含元数据标注（类别、是否为反例、期望的定性结果方向），供断言比对使用，元数据本身不作为 AI 输入。
- Mock 行为模式可通过配置切换，不需要重新编译测试代码本体（复用部署方案书 §5.1 的配置切换约束）。

---
