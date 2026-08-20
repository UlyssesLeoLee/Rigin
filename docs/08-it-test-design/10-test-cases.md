# §10. 测试用例 (按集成点)

> 📄 **来源**: `UAI-IT-001 §10` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [09-data](09-data.md) | ➡️ 下一节: [11-error-propagation](11-error-propagation.md)

---


本节针对 12 个核心集成点逐一定义测试设计。每个集成点独立一节, 含集成方向、接口契约、用例清单。

**总用例数**: 92 条 (12 集成点), 编号 UAI-IT-CASE-001~092。

### IP-01: Ingestion → Geometry Feature Engine

**集成方向**: `UAI-DD-MOD-001` → `UAI-DD-MOD-002`

**接口契约**: InternalMesh (出) → GeometryEvidence (入)

**契约引用**: UAI-DD-IF-001, UAI-DD-DATA-§3.1, §3.2

**关联追踪**: UAI-FR-GEO-001~006, UAI-BD-FUNC-001, UAI-SEQ-§5.1

**测试目标**:
- Ingestion 输出的 InternalMesh 能被 Geometry Engine 正确消费
- vertices/faces/normals/uvs 字段在跨模块传递中无丢失
- schema_version 跨模块一致 (UAI-DATA-003)
- GeometryEvidence 中 region_id 引用回 InternalMesh 的 region 划分

**测试用例**:

#### UAI-IT-CASE-001: InternalMesh 字段无损传递

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ingest_output, geometry_input |
| **前置条件** | FIX-001 OBJ 文件 |
| **输入** | ingest → extract_geometry 完整链路 |
| **操作** | 调用 |
| **期望输出** | InternalMesh.vertices 数 = extract_geometry 输入区域顶点数总和; 字段无丢失; schema_version 一致 |
| **Mock 策略** | 无 (跨模块真实调用) |
| **覆盖需求** | UAI-FR-GEO-001~006, UAI-DATA-003 |
| **关联追踪** | IP-01, UAI-BD-FLOW-001 |

#### UAI-IT-CASE-002: Region 划分与 Geometry Evidence 引用一致

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | RegionSet (出 Ingestion/入 Geometry) |
| **前置条件** | FIX-001 (含 5 region 划分) |
| **输入** | 完整 ingest+geometry 链路 |
| **操作** | 调用 |
| **期望输出** | GeometryEvidence.region_id 与 Ingestion 输出的 region_set 元素 1:1 对应; 引用有效 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-001, UAI-DD-REL-001 |
| **关联追踪** | IP-01 |

#### UAI-IT-CASE-003: Mesh 退化不阻断 Geometry 完整 Evidence 产出

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | IntegrityValidator (注入警告), Geometry Engine |
| **前置条件** | FIX-001 + 注入 warnings (degenerate_triangle_count=4) |
| **输入** | ingest (有警告但通过) → extract_geometry |
| **操作** | 调用 |
| **期望输出** | Geometry Evidence 仍产出; warnings 在 ProcessingRun.stage_timeline 记录 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-002, UAI-NFR-OBS-002 |
| **关联追踪** | IP-01, UAI-BD-FUNC-013 |

#### UAI-IT-CASE-004: Ingestion Reject 后 Geometry 不被调用

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | Ingestion, Geometry Engine (spy) |
| **前置条件** | 故意非流形超阈值 fixture |
| **输入** | ingest → 预期 reject |
| **操作** | 调用 + 验证 spy |
| **期望输出** | Ingestion 返回 Err; Geometry Engine 完全未被调用 (spy 计数 = 0) |
| **Mock 策略** | Spy on Geometry Engine |
| **覆盖需求** | UAI-ERR-001, UAI-BD-FLOW-001 |
| **关联追踪** | IP-01, UAI-BD-ERR-001 |

#### UAI-IT-CASE-005: Geometry 调用模式 (并行 vs 串行)

| 项目 | 内容 |
|---|---|
| **类别** | performance |
| **关联组件** | Geometry Engine (UAI-DD-NFR-001 并行) |
| **前置条件** | FIX-001 (multi-region mesh) |
| **输入** | extract_geometry 并行 vs 串行调用 |
| **操作** | 对比两次输出 |
| **期望输出** | Map<RegionId, Evidence> 在忽略浮点末位误差后等价; 并行调用相对串行不改变输出 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-PERF-003 |
| **关联追踪** | IP-01, UAI-DD-NFR-001 |

#### UAI-IT-CASE-006: V1+ 新输入 (Point Cloud) → Geometry 适配

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | PointCloudAdapter, Geometry Engine |
| **前置条件** | fixture: pointcloud/v1/clean_plant.ply |
| **输入** | ingest(PC) → extract_geometry |
| **操作** | 调用 |
| **期望输出** | PC 重建为 mesh 后 Geometry Evidence 正常产出; warnings 含 'pc_to_mesh_reconstruction' |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-附录A.1 (V1+) |
| **关联追踪** | IP-01 (V1+) |

#### UAI-IT-CASE-007: Geometry 失败不阻断 Ingestion 已 Accepted 状态

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | Geometry Engine (注入 Err), Ingestion 状态保留 |
| **前置条件** | FIX-001 + Geometry 注入内部异常 |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | ProcessingRun.status = PartiallyCompleted; stage_timeline[stage=2] 含 warning + evidence_incomplete=true |
| **Mock 策略** | 无 (内部故障注入) |
| **覆盖需求** | UAI-ERR-002, UAI-NFR-OBS-002 |
| **关联追踪** | IP-01, UAI-DD-SEQ-§5.2 |

#### UAI-IT-CASE-008: Ingestion 元数据 (版本/来源) 透传到 Geometry Evidence

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | Ingestion 元数据 → ProcessingRun.asset_ref |
| **前置条件** | FIX-001 with custom asset_ref = 'test_asset_v1' |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | Geometry Evidence 可通过 region_id.asset_ref 追溯到原始资产 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-OBS-002, UAI-DATA-003 |
| **关联追踪** | IP-01, UAI-NFR-OBS-002 |


---

### IP-02: Ingestion → Topology Feature Engine

**集成方向**: `UAI-DD-MOD-001` → `UAI-DD-MOD-003`

**接口契约**: InternalMesh (出) → TopologyEvidence + RegionAdjacencyGraph (入)

**契约引用**: UAI-DD-IF-001, UAI-DD-DATA-§3.2

**关联追踪**: UAI-FR-TOP-001~006, UAI-BD-FUNC-002, UAI-DD-ALG-001

**测试目标**:
- Ingestion 输出能被 Topology 正确消费
- BottleneckScorer 仅产出 evidence 分数, 不产出布尔 joint 判定 (UAI-FR-TOP-006 强约束)
- Geometry 与 Topology 真正分离 (可独立调用, UAI-§46.1 自审)

**测试用例**:

#### UAI-IT-CASE-009: Topology Evidence 字段完整 + schema_version 一致

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | TopologyEngine output |
| **前置条件** | FIX-001 |
| **输入** | ingest → extract_topology |
| **操作** | 调用 |
| **期望输出** | TopologyEvidence 含 connectivity_component_id/boundary_flag/branch_count/loop_count/bottleneck_score; schema_version 与 InternalMesh 一致 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-001~006, UAI-DATA-003 |
| **关联追踪** | IP-02, UAI-BD-FUNC-002 |

#### UAI-IT-CASE-010: BottleneckScorer 强制仅产出 evidence_score (反例 fixture)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | BottleneckScorer (类型检查 + 行为) |
| **前置条件** | FIX-004 (哑铃形单一刚体, 已知高 Bottleneck 但物理不可动) |
| **输入** | 完整 ingest+topology 链路 |
| **操作** | 调用 + 字段检查 |
| **期望输出** | bottleneck_score 高 (>0.7); 但 TopologyEvidence 与 Region Adjacency 中**不存在** is_joint/joint_type 字段 (编译期 + 序列化验证) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-006 (强约束) ★ 关键集成点 |
| **关联追踪** | IP-02, UAI-BD-FUNC-002, UAI-§46.1 自审 |

