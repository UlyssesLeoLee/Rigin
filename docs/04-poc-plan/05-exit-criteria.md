# §5. 退出准则（Exit Criteria，UAI-POC-EXIT-*）

> 📄 **来源**: `UAI-POC-001 §5` ([返回原文](../04-poc-plan/UAI-PoC-Development-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — PoC 最小闭环开发计划书  
> ⬅️ 上一节: [04-milestones](04-milestones.md) | ➡️ 下一节: [06-team-resources](06-team-resources.md)

---


最小闭环视为完成，须同时满足：

| 编号 | 准则 | 验证方式 |
|---|---|---|
| UAI-POC-EXIT-001 | 端到端链路可对全部内置测试资产（含未知类别）产出非空结果，不崩溃、不挂起 | 自动化集成测试 |
| UAI-POC-EXIT-002 | 至少 1 个"高 Bottleneck 但非关节"反例资产，其最终 Confidence 明显低于真实关节案例（UAI-BD-TEST-002） | 回归测试用例 + 人工复核 |
| UAI-POC-EXIT-003 | Mock LLM 返回失败/超时时，链路进入降级路径而非崩溃，`degraded_mode_flags` 正确记录 | 集成测试 |
| UAI-POC-EXIT-004 | Mock Physics 返回"验证失败"时，能观察到假设置信度相应降低（排序变化） | 集成测试 |
| UAI-POC-EXIT-005 | DSL 编译失败用例不产出部分 Rig，返回结构化 `CompileError` | 单元测试 |
| UAI-POC-EXIT-006 | `ProcessingRun.stage_timeline` 完整记录全部阶段（1-10 中实际参与的阶段），可用于事后追溯 | 人工检查一次真实运行输出 |
| UAI-POC-EXIT-007 | Geometry/Topology 模块可独立于 Decomposition 单独运行单元测试（对应 UAI-BD-TEST-001） | CI 测试报告 |
| UAI-POC-EXIT-008 | 全部 Mock Provider 严格实现 `UAI-MOCK-001` 定义的契约，替换为真实 Provider 时核心模块代码不需要修改（仅配置切换） | 架构评审 + 接口测试 |

不满足任一项，最小闭环不视为完成，不得进入 §7 下一阶段。

---
