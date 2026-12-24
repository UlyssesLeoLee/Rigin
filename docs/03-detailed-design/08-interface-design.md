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
响应字段（data）：

| 字段 | 类型 | 说明 |
|---|---|---|
| run_id | String | run 标识 |
| status | Enum{Accepted, Completed, Failed, Rejected}（`RunState`） | run 状态 |
| structural_part_graph | StructuralPartGraph\|null | 结构分区图（未执行成功时为 null） |
| hypotheses | List\<HypothesisSummary\> | 假设摘要（字段级见下表） |
| validation_reports | List\<ValidationReport\> | 物理验证报告 |
| confidence_data | Explanation\|null | 置信度与解释 |
| degraded_mode_flags | List\<String\> | 降级模式标志（字符串形态，便于直接序列化给调用方） |
| reject_reason | String\|null | 拒绝 / 失败原因 |
| processing_run | ProcessingRunRecord | 处理运行记录（含 `stage_timeline` 阶段执行轨迹） |
| joint_candidates | List\<JointHypothesis\> | **关节候选**（含联合置信度与联合证据，`UAI-FR-TOP-006`） |

`HypothesisSummary` 字段级：

| 字段 | 类型 | 说明 |
|---|---|---|
| id | String | 假设 ID |
| origin | Enum（`HypothesisOrigin`） | 来源 |
| confidence | f32 | 自报置信度 |
| is_primary | Bool | 是否为主假设 |
| rank | u32\|null | 排序名次 |
| source_rule_refs | List\<String\> | **触发该假设的规则引用**（`AC-03` 的 `triggering_rules` 引用） |

`JointHypothesis` 字段级：

| 字段 | 类型 | 说明 |
|---|---|---|
| id | u64 | 关节 ID |
| position | Vec3 | 关节位置 |
| axis | Vec3 | 关节轴方向（单位向量） |
| dof | u32 | 自由度 |
| confidence | f32 | **联合置信度**（`[0, 1]`，＝ `evidence.confidence`） |
| evidence | JointEvidence | 关节性联合证据（可追溯 `UAI-FR-TOP-006` 的联合判据依据） |

`JointEvidence` 字段级：

| 字段 | 类型 | 说明 |
|---|---|---|
| bottleneck_score | f32 | 拓扑瓶颈证据（`0.4·度数 + 0.4·曲率 + 0.2·位置`） |
| articulation_score | f32 | 关节性几何证据（**折角**，`[0, 1]`） |
| confidence | f32 | 联合置信度（`[0, 1]`） |

> 📌 **输出面契约的补记（2026-12-23）**：`joint_candidates` 与 `HypothesisSummary.source_rule_refs`
> 两个字段进入本契约 —— 在此之前 `PipelineOutput` / `StatusResponse` 均无对应字段，
> 关节候选的联合置信度与联合证据、假设的规则引用在**任何输出面都不可见**。
> 本节已按 `uai-core/src/api.rs` 与 `uai-core/src/joint.rs` 的**现行实现**同步字段级口径
> （BACKLOG **B-57** 的 remediation；判定与证据见
> `docs/14-gemarc-5d-atlas-v10.0/ADVERSARIAL_AUDIT.md` §7.32）。

### 8.3 UAI-DD-IF-003 人工修正提交（对应 UAI-BD-IF-003）

请求字段：`{ hypothesis_id: UUID, corrected_value: Object, reason_tags: List<Enum>|null, reason_text: String|null }`
响应字段（data）：`{ correction_id: UUID, accepted: Bool }`

### 8.4 UAI-DD-IF-004 CLI 命令映射（对应 UAI-BD-IF-004）

| CLI 子命令 | 映射内部接口 |
|---|---|
| `uai parse <file>` | mesh 解析与统计（`uai-core/src/mesh.rs` `parse` / `aabb`；不写入 run 存储） |
| `uai validate <file>` | mesh 完整性校验（`uai-core/src/mesh.rs` `validate`；打印告警） |
| `uai rig <file> [--json]` | UAI-BD-FUNC-001~010 全流水线；`--json` 输出 `PipelineOutput`（含 `joint_candidates`） |
| `uai export <file> --format skeleton\|json` | UAI-BD-FUNC-011 导出；`skeleton` = Universal Rig 子集（CASE-125），`json` = 完整流水线产物 |
| `uai submit <file> --type static_mesh` | UAI-DD-IF-001 |
| `uai status <run_id>` / `uai result <run_id>` | UAI-DD-IF-002 |
| `uai correct <hypothesis_id> --value <...>` | UAI-DD-IF-003 |
| `uai batch-submit <dir>` | 循环调用 UAI-DD-IF-001（异步队列，对应 UAI-NFR-PERF-002） |
| `uai corrections [--kind joint\|region] [--accepted\|--rejected] [--target-id <id>] [--id <id>]` | **只读**查询经验库修正记录（`RunStore::experience().records()`）；零 Provider 依赖 |

> 📌 **CLI 契约同步（2026-12-23，第 31 轮 / B-57 remediation）**：
> ① `uai export` 的入参是 **mesh 文件路径**（`cmd_export(&path, …)`），本节原写的
> `uai export <run_id> --format skeleton` 与现行实现不符，已按实现更正；
> ② `uai parse` / `uai validate` / `uai rig` / `uai corrections` 四个子命令原不在本表中，已补入
> （`uai corrections` 为第 30 轮新增的第 10 个子命令，只读经验库修正记录）。
> 判定与证据见 `docs/14-gemarc-5d-atlas-v10.0/ADVERSARIAL_AUDIT.md` §7.32。

### 8.5 Provider 抽象接口详细契约（对应 UAI-BD-IF-005）

- LLM Provider：`invoke(evidence_summary: StructuredEvidence, timeout_ms: u32) -> Result<List<DslCandidate>, LlmError>`
- Physics Engine：`simulate(rig_hypothesis: RigGraph, motion_probes: List<MotionProbe>, timeout_ms: u32) -> Result<ValidationMetrics, PhysicsError>`
- Vector Store：`query(vector: EmbeddingVector, top_k: u32) -> List<{ref, score}>`
- Graph Store：`match_pattern(query_subgraph: PatternQuery) -> List<{matched_subgraph_ref, score}>`

---
