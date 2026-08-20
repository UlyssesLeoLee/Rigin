# §11. 错误传播专题

> 📄 **来源**: `UAI-IT-001 §11` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [10-test-cases](10-test-cases.md) | ➡️ 下一节: [12-acceptance](12-acceptance.md)

---


错误传播是集成测试的核心场景之一, 以下专题矩阵梳理模块间错误的传播路径。


| 源模块 | 触发条件 | 中间模块 | 终端表现 | 关联用例 |
|---|---|---|---|---|
| MOD-001 Ingestion | 完整性校验失败 | — | Err(IntegrityViolation) | IT-004 |
| MOD-002/003 | 单 region 特征失败 | MOD-004 | evidence_incomplete=true | IT-007, IT-015, IT-021 |
| MOD-004 | 规则触发不足, 终止拆分 | MOD-005 | PartGraph 空 → retrieve 空 | IT-027 |
| MOD-005 (Vector) | 不可用 | MOD-007 | RetrievalSkipped → LLM 降级 | IT-029 |
| MOD-005 (Graph) | 不可用 | MOD-007 | GraphMatchSkipped | IT-031 |
| MOD-006 (DSL) | 语法/语义错误 | MOD-008 | DslError 拒绝 | IT-046 |
| MOD-007 (LLM) | 超时/不可解析 | MOD-008/009/010 | LlmDegraded 传播 | IT-035, IT-036, IT-057 |
| MOD-008 (Compiler) | 编译失败 | MOD-009/010 | CompileError, 不产部分 Rig | IT-041, IT-047 |
| MOD-009 (Physics) | 不可用 | MOD-010 | PhysicsSkipped 降权 | IT-051, IT-058 |
| MOD-013 (CLI) | 用户输入错误 | — | stderr 友好错误 | IT-069 |
| MOD-011 (HIL) | target 不存在 | — | InvalidTarget | IT-071/102 (UT) |

---