#### UAI-IT-CASE-011: Geometry 与 Topology 真正分离 (可独立调用)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | Geometry Engine, Topology Engine |
| **前置条件** | FIX-001 |
| **输入** | (a) 仅 ingest → extract_geometry; (b) 仅 ingest → extract_topology |
| **操作** | 两轮独立调用 |
| **期望输出** | 两轮互不依赖 (无相互调用); 各自 Evidence 独立可消费 |
| **Mock 策略** | Spy on cross-call (应都为 0) |
| **覆盖需求** | UAI-§46.1 自审, UAI-BD-FUNC-001/002 |
| **关联追踪** | IP-02, UAI-§46.1 |

#### UAI-IT-CASE-012: Region Adjacency Graph 跨模块可消费

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | RegionAdjacencyBuilder, Decomposition (下游消费者) |
| **前置条件** | FIX-001 (multi-region) |
| **输入** | 完整 ingest+topology → decomposition 串联 |
| **操作** | 调用 + 检查 RegionGraph |
| **期望输出** | RegionAdjacencyGraph 节点数 = region 数; 边数 ≥ PART_OF 边数; 引用有效 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-005, UAI-DD-REL-001 |
| **关联追踪** | IP-02 + IP-04 |

#### UAI-IT-CASE-013: Topology 并行调用顺序约定

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | Topology Engine (UAI-DD-NFR-001) |
| **前置条件** | FIX-001 (large multi-region) |
| **输入** | extract_topology 并行模式 |
| **操作** | Spy + 输出比对 |
| **期望输出** | 并行调用不改变输出; 内部各 Estimator 互相独立 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-PERF-003, UAI-DD-NFR-001 |
| **关联追踪** | IP-02 |

#### UAI-IT-CASE-014: Topology 失败不阻断链路其他阶段

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | Topology Engine (注入 Err) |
| **前置条件** | FIX-001 + 注入 partial fail |
| **输入** | 完整 ingest+topology+后续 |
| **操作** | 调用 |
| **期望输出** | 失败 region: evidence_incomplete=true; 成功 region 继续; 后续 Decomposition 仍可基于 partial evidence 运行 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-002, UAI-NFR-OBS-002 |
| **关联追踪** | IP-02, UAI-DD-SEQ-§5.2 |

#### UAI-IT-CASE-015: Geometry + Topology 输出可被 Decomposition 同时消费

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | Geometry + Topology outputs → Decomposition input |
| **前置条件** | FIX-001 |
| **输入** | ingest → (geometry || topology) → decomposition (实际是 002+003 同步输出供 004 消费) |
| **操作** | 调用 + 验证 decomposition 收到完整 evidence |
| **期望输出** | Decomposition 收到 (geometry_map, topology_map, region_adjacency); 三者都非空 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-BD-FLOW-001, UAI-SEQ-§5.1 |
| **关联追踪** | IP-02 + IP-04 |


---

### IP-03: Geometry + Topology → Structural Decomposition

**集成方向**: `UAI-DD-MOD-002/003` → `UAI-DD-MOD-004`

**接口契约**: (GeometryEvidence, TopologyEvidence, RegionAdjacency) → Structural Part Graph

**契约引用**: UAI-DD-IF-005 (Provider), UAI-DD-REL-001

**关联追踪**: UAI-FR-DEC-001~004, UAI-FR-GRAM-001~003, UAI-DD-ALG-002

**测试目标**:
- Geometry/Topology 证据被 Decomposition 正确解读为规则触发
- Bottleneck 证据分数驱动 Bottleneck Rule 触发, 不直接产出 Joint 判定
- Structural Part Graph 满足层级树不变量
- 拆分可追溯 (UAI-FR-GRAM-002)

**测试用例**:

#### UAI-IT-CASE-016: 高 Bottleneck 证据触发拆分 (Bottleneck Rule)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | BottleneckScorer → Bottleneck Rule → DecompositionController |
| **前置条件** | FIX-004 (高 Bottleneck) |
| **输入** | 完整 ingest+geometry+topology+decomposition |
| **操作** | 调用 + 检查 PartGraph |
| **期望输出** | 高 Bottleneck region 触发继续拆分; PartGraph 节点含 triggering_rules=[Bottleneck Rule] |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001, UAI-FR-GRAM-002, UAI-FR-TOP-006 |
| **关联追踪** | IP-03, UAI-DD-MOD-004 |

#### UAI-IT-CASE-017: Symmetry Rule 触发产生 SYMMETRIC_WITH 边

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | SymmetryAnalyzer → Symmetry Rule |
| **前置条件** | edge_cases/symmetric_arms.obj (symmetry_score=0.9) |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | PartGraph 节点间含 SYMMETRIC_WITH 边; 边携带 symmetry_score 引用 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001, UAI-FR-GEO-004 |
| **关联追踪** | IP-03 |

#### UAI-IT-CASE-018: 未知类别 (FIX-003) 仍产出非空 PartGraph

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | Decomposition Controller |
| **前置条件** | FIX-003 (未知/虚构类别, 训练库外) |
| **输入** | 完整 ingest+geometry+topology+decomposition |
| **操作** | 调用 |
| **期望输出** | PartGraph 非空; 不抛 'unknown category' 异常; 至少 1 个 Part 节点 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-003, UAI-FR-DEC-004 ★ 核心 KPI |
| **关联追踪** | IP-03, UAI-FR-DEC-004 |

#### UAI-IT-CASE-019: PartGraph 层级树不变量

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | PartGraphBuilder |
| **前置条件** | 30 组随机 evidence 上下文 |
| **输入** | decomposition 串联 |
| **操作** | 属性测试: 验证 PartGraph 结构 |
| **期望输出** | (1) 严格层级树 (除 PART_OF 边外无环); (2) 根唯一 (asset 节点); (3) 每节点有 triggering_rules 字段非空 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-001, UAI-FR-GRAM-002 |
| **关联追踪** | IP-03 |

#### UAI-IT-CASE-020: THRESHOLD_CONTINUE 配置跨模块生效

| 项目 | 内容 |
|---|---|
| **类别** | config |
| **关联组件** | DecompositionController (config 注入) |
| **前置条件** | FIX-001 with thresholds.continue_decompose=0.9 (高阈值) |
| **输入** | 完整链路 |
| **操作** | 对比默认阈值 vs 自定义阈值 |
| **期望输出** | 默认阈值下 PartGraph 节点数 = N1; 自定义 0.9 下 N2 <= N1 (拆分更保守) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-002, UAI-DD-ALG-002 |
| **关联追踪** | IP-03 |

#### UAI-IT-CASE-021: evidence_incomplete 区域触发最少拆分

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | DecompositionController (handling incomplete evidence) |
| **前置条件** | FIX-001 + 注入 1 个 region evidence_incomplete=true |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | incomplete region 仍参与拆分, 但拆分保守 (terminate early); warnings 记录 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | IP-03, UAI-DD-SEQ-§5.2 |

#### UAI-IT-CASE-022: Chain Rule 触发产生 CHAIN_OF 关系

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | Chain Rule (GrammarRuleEngine) |
| **前置条件** | edge_cases/chain_structure.obj (明显链式结构) |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | Chain Rule 触发; PartGraph 中相邻 part 间产生 CHAIN_OF 边 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001 |
| **关联追踪** | IP-03 |

#### UAI-IT-CASE-023: Hub Rule 触发识别 hub 节点

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | Hub Rule |
| **前置条件** | edge_cases/hub_structure.obj (一个中心多分支结构) |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | Hub Rule 触发; 识别出 hub 节点 (PART.role=hub) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001, UAI-BD-DSL-002 |
| **关联追踪** | IP-03 |


---

### IP-04: Structural Decomposition → Retrieval Coordinator

**集成方向**: `UAI-DD-MOD-004` → `UAI-DD-MOD-005`

