# §8. 处理流程设计（UAI-BD-FLOW-*）

> 📄 **来源**: `UAI-BD-001 §8` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [07-external-interface](07-external-interface.md) | ➡️ 下一节: [09-non-functional-design](09-non-functional-design.md)

---


### 8.1 主处理时序（UAI-BD-FLOW-001，对应需求 Journey A/B、UC-01~UC-03）

```
Client → [13 API/CLI] → [1 Ingestion]
  → [2 Geometry] ∥ [3 Topology]（并行）
  → [4 Structural Decomposition]（消费 2/3 输出，循环至每个 Region 判定终止）
  → [5 Retrieval Coordinator]（Vector → Graph Matching）
  → [6 DSL Layer] ⇄ [7 LLM Adapter]（生成多假设 DSL）
  → [8 Rig Compiler]（DSL → Rig Hypothesis，确定性）
  → [9 Physics Validation]（对每个 Hypothesis 独立验证，可并行）
  → [10 Confidence & Explanation]（汇总排序）
  → 返回结果给 Client（经 [13]）
  → （可选）[11 Human Correction] → 写入 Experience Graph
  → （异步）[12 Learning Loop] 定期消费 Experience Graph → 更新 Pattern Graph
```

### 8.2 失败/降级路径设计（对应 UAI-ERR-001~003）

- Ingestion 校验失败 → 立即返回结构化拒绝原因，不进入后续阶段。
- 单 Region 特征计算失败 → 标记该 Region 为 `evidence_incomplete`，不阻断其余 Region 处理（UAI-ERR-002）。
- LLM 调用失败/超时 → 触发规则驱动降级假设生成（不依赖 LLM 的最小可用路径），并在 Confidence 输出中标注"降级模式"。
- 物理验证引擎不可用 → 假设仍可返回，但 Validation Report 标记为 `validation_skipped`，Confidence 计算须相应降权，不得虚报高置信度。
- 所有失败/降级须记录至 `ProcessingRun` 的执行日志，满足 UAI-NFR-OBS-002 可追溯性要求。

---
