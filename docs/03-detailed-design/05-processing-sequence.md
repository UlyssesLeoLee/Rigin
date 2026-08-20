# §5. 处理时序详细设计（UAI-DD-SEQ-*）

> 📄 **来源**: `UAI-DD-001 §5` ([返回原文](../03-detailed-design/UAI-Detailed-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 详细设计书  
> ⬅️ 上一节: [04-data-relations](04-data-relations.md) | ➡️ 下一节: [06-dsl-grammar](06-dsl-grammar.md)

---


### 5.1 主时序详细化（对应 UAI-BD-FLOW-001）

```
Client → MOD013.RequestRouter
  → MOD001.ingest()  [同步，含 IntegrityValidator]
     成功 → 创建 ProcessingRun(status=Running)
  → 并行: MOD002.extract_geometry() ∥ MOD003.extract_topology()
  → MOD004.DecompositionController（逐 Region 递归，每层调用 GrammarRuleEngine）
  → 对 Structural Part Graph 中每个候选关节 Region：
       MOD005.retrieve() → MOD007.EvidenceSummarizer → MOD007.PromptComposer
       → MOD007.LlmProviderClient.invoke()
           成功 → MOD007.DslResponseParser → DSL假设列表
           失败/超时/不可解析 → 触发 UAI-DD-MOD-007-FALLBACK（§5.2）
  → MOD008.DslToStructuralGraphCompiler → ... → ArticulationToRigCompiler
       编译失败 → 该假设标记 CompileError，不进入后续验证
  → MOD009.MotionProbeGenerator → PhysicsEngineClient.simulate()
       引擎不可用 → ValidationReport.validation_skipped=true（§5.2）
  → MOD010.EvidenceAggregator → ConfidenceCalculator → ExplanationComposer
  → ProcessingRun.status = Completed（或 PartiallyCompleted，若存在阶段失败）
  → MOD013.ResponseSerializer 返回 Client
```

### 5.2 降级路径详细设计（对应 UAI-BD-ERR-*、UAI-BD-RISK-001）

| 触发条件 | 降级行为 | 记录 |
|---|---|---|
| LLM 调用失败/超时/返回不可解析 DSL | 回退至 `GrammarRuleEngine` 直接生成规则驱动假设（跳过 LLM 生成，仅用规则触发结果构造最小 DSL） | `ProcessingRun.degraded_mode_flags += LlmDegraded`；`ArticulationHypothesis.llm_self_confidence = null` |
| 物理引擎不可用 | 跳过仿真，`ValidationReport.validation_skipped=true`，`overall_pass=null`（非 false，避免误判为"验证失败"） | `degraded_mode_flags += PhysicsSkipped`；`ConfidenceCalculator` 对该分量降权而非置零 |
| 单 Region 特征计算异常 | 标记 `evidence_incomplete=true`，跳过该 Region 参与规则判定的证据分量，不阻断兄弟 Region 处理 | `stage_timeline[stage=2或3].warnings += RegionId` |
| DSL 编译失败 | 该假设整体丢弃（不产出部分 Rig），若为唯一假设则该 Region 无候选输出，标记 `NoValidHypothesis` | `stage_timeline[stage=8].warnings` |

---