**接口契约**: Structural Part Graph → Region feature vectors → Similar Pattern candidates

**契约引用**: UAI-DD-IF-005 (Vector/Graph Provider), UAI-BD-FUNC-004

**关联追踪**: UAI-FR-VEC-001~004, UAI-FR-GRAPH-001~003, UAI-BD-FLOW-001

**测试目标**:
- Part Graph 的 Region 向量化后被 Vector Store 查询
- Vector → Graph 顺序约定 (Vector 先, Graph 后)
- Similar Pattern 候选含 pattern_ref/vector_similarity/graph_match_score
- Provider 切换集成 (UAI-NFR-EXT-001)

**测试用例**:

#### UAI-IT-CASE-024: Vector → Graph 调用顺序

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | VectorQueryClient, GraphMatcher |
| **前置条件** | FIX-001 PartGraph 含 3 region |
| **输入** | 完整 retrieve() 调用 |
| **操作** | Spy 验证调用序列 |
| **期望输出** | Vector 必先调用, Graph 调用次数 ≤ Vector 返回数; 顺序固定 |
| **Mock 策略** | Spy VectorStore/GraphStore |
| **覆盖需求** | UAI-FR-VEC-003 (Vector→Graph 顺序) |
| **关联追踪** | IP-04, UAI-BD-FUNC-004 |

#### UAI-IT-CASE-025: Region Vector 字段被 Vector Store 正确接收

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PartGraph → vector conversion |
| **前置条件** | FIX-001 PartGraph |
| **输入** | retrieve 完整链路 |
| **操作** | Spy 验证 vector payload |
| **期望输出** | vector 字段为 GeometryVector + TopologyVector 拼接; 维度符合 spec; 数值范围合理 |
| **Mock 策略** | Spy on VectorStore.query |
| **覆盖需求** | UAI-FR-VEC-001, UAI-FR-VEC-002 |
| **关联追踪** | IP-04 |

#### UAI-IT-CASE-026: Provider 切换: Mock ↔ Real 集成等价

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | VectorQueryClient, GraphMatcher |
| **前置条件** | 配置切换 VectorStore impl (Mock vs Real-Local) |
| **输入** | 同 retrieve 调用, 不同 impl |
| **操作** | 两轮调用 |
| **期望输出** | 返回结构一致; 调用方 (PartGraph → retrieve 链路) 无修改; 仅配置切换 |
| **Mock 策略** | 两套 VectorStore impl (含 Local real impl) |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-POC-EXIT-008 |
| **关联追踪** | IP-04, UAI-DEPLOY-CONF-001 |

#### UAI-IT-CASE-027: 空 PartGraph 安全处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | Retrieval Coordinator |
| **前置条件** | PartGraph = empty (无 region 拆分成功) |
| **输入** | retrieve |
| **操作** | 调用 |
| **期望输出** | Ok(List::new()); 后续 LLM Adapter 收到空候选仍可降级 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | IP-04 |

#### UAI-IT-CASE-028: 候选排名稳定性 (Vector+Graph 联动)

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | PatternCandidateRanker |
| **前置条件** | 20 组 PartGraph + Mock 候选 |
| **输入** | retrieve 完整 |
| **操作** | 属性测试: final_score 一致性 |
| **期望输出** | rank 严格降序; final_score = α·sim + β·match (α+β=1) |
| **Mock 策略** | Mock Vector + Graph |
| **覆盖需求** | UAI-FR-VEC-003, UAI-FR-GRAPH-002 |
| **关联追踪** | IP-04 |

#### UAI-IT-CASE-029: Vector Store 不可用降级

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | VectorQueryClient (注入 unavailable) |
| **前置条件** | Mock Vector Store 不可达 |
| **输入** | retrieve |
| **操作** | 调用 |
| **期望输出** | Err(ProviderUnavailable); ProcessingRun.degraded_mode_flags += RetrievalSkipped; 后续 LLM 假设基于规则驱动降级 |
| **Mock 策略** | Mock Vector Store 不可用 |
| **覆盖需求** | UAI-ERR-002, UAI-NFR-EXT-001 |
| **关联追踪** | IP-04, UAI-DD-SEQ-§5.2 |

#### UAI-IT-CASE-030: K 参数 (top_k) 跨模块传递正确

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | VectorQueryClient |
| **前置条件** | k=10 (config) |
| **输入** | retrieve(k=10) |
| **操作** | Spy on Vector query |
| **期望输出** | Mock VectorStore.query 收到 top_k=10; 返回最多 10 个 |
| **Mock 策略** | Spy Vector |
| **覆盖需求** | UAI-FR-VEC-002 |
| **关联追踪** | IP-04 |

#### UAI-IT-CASE-031: Graph Store 错误传播 (不中断整体)

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | GraphMatcher (注入 Err) |
| **前置条件** | Mock Graph Store 不可用, Vector 正常 |
| **输入** | retrieve |
| **操作** | 调用 |
| **期望输出** | 返回 Vector 候选 (无 graph_score); degraded_mode_flags += GraphMatchSkipped; 不 panic |
| **Mock 策略** | Mock Graph Store 不可用 |
| **覆盖需求** | UAI-ERR-002, UAI-NFR-EXT-001 |
| **关联追踪** | IP-04 |


---

### IP-05: Retrieval + Evidence Summarizer → LLM Reasoning Adapter → DSL Hypotheses

**集成方向**: `UAI-DD-MOD-002/003/004/005` → `UAI-DD-MOD-007`

**接口契约**: (GeometryTopologyEvidence, SimilarPattern) → StructuredEvidence summary → DSL Hypotheses list

**契约引用**: UAI-DD-IF-005 (LLM Provider), UAI-BD-FUNC-005

**关联追踪**: UAI-FR-AI-001~006, UAI-NFR-EXT-001, UAI-DD-SEQ-§5.2

**测试目标**:
- EvidenceSummarizer 压缩为 LLM 友好格式 (UAI-FR-AI-001 严禁原始几何)
- SimilarPattern 候选被注入 LLM 上下文
- LLM 输出主+备选假设 (UAI-FR-AI-003)
- 降级路径: LLM 失败触发 GrammarRuleEngine 规则驱动假设

**测试用例**:

#### UAI-IT-CASE-032: EvidenceSummarizer 跨模块字段正确压缩

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | EvidenceSummarizer (MOD-007 内部) |
| **前置条件** | FIX-001 完整 evidence (30+ 字段) |
| **输入** | summary = summarize(geometry, topology, similar_patterns) |
| **操作** | 调用 + token 计数 |
| **期望输出** | summary 字符串不含 vertices/faces 数组; token 数 < 2000 (建议阈值); 关键统计字段保留 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-001 (严禁原始数据) |
| **关联追踪** | IP-05, UAI-FR-AI-001 |

#### UAI-IT-CASE-033: SimilarPattern 候选注入 LLM prompt

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PromptComposer |
| **前置条件** | SimilarPattern 候选 3 个 |
| **输入** | compose_prompt(evidence_summary, similar_patterns) |
| **操作** | 调用 + 检查 prompt |
| **期望输出** | prompt 含 similar_patterns 字段; 序列化格式稳定 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-002, UAI-FR-VEC-002 |
| **关联追踪** | IP-05 |

#### UAI-IT-CASE-034: LLM 返回主+备选假设 (UAI-FR-AI-003)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | LlmProviderClient, DslResponseParser, HypothesisRanker |
| **前置条件** | Mock LLM 预设 1 主 + 2 备选 (UAI-MOCK-001 Part C.1 mode=Normal) |
| **输入** | 完整 invoke → parse → rank |
| **操作** | 调用 |
| **期望输出** | List<DslCandidate> 长度 ≥ 2; is_alternative 字段至少 1 个 true; rank 填充 0..N-1 |
| **Mock 策略** | Mock LLM Provider |
| **覆盖需求** | UAI-FR-AI-003 ★ 核心 |
| **关联追踪** | IP-05 |

