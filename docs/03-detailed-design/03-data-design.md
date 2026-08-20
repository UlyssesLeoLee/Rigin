# §3. 数据详细设计（UAI-DD-DATA-*，字段级逻辑结构）

> 📄 **来源**: `UAI-DD-001 §3` ([返回原文](../03-detailed-design/UAI-Detailed-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 详细设计书  
> ⬅️ 上一节: [02-module-internal-design](02-module-internal-design.md) | ➡️ 下一节: [04-data-relations](04-data-relations.md)

---


> 以下为逻辑字段定义，用于指导未来物理表/存储 Schema 设计，本身不是 DDL。类型标注为抽象类型（如 `String`/`Float32`/`UUID`/`Enum`/`Ref<T>`/`List<T>`），不绑定具体数据库类型系统。

### 3.1 InternalMesh（内部统一网格表示，对应 UAI-BD-FUNC-001/002 输入）

| 字段 | 类型 | 说明 |
|---|---|---|
| mesh_id | UUID | 内部唯一标识 |
| vertices | List<Vec3> | 顶点坐标（不进入图数据库，仅内存/文件存储） |
| faces | List<FaceIndex> | 面索引 |
| normals | List<Vec3> | 法线（可选） |
| uvs | List<Vec2> | UV（可选） |
| schema_version | UInt32 | 结构版本号 |

### 3.2 GeometryEvidence / TopologyEvidence（对应需求 §15/§16，UAI-BD-DATA §6.1）

| 字段 | 类型 | 说明 |
|---|---|---|
| region_id | Ref<Region> | 关联 Region |
| curvature_stats | Struct{mean, std, max} | 曲率统计摘要 |
| thickness_stats | Struct{mean, std} | 厚度统计摘要 |
| volume | Float32 | 区域体积估计 |
| elongation | Float32 | 伸长度（0~1） |
| symmetry_score | Float32 | 对称性分数 |
| geodesic_adjacency | List<Ref<Region>> | 测地邻接区域引用 |
| medial_summary | Struct（简化） | 中轴结构摘要 |
| connectivity_component_id | UInt32 | 所属连通分量 |
| boundary_flag | Bool | 是否含边界 |
| branch_count | UInt32 | 分支数 |
| loop_count | UInt32 | 环路数 |
| bottleneck_score | Float32 (0~1) | 瓶颈强度（非布尔关节结论） |
| evidence_incomplete | Bool | 是否因局部计算失败而不完整（对应 UAI-ERR-002） |
| schema_version | UInt32 | — |

### 3.3 ArticulationHypothesis（对应 UAI-BD-DATA §6.1）

| 字段 | 类型 | 说明 |
|---|---|---|
| hypothesis_id | UUID | 唯一标识 |
| processing_run_id | Ref<ProcessingRun> | 所属处理运行 |
| dsl_text | String | 编译前 DSL 表示（用于可追溯性） |
| structural_graph_ref | Ref<StructuralGraph> | 编译后结构图引用 |
| rig_graph_ref | Ref<UniversalRigGraph> | 编译后 Rig 图引用 |
| triggering_rules | List<RuleReference> | 触发该假设的 Grammar 规则引用 |
| similar_pattern_refs | List<Ref<Pattern>> | 支持该假设的历史模式引用 |
| llm_self_confidence | Float32 | LLM 自报初步置信度 |
| final_confidence | Float32 | 综合最终置信度（模块010计算） |
| is_alternative | Bool | 是否为备选假设（非主假设） |
| rank | UInt32 | 排序位次 |
| schema_version | UInt32 | — |

### 3.4 ValidationReport（对应 UAI-BD-DATA §6.1）

| 字段 | 类型 | 说明 |
|---|---|---|
| validation_id | UUID | — |
| hypothesis_id | Ref<ArticulationHypothesis> | — |
| penetration_detected | Bool | MVP 必检项 |
| stretching_score | Float32 | MVP 必检项 |
| joint_instability_score | Float32 | MVP 必检项 |
| volume_loss_score | Float32 (可选) | V1 |
| constraint_violation_flags | List<Enum> (可选) | V1 |
| validation_skipped | Bool | 物理引擎不可用时置真（对应 §8.2 降级路径） |
| overall_pass | Bool | 综合通过与否 |
| schema_version | UInt32 | — |

### 3.5 CorrectionRecord（对应 UAI-BD-DATA §6.1）

| 字段 | 类型 | 说明 |
|---|---|---|
| correction_id | UUID | — |
| hypothesis_id | Ref<ArticulationHypothesis> | 修正目标 |
| original_snapshot | Struct（快照） | 修正前 AI 判断快照 |
| corrected_value | Struct | 修正后结果 |
| reason_tags | List<Enum> (可选) | 结构化修正原因标签 |
| reason_text | String (可选) | 自由文本原因 |
| physics_score_at_correction | Float32 | 修正时的验证分数 |
| final_accepted | Bool | 是否为最终采纳结果 |
| corrected_by | String（用户标识，非邮箱等敏感信息，需脱敏） | — |
| corrected_at | Timestamp | — |
| schema_version | UInt32 | — |

### 3.6 Pattern / Rule（对应 UAI-BD-DATA §6.1，需求 UAI-FR-GRAPH-003）

| 字段 | 类型 | 说明 |
|---|---|---|
| pattern_id | UUID | — |
| pattern_version | UInt32 | 版本号，随规律演化递增 |
| condition_signature | Struct（特征条件组合） | 如 elongation=high + bottleneck=strong + rigidity=high |
| conclusion | Enum（如 articulated_segment / soft_connection / hub） | 推导结论 |
| confidence | Float32 | — |
| support_count | UInt32 | 支持该规律的实例数 |
| evidence_refs | List<Ref<ArticulationHypothesis / ValidationReport>> | — |
| counterexample_refs | List<Ref<...>> | 反例引用 |
| created_at / updated_at | Timestamp | — |
| schema_version | UInt32 | — |

### 3.7 ProcessingRun（对应 UAI-BD-NFR-009 可追溯性设计）

| 字段 | 类型 | 说明 |
|---|---|---|
| run_id | UUID | — |
| asset_ref | Ref<Asset> | — |
| status | Enum{Accepted, Rejected, Running, PartiallyCompleted, Completed, Failed} | — |
| stage_timeline | List<Struct{stage_id, start_at, end_at, status, warnings[]}> | 各阶段（对应模块1-10）执行轨迹 |
| degraded_mode_flags | List<Enum>（如 LlmDegraded, PhysicsSkipped） | 对应 §5.2 降级路径记录 |
| schema_version | UInt32 | — |

---
