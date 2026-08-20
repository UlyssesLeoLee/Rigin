# §3. 工作分解结构（WBS，UAI-POC-WBS-*）

> 📄 **来源**: `UAI-POC-001 §3` ([返回原文](../04-poc-plan/UAI-PoC-Development-Plan.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — PoC 最小闭环开发计划书  
> ⬅️ 上一节: [02-scope-definition](02-scope-definition.md) | ➡️ 下一节: [04-milestones](04-milestones.md)

---


| WBS | 任务 | 依赖 | 交付物 | 对应模块 |
|---|---|---|---|---|
| WBS-1 | 内部数据结构落地（InternalMesh / GeometryEvidence / TopologyEvidence / ArticulationHypothesis / ValidationReport / ProcessingRun，按 UAI-DD-001 §3 字段表） | 无 | 可编译的核心数据类型 | 全模块基础 |
| WBS-2 | Ingestion & Validation（模块 001） | WBS-1 | `ingest()` 可用，含完整性校验 | MOD-001 |
| WBS-3 | Geometry Feature Engine（模块 002） | WBS-1 | 曲率/厚度/伸长度/对称性/测地距离/中轴 抽取可用 | MOD-002 |
| WBS-4 | Topology Feature Engine（模块 003） | WBS-1 | 连通性/边界/分支/瓶颈评分/邻接图 可用 | MOD-003 |
| WBS-5 | Structural Decomposition Engine + 最小 Grammar 规则集（模块 004） | WBS-3, WBS-4 | 可产出 Structural Part Graph | MOD-004 |
| WBS-6 | Structural DSL 语法与 Validator（模块 006） | WBS-1 | DSL 文本可被解析与语义校验 | MOD-006 |
| WBS-7 | Rig Compiler（模块 008，四段编译链） | WBS-6 | DSL → Rig Hypothesis 可用，含编译失败路径 | MOD-008 |
| WBS-8 | Mock Provider 四件套（LLM/Physics/Vector/Graph） | WBS-1 | 见 `UAI-MOCK-001` | Provider 抽象层 |
| WBS-9 | Retrieval Coordinator（模块 005，接 Mock Vector/Graph） | WBS-8 | `retrieve()` 端到端可用 | MOD-005 |
| WBS-10 | LLM Reasoning Adapter（模块 007，接 Mock LLM） | WBS-6, WBS-8 | Evidence→DSL 假设 端到端可用，含降级路径 | MOD-007 |
| WBS-11 | Physics Validation Coordinator（模块 009，接 Mock Physics） | WBS-7, WBS-8 | ValidationReport 产出可用 | MOD-009 |
| WBS-12 | Confidence & Explanation Service（模块 010） | WBS-9, WBS-10, WBS-11 | 最终 Confidence/Evidence/Alternative 输出 | MOD-010 |
| WBS-13 | CLI 最小子集（submit/status/result） | WBS-2, WBS-12 | 可从命令行跑通全链路 | MOD-013（子集） |
| WBS-14 | 端到端集成测试与回归用例（含 UAI-BD-TEST-002 反例集） | 全部 | 测试报告 + CI 集成 | 跨模块 |
| WBS-15 | 最小闭环验收演练（对照 §5 退出准则逐条验证） | WBS-14 | 验收记录 | — |

### 3.1 建议执行顺序（非严格串行，标注可并行段）

```
阶段 A（可并行）：WBS-1 → { WBS-2, WBS-3, WBS-4, WBS-8 }
阶段 B：{ WBS-3, WBS-4 } → WBS-5
阶段 B'（可并行于阶段 B）：WBS-6 → WBS-7
阶段 C：{ WBS-8, WBS-6 } → WBS-9, WBS-10（可并行）
阶段 C'：{ WBS-7, WBS-8 } → WBS-11
阶段 D：{ WBS-9, WBS-10, WBS-11 } → WBS-12
阶段 E：{ WBS-2, WBS-12 } → WBS-13 → WBS-14 → WBS-15
```

---