#### UAI-IT-CASE-035: LLM 超时降级路径

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | LlmProviderClient (timeout), UAI-DD-MOD-007-FALLBACK |
| **前置条件** | Mock LLM 阻塞 timeout_ms=200ms |
| **输入** | 完整 invoke (timeout=200ms) |
| **操作** | 调用 |
| **期望输出** | Err(Timeout); Fallback 路径生成规则驱动假设 (基于 GrammarRuleEngine 现有 rules); degraded_mode_flags += LlmDegraded |
| **Mock 策略** | Mock LLM 阻塞 |
| **覆盖需求** | UAI-ERR-002, UAI-DD-SEQ-§5.2, UAI-BD-RISK-001 |
| **关联追踪** | IP-05, UAI-BD-FUNC-005 |

#### UAI-IT-CASE-036: LLM 返回不可解析 DSL 降级

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslResponseParser, DslValidator, Fallback |
| **前置条件** | Mock LLM 返回非 JSON / 截断字符串 (UAI-MOCK-001 Part C.1 mode=UnparsableDsl) |
| **输入** | 完整 invoke → parse → validate |
| **操作** | 调用 |
| **期望输出** | parse/validate 失败 → Fallback 路径生成规则驱动假设; degraded_mode_flags += LlmDegraded + DslUnparsable |
| **Mock 策略** | Mock LLM 不可解析 |
| **覆盖需求** | UAI-ERR-002, UAI-DD-SEQ-§5.2, UAI-POC-EXIT-003 |
| **关联追踪** | IP-05, UAI-POC-EXIT-003 |

#### UAI-IT-CASE-037: Provider 切换 (Mock → Local 真实 LLM)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | LlmProviderClient |
| **前置条件** | config 切换 LlmProvider (Mock vs Local-GPT4All) |
| **输入** | 同 invoke, 不同 impl |
| **操作** | 两轮调用 |
| **期望输出** | 调用方无修改; 输出结构 (List<DslCandidate>) 一致; 仅 timeout 行为可能因真实模型推理时间不同 |
| **Mock 策略** | Mock + Local impl |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-POC-EXIT-008 |
| **关联追踪** | IP-05 |

#### UAI-IT-CASE-038: 每假设附触发规则引用 (UAI-FR-AI-004)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DslResponseParser, HypothesisRanker |
| **前置条件** | Mock LLM 返回含 triggering_rules 的 dsl candidates |
| **输入** | 完整 invoke → parse |
| **操作** | 调用 + 检查字段 |
| **期望输出** | 每个 DslCandidate 含 triggering_rules 字段; 字段非空; 与 UAI-FR-GRAM-002 兼容 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-004, UAI-FR-GRAM-002 |
| **关联追踪** | IP-05 |

#### UAI-IT-CASE-039: LLM 假设含 source_rule_refs (DSL 端到端可解释)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DslSerializer, GrammarRuleEngine |
| **前置条件** | 完整链路 |
| **输入** | decomposition → retrieve → invoke |
| **操作** | 调用 + 检查 dsl.source_rule_refs |
| **期望输出** | DslCandidate 序列化时携带 source_rule_refs; 可追溯到 GrammarRuleEngine 触发规则 |
| **Mock 策略** | Mock LLM |
| **覆盖需求** | UAI-FR-GRAM-002, UAI-DD-DSL-005 |
| **关联追踪** | IP-05, UAI-DD-DSL-005 |


---

### IP-06: DSL Hypothesis → Rig Compiler

**集成方向**: `UAI-DD-MOD-007` → `UAI-DD-MOD-008`

**接口契约**: DslCandidate → DSL text → Structural Graph → Articulation Graph → Universal Rig Graph → Skeleton/Skinning/Constraints

**契约引用**: UAI-DD-IF-005 (Provider), UAI-BD-FUNC-006, UAI-DD-MOD-008

**关联追踪**: UAI-FR-DSL-003~004, UAI-FR-RIG-001~006, UAI-DD-MOD-008

**测试目标**:
- DslValidator 校验过的 DSL 被 Compiler 四段链正确处理
- 每段编译可独立失败并报告 stage
- Universal Rig Graph 与 DslCandidate 字段对应 (Round-trip)
- Snapshot 一致性 (相同 DSL 输入相同输出)

**测试用例**:

#### UAI-IT-CASE-040: DSL 四段编译链完整

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | DslToStructuralGraph → StructuralToArticulation → ArticulationToRig → Exporter |
| **前置条件** | valid_simple.dsl (含 hinge+ball joint) |
| **输入** | 完整 compile() |
| **操作** | 调用 |
| **期望输出** | 每段产出对应结构; 最终含 Skeleton + Joints + Skinning; 节点数 > 0 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001~003, UAI-FR-DSL-003 |
| **关联追踪** | IP-06, UAI-DD-MOD-008 |

#### UAI-IT-CASE-041: 编译失败不产出部分 Rig (UAI-FR-DSL-003 确定性)

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | ArticulationToRigCompiler (注入 Err) |
| **前置条件** | valid dsl + 注入第 3 段失败 |
| **输入** | 完整 compile |
| **操作** | 调用 |
| **期望输出** | Err(CompileError{stage: 'ArticulationToRig', reason, dsl_fragment_ref}); **不返回** partial_rig |
| **Mock 策略** | 无 (内部故障) |
| **覆盖需求** | UAI-FR-DSL-003 (确定性) ★ 强约束 |
| **关联追踪** | IP-06, UAI-BD-FUNC-006 |

#### UAI-IT-CASE-042: Snapshot 一致性 (黄金主测试)

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | Compiler 全链 |
| **前置条件** | 50 个 dsl 输入 (含正常/边界) |
| **输入** | compile 多次 |
| **操作** | 属性测试: 跨运行一致性 |
| **期望输出** | 相同输入跨运行输出字节级一致 (浮点 deterministic mode) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DSL-003 |
| **关联追踪** | IP-06 |

#### UAI-IT-CASE-043: source_rule_refs 端到端保留 (UAI-FR-GRAM-002)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 Compiler |
| **前置条件** | dsl with source_rule_refs=[BottleneckRule, SymmetryRule] |
| **输入** | 完整 compile |
| **操作** | 调用 + 字段追踪 |
| **期望输出** | UniversalRigGraph 每个节点保留 source_rule_refs; SkeletonExporter 输出仍可追溯 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-002, UAI-BD-DSL-004 |
| **关联追踪** | IP-06 |

#### UAI-IT-CASE-044: Skinning 区域完整覆盖 mesh

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | SkinningRegionEstimator |
| **前置条件** | FIX-001 mesh + 编译输出 |
| **输入** | estimate |
| **操作** | 属性测试: 覆盖度 |
| **期望输出** | 所有 mesh 顶点至少被 1 个 region 覆盖; 无 orphan vertex; Σ weight = 1.0 (容差) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-004, UAI-FR-PHY-006 (weight discontinuity) |
| **关联追踪** | IP-06 |

#### UAI-IT-CASE-045: V1+ Soft 原语编译 (Muscle/Tendon)

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | V1+ Exporter (MuscleExporter, TendonExporter) |
| **前置条件** | dsl with muscle+tendon declaration |
| **输入** | 完整 compile |
| **操作** | 调用 |
| **期望输出** | UniversalRigGraph 含 Muscle + Tendon 原语; 与 Hinge/Ball 并存 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001, UAI-REQ-附录A.2 (V1+) |
| **关联追踪** | IP-06 (V1+), UAI-UT-CASE-151 |

#### UAI-IT-CASE-046: DslValidator 拒绝后 Compiler 不被调用

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslValidator, Compiler (spy) |
| **前置条件** | 故意非法 dsl (语义错误) |
| **输入** | validate → compile |
| **操作** | 调用 + spy |
| **期望输出** | validate 拒绝; Compiler 完全不被调用; error 传递到上层 |
| **Mock 策略** | Spy Compiler |
| **覆盖需求** | UAI-ERR-001, UAI-DD-DSL-006 |
| **关联追踪** | IP-06, UAI-UT-CASE-052 |

