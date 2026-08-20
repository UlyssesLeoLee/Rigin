# §8. 接口详细设计（UAI-DD-IF-*，字段级，对应 UAI-BD-IF-001~005）

> 📄 **来源**: `UAI-DD-001 §8` ([返回原文](../03-detailed-design/UAI-Detailed-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 详细设计书  
> ⬅️ 上一节: [07-algorithm-design](07-algorithm-design.md) | ➡️ 下一节: [09-error-code-system](09-error-code-system.md)

---


### 8.0 统一响应封装

```
Response := {
  status: Enum{Success, PartialSuccess, Rejected, Error},
  data: Object | null,
  error: { code: ErrorCode, message: String, stage: String | null } | null
}
```

### 8.1 UAI-DD-IF-001 资产提交（对应 UAI-BD-IF-001）

请求字段：
| 字段 | 类型 | 必须 |
|---|---|---|
| asset_content_ref | String（文件引用/上传句柄） | 是 |
| asset_type | Enum{StaticMesh}（MVP） | 是 |
| processing_options | Object{skip_optional_validations: Bool} | 否 |

响应字段（data）：`{ run_id: UUID, status: Enum{Accepted, Rejected}, reject_reason: String|null }`

### 8.2 UAI-DD-IF-002 结果查询（对应 UAI-BD-IF-002）

请求字段：`{ run_id: UUID }`
响应字段（data）：`{ status, structural_part_graph, hypotheses: List<ArticulationHypothesis摘要>, validation_reports, confidence_data, degraded_mode_flags }`

### 8.3 UAI-DD-IF-003 人工修正提交（对应 UAI-BD-IF-003）

请求字段：`{ hypothesis_id: UUID, corrected_value: Object, reason_tags: List<Enum>|null, reason_text: String|null }`
响应字段（data）：`{ correction_id: UUID, accepted: Bool }`

### 8.4 UAI-DD-IF-004 CLI 命令映射（对应 UAI-BD-IF-004）

| CLI 子命令 | 映射内部接口 |
|---|---|
| `uai submit <file> --type static_mesh` | UAI-DD-IF-001 |
| `uai status <run_id>` / `uai result <run_id>` | UAI-DD-IF-002 |
| `uai correct <hypothesis_id> --value <...>` | UAI-DD-IF-003 |
| `uai batch-submit <dir>` | 循环调用 UAI-DD-IF-001（异步队列，对应 UAI-NFR-PERF-002） |
| `uai export <run_id> --format skeleton` | UAI-DD-IF-002 结果基础上执行 UAI-BD-FUNC-011 导出 |

### 8.5 Provider 抽象接口详细契约（对应 UAI-BD-IF-005）

- LLM Provider：`invoke(evidence_summary: StructuredEvidence, timeout_ms: u32) -> Result<List<DslCandidate>, LlmError>`
- Physics Engine：`simulate(rig_hypothesis: RigGraph, motion_probes: List<MotionProbe>, timeout_ms: u32) -> Result<ValidationMetrics, PhysicsError>`
- Vector Store：`query(vector: EmbeddingVector, top_k: u32) -> List<{ref, score}>`
- Graph Store：`match_pattern(query_subgraph: PatternQuery) -> List<{matched_subgraph_ref, score}>`

---