#### UAI-IT-CASE-047: CompileError 错误码体系 (UAI-ERRC-2002)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CompileError 结构 |
| **前置条件** | 故意非法 dsl |
| **输入** | compile |
| **操作** | 调用 |
| **期望输出** | Err 携带 error_code = UAI-ERRC-2002 (DSL 编译失败); 含 stage + reason + dsl_fragment_ref |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-002, UAI-ERRC-§9 |
| **关联追踪** | IP-06, UAI-DD-ERRCODE-§9 |


---

### IP-07: Rig Hypothesis → Physics Validation Coordinator

**集成方向**: `UAI-DD-MOD-008` → `UAI-DD-MOD-009`

**接口契约**: UniversalRigGraph + MotionProbe → ValidationReport

**契约引用**: UAI-DD-IF-005 (Physics Provider), UAI-BD-FUNC-007, UAI-DD-MOD-009

**关联追踪**: UAI-FR-PHY-001~009, UAI-NFR-EXT-001, UAI-DD-DATA-§3.4

**测试目标**:
- Rig Graph 被正确转换为 Physics Engine 仿真输入
- MotionProbeGenerator 对每个 Joint 独立探测
- Physics MVP 三项 (Penetration/Stretching/Joint Instability) 必填
- 降级路径: Physics 不可用 validation_skipped=true

**测试用例**:

#### UAI-IT-CASE-048: MotionProbeGenerator 对每 Joint 独立探测

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MotionProbeGenerator (MOD-009 内部) |
| **前置条件** | RigGraph 含 3 Joints (Hinge/Ball/Fixed) |
| **输入** | generate(rig, config) |
| **操作** | 调用 + 检查 probes |
| **期望输出** | MotionProbe 数 ≥ 3; 每个 Joint 至少 1 个 Probe |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-PHY-001 |
| **关联追踪** | IP-07, UAI-DD-MOD-009 |

#### UAI-IT-CASE-049: ValidationReport MVP 三项必填

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | Mock Physics 返回完整 metrics |
| **输入** | 完整 simulate → build_report |
| **操作** | 调用 |
| **期望输出** | Report 含 penetration_detected (Bool), stretching_score (Float32), joint_instability_score (Float32); 三项均非 null |
| **Mock 策略** | Mock Physics (preset) |
| **覆盖需求** | UAI-FR-PHY-002~004, UAI-REQ-§39 (MVP) |
| **关联追踪** | IP-07, UAI-UT-CASE-083 |

#### UAI-IT-CASE-050: Provider 切换: Mock ↔ Local Physics (Rapier)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PhysicsEngineClient |
| **前置条件** | config 切换 Physics impl |
| **输入** | 同 simulate, 不同 impl |
| **操作** | 两轮调用 |
| **期望输出** | 调用方无修改; Report 结构一致; 仅物理仿真行为可能不同 (真实仿真 vs 预置) |
| **Mock 策略** | Mock + Real-Local impl |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-POC-EXIT-008 |
| **关联追踪** | IP-07, UAI-DEPLOY-CONF-001 |

#### UAI-IT-CASE-051: 物理引擎不可用降级

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | PhysicsEngineClient (注入 unavailable) |
| **前置条件** | Mock Physics 不可用 |
| **输入** | 完整 simulate |
| **操作** | 调用 |
| **期望输出** | Report.validation_skipped=true; overall_pass=null (非 false!); degraded_mode_flags += PhysicsSkipped |
| **Mock 策略** | Mock Physics 不可达 |
| **覆盖需求** | UAI-DD-SEQ-§5.2, UAI-ERR-002, UAI-BD-RISK-001 |
| **关联追踪** | IP-07, UAI-POC-EXIT-004 |

#### UAI-IT-CASE-052: 物理仿真超时

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | PhysicsEngineClient (timeout) |
| **前置条件** | Mock Physics 阻塞 timeout_ms |
| **输入** | simulate 设置 timeout=100ms |
| **操作** | 调用 |
| **期望输出** | Err(PhysicsError::Timeout) 接近 timeout; 不挂起; 假设进入降级处理 |
| **Mock 策略** | Mock Physics 阻塞 |
| **覆盖需求** | UAI-ERR-002, UAI-DD-IF-005 |
| **关联追踪** | IP-07 |

#### UAI-IT-CASE-053: 多假设独立验证 (并行)

| 项目 | 内容 |
|---|---|
| **类别** | performance |
| **关联组件** | ValidationMetricsCollector (并行) |
| **前置条件** | 3 个 hypotheses (主+2 备选) |
| **输入** | simulate all 3 |
| **操作** | Spy + 验证并行 |
| **期望输出** | 3 个 ValidationReport (各对应 1 假设); 可并行执行; 报告 schema_version 一致 |
| **Mock 策略** | Mock Physics |
| **覆盖需求** | UAI-FR-PHY-008 (驱动修正/重排序), UAI-NFR-PERF-003 |
| **关联追踪** | IP-07, UAI-UT-CASE-082 |

#### UAI-IT-CASE-054: Penetration 检出触发 UAI-ERRC-3001 报告

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | Mock Physics preset: penetration=true |
| **输入** | simulate + build |
| **操作** | 调用 |
| **期望输出** | Report.penetration_detected=true; error_code 关联 UAI-ERRC-3001; overall_pass=false |
| **Mock 策略** | Mock Physics (preset) |
| **覆盖需求** | UAI-FR-PHY-002, UAI-ERRC-§9, UAI-UT-CASE-085 |
| **关联追踪** | IP-07, UAI-UT-CASE-085 |

#### UAI-IT-CASE-055: V1+ Volume Loss 验证 (Research)

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | ValidationMetricsCollector (V1+ 扩展) |
| **前置条件** | Mock Physics V1+ preset: volume_loss_score > 0.5 |
| **输入** | simulate |
| **操作** | 调用 |
| **期望输出** | Report.volume_loss_score = 0.6; V1+ 字段填充; 仍与 MVP 三项共存 |
| **Mock 策略** | Mock Physics (V1+ preset) |
| **覆盖需求** | UAI-FR-PHY-003 (V1), UAI-REQ-附录A.2 |
| **关联追踪** | IP-07 (V1+) |


---

### IP-08: Validation Report + LLM Self-Conf + Retrieval + Rule → Confidence

**集成方向**: `UAI-DD-MOD-004/005/007/009` → `UAI-DD-MOD-010`

**接口契约**: (rule_evidence, retrieval_similarity, llm_conf, physics_score) → ConfidenceData + Explanation

**契约引用**: UAI-BD-FUNC-008, UAI-DD-MOD-010-A, UAI-DD-ALG-003

**关联追踪**: UAI-FR-CONF-001~003, UAI-DD-MOD-010

**测试目标**:
- ConfidenceCalculator 跨 4 个数据源加权计算
- 降级模式下对应分量降权 (不虚报)
- 正负证据分别记录 (UAI-FR-CONF-002)
- rank 排序影响后续 HIL 流程

**测试用例**:

#### UAI-IT-CASE-056: ConfidenceCalculator 加权跨模块数据源

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | EvidenceAggregator, ConfidenceCalculator |
| **前置条件** | 4 源数据: rule=0.8, retrieval=0.6, llm=0.7, physics=0.9 |
| **输入** | calculate(weights=[0.3, 0.2, 0.2, 0.3]) |
| **操作** | 调用 |
| **期望输出** | final = 0.3·0.8 + 0.2·0.6 + 0.2·0.7 + 0.3·0.9 = 0.78 (容差 ±0.01) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001, UAI-DD-MOD-010-A |
| **关联追踪** | IP-08, UAI-UT-CASE-091 |

#### UAI-IT-CASE-057: LlmDegraded 跨模块传播降权

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | ConfidenceCalculator (handling LlmDegraded) |
| **前置条件** | 上游 LLM Timeout 降级 → hypothesis.llm_self_confidence=null |
| **输入** | 完整链路 → calculate |
| **操作** | 调用 |
| **期望输出** | llm 分量权重降低 (建议 0.5x); 其他分量归一化; final 仍 ∈ [0, 1]; 不虚报高置信度 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-SEQ-§5.2, UAI-BD-RISK-001 |
| **关联追踪** | IP-08, UAI-UT-CASE-092 |

#### UAI-IT-CASE-058: PhysicsSkipped 跨模块传播降权

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | ConfidenceCalculator (handling PhysicsSkipped) |
| **前置条件** | 上游 Physics 不可用 → validation_skipped=true |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | physics 分量降权 (0.5x); final ∈ [0, 1]; 不虚报 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-SEQ-§5.2 |
| **关联追踪** | IP-08, UAI-UT-CASE-093 |

#### UAI-IT-CASE-059: 正负证据区分 (UAI-FR-CONF-002)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | EvidenceAggregator |
| **前置条件** | hypothesis h 含 positive=[rule_evidence, retrieval_match], negative=[no_motion_data, low_symmetry] |
| **输入** | 完整链路 |
| **操作** | 调用 + 字段检查 |
| **期望输出** | Explanation.positive_evidence / .negative_evidence 分别填充; 互不混合 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-002 |
| **关联追踪** | IP-08, UAI-UT-CASE-094 |

#### UAI-IT-CASE-060: 多假设排序跨模块生效 (HIL 焦点)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ConfidenceCalculator, MOD-011 (下游消费者) |
| **前置条件** | 3 假设, 不同 (rule, llm, physics) 组合 |
| **输入** | 完整链路 |
| **操作** | 调用 + 验证 rank 与 HIL 焦点 |
| **期望输出** | rank 严格降序; list_low_confidence_hypotheses 正确标记 < 0.5 假设 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001, UAI-FR-HIL-005 |
| **关联追踪** | IP-08, IP-10 |

#### UAI-IT-CASE-061: Validation 失败驱动假设重排序 (UAI-FR-PHY-008)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | Physics → Confidence 联动 |
| **前置条件** | h1: physics_pass=true, h2: physics_pass=false |
| **输入** | 完整 simulate → calculate → rank |
| **操作** | 调用 |
| **期望输出** | h1 rank 优于 h2 (即使 h2 其他证据更好); validation 失败确实驱动排序 |
| **Mock 策略** | Mock Physics (pass/fail) |
| **覆盖需求** | UAI-FR-PHY-008 ★ 闭环 |
| **关联追踪** | IP-08, UAI-UT-CASE-100 |

#### UAI-IT-CASE-062: V1+ Confidence Calibration 评估 (UAI-FR-CONF-003)

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | calibration export (V1+ 离线工具) |
| **前置条件** | 100 对 (predicted, actual) 校准数据 |
| **输入** | export_calibration_data |
| **操作** | 调用 + 计算 ECE/Brier |
| **期望输出** | 可计算 ECE / Brier Score; JSON 序列化可读 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-003, UAI-REQ-OI-02 |
| **关联追踪** | IP-08, UAI-UT-CASE-099 |


---

### IP-09: Confidence + Validation → CLI/API Response

**集成方向**: `UAI-DD-MOD-010/009/008` → `UAI-DD-MOD-013`

**接口契约**: ConfidenceData + ValidationReport + UniversalRigGraph → CLI Response / HTTP Response

**契约引用**: UAI-DD-IF-001~004, UAI-§8.0 统一响应封装

**关联追踪**: UAI-API-001~004, UAI-NFR-OBS-001~003, UAI-BD-FLOW-001

**测试目标**:
- CLI/API Response 字段映射完整
- 三段式封装 (status/data/error) 跨模块一致
- ProcessingRun.stage_timeline 完整记录跨模块轨迹
- degraded_mode_flags 在 Response 中可见

**测试用例**:

#### UAI-IT-CASE-063: CLI submit → result 完整链路

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MOD-013 (CLI), MOD-001~010 (下游) |
| **前置条件** | FIX-001 |
| **输入** | uai submit test.obj → uai result <run_id> |
| **操作** | CLI 执行 |
| **期望输出** | result 输出含 structural_part_graph, hypotheses 摘要, validation_reports, confidence_data, degraded_mode_flags (空), processing_run.stage_timeline 完整 |
| **Mock 策略** | Mock Provider (UAI-MOCK-001) |
| **覆盖需求** | UAI-API-001~004, UAI-NFR-OBS-002 |
| **关联追踪** | IP-09, UAI-DD-IF-§8.0 |

#### UAI-IT-CASE-064: ProcessingRun 状态机跨模块转移

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ProcessingRun (跨模块共享) |
| **前置条件** | FIX-001 |
| **输入** | 完整 CLI submit → result |
| **操作** | 调用 + 检查状态 |
| **期望输出** | 状态序列: Accepted → Running → Completed; stage_timeline 阶段 1-10 全部记录 (实际参与的) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-OBS-002, UAI-DD-NFR-002 |
| **关联追踪** | IP-09, UAI-UT-CASE-121 |

#### UAI-IT-CASE-065: degraded_mode_flags 跨模块聚合

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | degraded_mode_flags (跨模块聚合) |
| **前置条件** | FIX-001 + Mock LLM Timeout + Mock Physics 不可用 |
| **输入** | 完整 CLI submit → result |
| **操作** | 调用 + 检查 flags |
| **期望输出** | degraded_mode_flags 含 [LlmDegraded, PhysicsSkipped]; CLI 输出显示 |
| **Mock 策略** | Mock LLM (timeout) + Mock Physics (unavailable) |
| **覆盖需求** | UAI-NFR-OBS-001, UAI-REQ-§46 验证 |
| **关联追踪** | IP-09, UAI-POC-EXIT-003/004 |

#### UAI-IT-CASE-066: CLI correct 写入 Experience Graph

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MOD-013, MOD-011, ExperienceGraphStore |
| **前置条件** | 已有 run_id 与 hypothesis_id |
| **输入** | uai correct <hypothesis_id> --value <...> |
| **操作** | CLI 执行 |
| **期望输出** | CorrectionRecord 写入 ExperienceGraph; CLI 返回 correction_id; 后续可查询 |
| **Mock 策略** | In-memory ExperienceGraphStore |
| **覆盖需求** | UAI-FR-HIL-001, UAI-FR-HIL-004 |
| **关联追踪** | IP-09 + IP-10 |

#### UAI-IT-CASE-067: CLI batch-submit 异步队列

| 项目 | 内容 |
|---|---|
| **类别** | performance |
| **关联组件** | MOD-013 (batch), MOD-001~010 |
| **前置条件** | 10 个 .obj fixture |
| **输入** | uai batch-submit <dir> |
| **操作** | CLI 执行 |
| **期望输出** | 10 个 run_id; 不阻塞; 总耗时 < 60s (PoC Mock 模式) |
| **Mock 策略** | Mock Provider |
| **覆盖需求** | UAI-NFR-PERF-002, UAI-PERF-批量 |
| **关联追踪** | IP-09, UAI-UT-CASE-124 |

#### UAI-IT-CASE-068: CLI export 跨模块导出

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MOD-013, MOD-008 (Exporter) |
| **前置条件** | 已有 run_id (Completed) |
| **输入** | uai export <run_id> --format skeleton |
| **操作** | CLI 执行 |
| **期望输出** | 本地文件 skeleton.fbx; 含 MVP 子集 (Bone/Hinge/Ball); 可被外部工具读取 (Maya/Blender) |
| **Mock 策略** | 无 (本地导出) |
| **覆盖需求** | UAI-FR-RIG-003, UAI-UT-CASE-125 |
| **关联追踪** | IP-09, UAI-UT-CASE-125 |

#### UAI-IT-CASE-069: CLI 错误传播 (UAI-ERRC-* 完整链路)

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | MOD-013, ResponseSerializer |
| **前置条件** | 提交不存在的文件 |
| **输入** | uai submit nonexistent.obj |
| **操作** | CLI 执行 |
| **期望输出** | stderr 友好错误 (e.g. 'Error: file not found: nonexistent.obj'); 退出码非 0; 不 panic |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-001, UAI-NFR-OBS-001, UAI-UT-CASE-129 |
| **关联追踪** | IP-09, UAI-UT-CASE-129 |

#### UAI-IT-CASE-070: V1+ HTTP API 完整链路

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | MOD-013 (HTTP), MOD-001~010 |
| **前置条件** | HTTP server 启动 (V1+ axum/actix) |
| **输入** | POST /v1/assets → GET /v1/runs/{id} |
| **操作** | HTTP test client |
| **期望输出** | 字段映射与 CLI 一致; 状态码 200/202/4xx/5xx 与 status 对应 |
| **Mock 策略** | Mock Provider |
| **覆盖需求** | UAI-API-001~005, UAI-UT-CASE-161 |
| **关联追踪** | IP-09 (V1+), UAI-UT-CASE-161 |


---

### IP-10: HIL Correction → Experience Graph → Learning Loop

**集成方向**: `UAI-DD-MOD-011/013` → `UAI-DD-MOD-012`

**接口契约**: CorrectionRecord → ExperienceGraphStore → Pattern Mining (asynchronous)

**契约引用**: UAI-DD-DATA-§3.5, UAI-DD-DATA-§3.6

**关联追踪**: UAI-FR-HIL-001~005, UAI-FR-LEARN-001~003, UAI-FR-GRAPH-003

**测试目标**:
- CorrectionRecord 完整可写入 Experience Graph
- Pattern Mining Worker 异步消费 Experience Graph
- 失败案例保留并参与挖掘 (UAI-FR-LEARN-002)
- Pattern 版本管理 (UAI-FR-LEARN-003)

**测试用例**:

#### UAI-IT-CASE-071: CorrectionRecord 写入 Experience Graph

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MOD-011 (CorrectionPersister), ExperienceGraphStore |
| **前置条件** | 已有 hypothesis_id |
| **输入** | submit_correction |
| **操作** | 调用 |
| **期望输出** | Experience Graph 含 CorrectionRecord; 字段完整 (original_snapshot, corrected_value, reason, physics_score, final_accepted) |
| **Mock 策略** | In-memory ExperienceGraphStore |
| **覆盖需求** | UAI-FR-HIL-001, UAI-FR-HIL-003 |
| **关联追踪** | IP-10, UAI-UT-CASE-101 |

#### UAI-IT-CASE-072: 原始 AI 快照完整保留 (回溯)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CorrectionSnapshotBuilder |
| **前置条件** | hypothesis 含 dsl/structural_graph/rig_graph/confidence |
| **输入** | build_snapshot |
| **操作** | 调用 + 字段检查 |
| **期望输出** | snapshot 完整可独立反序列化; Pattern Mining 离线可消费 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-003, UAI-FR-LEARN-001 |
| **关联追踪** | IP-10, UAI-UT-CASE-103 |

#### UAI-IT-CASE-073: Pattern Mining Worker 异步消费

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MOD-012 (Worker), ExperienceGraphStore |
| **前置条件** | Experience Graph 含 20 条 CorrectionRecord (相似 signature) |
| **输入** | start worker → wait 一次扫描 |
| **操作** | 调用 + 验证 Pattern Graph |
| **期望输出** | Worker 扫描成功; Pattern Graph 新增 Pattern; version 递增 |
| **Mock 策略** | In-memory ExperienceGraph + PatternGraph |
| **覆盖需求** | UAI-FR-LEARN-001, UAI-FR-LEARN-003 |
| **关联追踪** | IP-10, UAI-UT-CASE-111 |

#### UAI-IT-CASE-074: 失败案例保留参与挖掘 (UAI-FR-LEARN-002)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | MOD-012 |
| **前置条件** | Experience Graph 含 5 条 failed_validation + 5 条 corrected_by_human |
| **输入** | worker 扫描 |
| **操作** | 调用 |
| **期望输出** | 失败/修正案例被纳入聚类; 不被静默丢弃 |
| **Mock 策略** | In-memory |
| **覆盖需求** | UAI-FR-LEARN-002 |
| **关联追踪** | IP-10, UAI-UT-CASE-115 |

#### UAI-IT-CASE-075: Pattern 版本递增 (UAI-FR-LEARN-003)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | MOD-012 (PatternGraphWriter) |
| **前置条件** | 已有 Pattern X (version=3) |
| **输入** | update_pattern(new_cluster) |
| **操作** | 调用 |
| **期望输出** | Pattern X.version=4; 旧版本仍可查询 (不覆盖) |
| **Mock 策略** | In-memory |
| **覆盖需求** | UAI-FR-LEARN-003, UAI-DATA-003 |
| **关联追踪** | IP-10, UAI-UT-CASE-114 |

#### UAI-IT-CASE-076: Counterexample 关联写入

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MOD-012 |
| **前置条件** | Pattern A 含 counterexample 1 条 |
| **输入** | abstract |
| **操作** | 调用 |
| **期望输出** | Pattern A.counterexample_refs 含该条引用 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAPH-003 |
| **关联追踪** | IP-10, UAI-UT-CASE-116 |

#### UAI-IT-CASE-077: user_id 脱敏端到端

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | MOD-011 (Persister), ExperienceGraphStore |
| **前置条件** | corrected_by = 'user@example.com' |
| **输入** | submit_correction |
| **操作** | 调用 + 验证存储 |
| **期望输出** | 存储为脱敏值 (e.g. hash); 不存明文邮箱 |
| **Mock 策略** | Spy on Store |
| **覆盖需求** | UAI-NFR-SEC-002, UAI-UT-CASE-106 |
| **关联追踪** | IP-10, UAI-UT-CASE-106 |

#### UAI-IT-CASE-078: Worker 异步不阻塞主流程

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | MOD-012 (Worker spawn) |
| **前置条件** | 后台 Worker 已启动 |
| **输入** | submit 新 CorrectionRecord |
| **操作** | 调用 + 验证非阻塞 |
| **期望输出** | submit 立即返回; Worker 在后台异步处理; 主流程不被 Worker 阻塞 |
| **Mock 策略** | Spy on Worker |
| **覆盖需求** | UAI-NFR-PERF-002, UAI-FR-LEARN-001 |
| **关联追踪** | IP-10, UAI-UT-CASE-119 |


---

### IP-11: DCC 集成层 (UAI-DD-DCC-*) — 双通道适配

**集成方向**: `UAI-DD-MOD-008/013` → `UAI-DD-DCC-001~004`

**接口契约**: UniversalRigGraph + Skeleton → USOP sequence → Native Scripting OR RPA Channel → DCC session

**契约引用**: UAI-DD-§11.5, UAI-API-005

**关联追踪**: UAI-API-005 (DCC 集成预留), UAI-DD-DCC-000~004, OI-06

**测试目标**:
- USOP 抽象层与 Provider 接口一致
- 能力探测优先 Native, 失败回退 RPA (UAI-DD-DCC-000)
- RPA 默认禁用, 显式启用
- 失败/超时计入既有 degraded_mode_flags (DccRpaFallbackUsed/DccRpaOperationFailed)

**测试用例**:

#### UAI-IT-CASE-079: USOP 序列经 Native channel 到达 DCC

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | NativeBindingRegistry, DccSession |
| **前置条件** | 目标 DCC=Blender; Native 通道启用 |
| **输入** | apply_usops(usops, session=blender) |
| **操作** | 调用 |
| **期望输出** | USOP 序列被 Native channel 翻译为 Blender Python API 调用; DccSession 验证后导出; 不调用 RPA |
| **Mock 策略** | Mock DCC session |
| **覆盖需求** | UAI-DD-DCC-001, UAI-DD-DCC-002 |
| **关联追踪** | IP-11, UAI-UT-CASE-131 |

#### UAI-IT-CASE-080: Native 缺失回退 RPA

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | select_channel (RPA fallback) |
| **前置条件** | 目标 DCC=Legacy (无 Native 绑定, 有 RPA profile) |
| **输入** | select_channel('Legacy', 'CreateJoint') |
| **操作** | 调用 |
| **期望输出** | 返回 RpaChannel; degraded_mode_flags += DccRpaFallbackUsed |
| **Mock 策略** | Mock DCC session (UI automation only) |
| **覆盖需求** | UAI-DD-DCC-000, UAI-DD-DCC-002 |
| **关联追踪** | IP-11, UAI-UT-CASE-133 |

#### UAI-IT-CASE-081: RPA 状态验证 (闭环)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | StateVerifier |
| **前置条件** | 执行 CreateJoint 后 |
| **输入** | verify_state |
| **操作** | 调用 |
| **期望输出** | 读取场景大纲/属性面板; 匹配即 Ok; 不匹配则 Err + DccRpaOperationFailed |
| **Mock 策略** | Mock DCC state |
| **覆盖需求** | UAI-DD-DCC-003 (闭环) |
| **关联追踪** | IP-11, UAI-UT-CASE-136 |

#### UAI-IT-CASE-082: RPA 默认禁用 (安全)

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | select_channel (RPA gating) |
| **前置条件** | RPA 未在 config 启用 |
| **输入** | select_channel (尝试 RPA 路径) |
| **操作** | 调用 |
| **期望输出** | 返回 Unsupported(reason: 'rpa_disabled'); 不静默激活; 不弹 UI |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-004 (默认禁用) |
| **关联追踪** | IP-11, UAI-UT-CASE-134 |

#### UAI-IT-CASE-083: USOP 编译可逆性 (USOP ⇄ Rig Graph)

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | USOPCompiler + Rig Compiler |
| **前置条件** | 50 个 Universal Rig Graph (含 Rigid + Soft) |
| **输入** | rig → usops → applied → verify state |
| **操作** | 属性测试 |
| **期望输出** | 应用后 DCC 内状态与导出时一致 (rig graph 字段可在 DCC 中检索) |
| **Mock 策略** | Mock DCC session |
| **覆盖需求** | UAI-FR-RIG-001 + UAI-DD-DCC-001 |
| **关联追踪** | IP-11, UAI-UT-CASE-160 |

#### UAI-IT-CASE-084: DCC 进程隔离 (UAI-NFR-RUST-003)

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | DCC Runtime (独立进程) |
| **前置条件** | DCC Provider 进程与 Rust Core 进程分离 |
| **输入** | IPC 调用 |
| **操作** | 跨进程 |
| **期望输出** | 通信仅序列化数据; 不共享 Core 内存; 进程崩溃不污染 Core |
| **Mock 策略** | 无 (OS 进程隔离) |
| **覆盖需求** | UAI-NFR-RUST-003, UAI-DD-DCC-004 |
| **关联追踪** | IP-11, UAI-UT-CASE-140 |

#### UAI-IT-CASE-085: DCC 操作回滚检查点

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | RPA 沙箱 (V1+ 设计方向) |
| **前置条件** | DCC 支持场景快照 |
| **输入** | execute_with_checkpoint |
| **操作** | 执行 |
| **期望输出** | 先 snapshot; 失败 rollback; 成功 commit |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-004 (可回滚) |
| **关联追踪** | IP-11 |

#### UAI-IT-CASE-086: V1+ 软原语 (Muscle/Tendon) 经 DCC 导出

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | V1+ Exporter + DCC |
| **前置条件** | rig 含 Muscle + Hinge |
| **输入** | export_via_dcc(rig, dcc='Maya') |
| **操作** | 调用 |
| **期望输出** | USOP 含 CreateMuscle 等; DCC 端正确建模; 验证状态 |
| **Mock 策略** | Mock DCC session |
| **覆盖需求** | UAI-FR-RIG-001 + UAI-DD-DCC-001 + UAI-REQ-附录A.2 |
| **关联追踪** | IP-11 (V1+) |


---

### IP-12: V1+ 新输入类型 + 新输出原语 跨模块集成

**集成方向**: `UAI-DD-MOD-001/008 (V1+)` → `UAI-DD-MOD-001/008 (V1+)`

**接口契约**: Point Cloud / 3DGS / Video / Mocap → Universal Rig (含 Muscle/Tendon/Cable/Soft)

**契约引用**: UAI-REQ-附录A.1, A.2

**关联追踪**: UAI-REQ-§13, §14, UAI-FR-RIG-001

**测试目标**:
- 新输入类型经适配后能被既有模块消费
- 新输出原语与既有原语并存
- 跨模块数据流不破坏既有集成点

**测试用例**:

#### UAI-IT-CASE-087: Point Cloud → Universal Rig (含 Soft)

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | PointCloudAdapter, 全模块, V1+ Soft Exporter |
| **前置条件** | fixture: pointcloud/v1/organic.ply |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | PC → Mesh → Evidence → PartGraph → Hypothesis → Rig (含 SoftStructure) |
| **Mock 策略** | Mock Provider |
| **覆盖需求** | UAI-REQ-附录A.1, A.2 (V1+) |
| **关联追踪** | IP-12, UAI-UT-CASE-141/151 |

#### UAI-IT-CASE-088: Video → Motion Evidence → Soft Rig

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | VideoAdapter, MotionEvidence, CableExporter |
| **前置条件** | fixture: video/v1/tentacle.mp4 |
| **输入** | 完整链路 (含 motion evidence) |
| **操作** | 调用 |
| **期望输出** | Motion Evidence 注入; Cable/Tendon 原语被正确建模 |
| **Mock 策略** | Mock LLM/Physics |
| **覆盖需求** | UAI-REQ-附录A.1, A.2 (V1+) |
| **关联追踪** | IP-12 |

#### UAI-IT-CASE-089: 3DGS → Universal Rig 全链路

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | ThreeDGSAdapter, 全模块 |
| **前置条件** | fixture: 3dgs/v1/scene.ply |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | 3DGS → Mesh 重建 → 全链路产出 Rig |
| **Mock 策略** | Mock Provider |
| **覆盖需求** | UAI-REQ-附录A.1 (Research) |
| **关联追踪** | IP-12 |

#### UAI-IT-CASE-090: Mocap 跨骨架映射 (Retarget)

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | MocapAdapter, RetargetMappingExporter |
| **前置条件** | fixture: mocap/v1/walk.bvh + target_skeleton.json |
| **输入** | mocap_ingest + retarget_map |
| **操作** | 调用 |
| **期望输出** | Mocap 解析; Retarget Map 产出; 跨骨架 mapping 字段完整 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-附录A.1, A.2, UAI-FR-RIG-006 |
| **关联追踪** | IP-12, UAI-UT-CASE-156 |

#### UAI-IT-CASE-091: 新输入类型 + 旧输出原语 兼容

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | PointCloudAdapter, Rigid Exporter (既有) |
| **前置条件** | PC + DSL (含 hinge joint) |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | PC → Mesh → Rigid Skeleton 正常导出; 旧原语工作流不受新输入影响 |
| **Mock 策略** | Mock |
| **覆盖需求** | UAI-REQ-附录A.1, A.2 (V1+ 兼容) |
| **关联追踪** | IP-12 |

#### UAI-IT-CASE-092: Dynamic 3DGS 时序 Motion Evidence 跨模块

| 项目 | 内容 |
|---|---|
| **类别** | v1+ |
| **关联组件** | ThreeDGSAdapter (Dynamic), MotionEvidence, 全模块 |
| **前置条件** | fixture: 3dgs_dynamic/v1/anim.ply |
| **输入** | 完整链路 |
| **操作** | 调用 |
| **期望输出** | Dynamic Gaussian → Motion Evidence → 高置信度假设 (因有时序证据) |
| **Mock 策略** | Mock |
| **覆盖需求** | UAI-REQ-附录A.1 (Research) |
| **关联追踪** | IP-12 |


---
