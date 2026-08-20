# §10. 测试用例 (模块单体)

> 📄 **来源**: `UAI-UT-001 §10` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [09-data](09-data.md) | ➡️ 下一节: [11-test-cases-v1-plus](11-test-cases-v1-plus.md)

---


本节针对 UAI-DD-001 §2 定义的 13 个核心模块逐一定义单元测试设计。每个模块独立一节, 含测试目标、组件覆盖、用例清单。

**总用例数**: 130 条 (13 模块 × 平均 10 条), 编号 UAI-UT-CASE-001~130。

### MOD-001 (UAI-DD-MOD-001) — Ingestion & Validation

**职责**: 校验输入资产格式与完整性，转换为内部统一网格表示

**内部组件**: `FormatDetector`, `MeshParser (Static Mesh 专用)`, `IntegrityValidator`, `IngestResultEmitter`

**关联追踪**: UAI-FR-DEC-001, UAI-FR-DATA-001, UAI-NFR-SEC-001, UAI-ERR-001

**测试目标**:
- FormatDetector: 正确识别并路由支持的资产格式
- MeshParser: 完整解析为内部统一表示，保留所有必要字段
- IntegrityValidator: 准确检出非流形/退化/孤立/超限缺陷
- IngestResultEmitter: 正确产出 ProcessingRun 初始状态

**测试用例**:

#### UAI-UT-CASE-001: OBJ 格式正常输入解析

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | FormatDetector, MeshParser, IntegrityValidator |
| **前置条件** | 测试资产: obj/v1/clean_quad_sphere.obj; Manifest: StaticMesh |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 调用完整 Ingestion 流程 |
| **期望输出** | Ok(InternalMesh { mesh_id, vertices[>=100], faces[>=200], schema_version=1 }), ProcessingRun.status=Accepted, warnings=[] |
| **Mock 策略** | 无 (Ingestion 无外部依赖) |
| **覆盖需求** | UAI-FR-DEC-001, UAI-NFR-SEC-001, UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-002: GLB 二进制格式解析

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | FormatDetector, MeshParser |
| **前置条件** | 测试资产: glb/v1/dragon.glb |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 二进制 glTF 解析 |
| **期望输出** | Ok(InternalMesh) 含 normals/uvs 字段; warnings 可能含 uv 缺失但通过 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-001, UAI-FR-DATA-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-003: FormatDetector 拒绝不支持格式

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | FormatDetector |
| **前置条件** | 测试资产: png 图像文件误传入 |
| **输入** | ingest(png_file, StaticMesh) |
| **操作** | 格式识别 |
| **期望输出** | Err(IngestError::UnsupportedFormat("png")) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-001, UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-004: 非流形边比例超阈值拒绝

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | IntegrityValidator |
| **前置条件** | 测试资产: edge_cases/non_manifold_high_ratio.obj (非流形边比例 > T_manifold=0.05) |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 完整性校验 |
| **期望输出** | Err(IngestError::IntegrityViolation{stage: 'manifold', ratio: 0.12, threshold: 0.05}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001, UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-005: 退化三角形存在但通过警告

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | IntegrityValidator |
| **前置条件** | 测试资产: edge_cases/degenerate_triangles_minor.obj (< 5 退化面) |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 完整性校验 |
| **期望输出** | Ok(InternalMesh) 但 warnings 含 ['degenerate_triangle_count=4'] |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-006: 孤立顶点存在但通过警告

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | IntegrityValidator |
| **前置条件** | 测试资产: edge_cases/isolated_vertices.obj |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 完整性校验 |
| **期望输出** | Ok(InternalMesh) 但 warnings 含 ['isolated_vertex_count=N'] |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-007: 超大小限制拒绝

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | IntegrityValidator |
| **前置条件** | 测试资产: 顶点/面数 > 1.0e8 (超 NFR 配置上限) |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 大小校验 |
| **期望输出** | Err(IngestError::SizeLimitExceeded{count: N, limit: 1.0e8}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001, UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-008: 空文件输入处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | MeshParser |
| **前置条件** | 测试资产: empty.obj (0 顶点 0 面) |
| **输入** | ingest(empty_file, StaticMesh) |
| **操作** | 解析 |
| **期望输出** | Err(IngestError::EmptyAsset) 或 IntegrityViolation, 不应 panic |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-009: 资产类型标签不匹配

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | FormatDetector, IngestResultEmitter |
| **前置条件** | 测试资产为 Point Cloud 但 tag=StaticMesh (V1 输入类型) |
| **输入** | ingest(pc_file, StaticMesh) |
| **操作** | 类型一致性校验 |
| **期望输出** | Err(IngestError::TypeMismatch{expected: 'StaticMesh', actual_inferred: 'PointCloud'}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-010: IngestResultEmitter 写入 ProcessingRun

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | IngestResultEmitter |
| **前置条件** | 已 mock 的 InMemoryProcessingRunStore |
| **输入** | Accepted 路径: 有效输入 |
| **操作** | emit(ProcessingRun{run_id, asset_ref, status: Accepted, stage_timeline: [{stage=0, start_at, end_at, status: Success}]}) |
| **期望输出** | store 中可查询该 run_id; stage_timeline 阶段 0 标记为 Success |
| **Mock 策略** | ProcessingRunStore trait (in-memory impl) |
| **覆盖需求** | UAI-NFR-OBS-002 |
| **关联追踪** | UAI-DD-MOD-001, UAI-DD-DATA-§3.7 |


---

### MOD-002 (UAI-DD-MOD-002) — Geometry Feature Engine

**职责**: 并行计算网格表面曲率/厚度/体积/伸长度/对称性/空间关系/测地距离/中轴结构

**内部组件**: `CurvatureEstimator`, `ThicknessVolumeEstimator`, `ElongationSymmetryAnalyzer`, `SpatialRelationBuilder`, `MedialStructureExtractor`, `GeometryEvidenceAggregator`

**关联追踪**: UAI-FR-GEO-001~006

**测试目标**:
- 各 Estimator 在典型网格上产出稳定数值
- 并行化路径产生与串行一致的结果（顺序无关）
- 对退化/病态输入不 panic，记录 evidence_incomplete
- GeometryEvidence 聚合字段完整且 schema_version 正确

**测试用例**:

#### UAI-UT-CASE-011: 球面曲率估计稳定

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CurvatureEstimator |
| **前置条件** | FIX-001 (已知曲率的人形网格) 或 unit_sphere 单元测试资产 |
| **输入** | extract_geometry(mesh, regions) |
| **操作** | 对球状 region 计算曲率 |
| **期望输出** | curvature_stats.mean ≈ 1/r (容差 ±0.05); std/max 字段非 NaN |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-001 |
| **关联追踪** | UAI-DD-MOD-002, UAI-DD-DATA-§3.2 |

#### UAI-UT-CASE-012: 管状结构伸长度高

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ElongationSymmetryAnalyzer |
| **前置条件** | edge_cases/cylinder_long.obj (明显细长结构) |
| **输入** | extract_geometry(mesh, regions[long_cylinder]) |
| **操作** | 伸长度计算 |
| **期望输出** | elongation > 0.7 (高伸长度) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-003 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-013: 球体伸长度低

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ElongationSymmetryAnalyzer |
| **前置条件** | unit_sphere.obj |
| **输入** | extract_geometry(mesh, regions[sphere]) |
| **操作** | 伸长度计算 |
| **期望输出** | elongation < 0.3 (低伸长度) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-003 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-014: 厚度估计非负且有界

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | ThicknessVolumeEstimator |
| **前置条件** | 10 个随机 mesh fixture |
| **输入** | extract_geometry 对所有 region |
| **操作** | 属性测试: 100 个随机采样点 |
| **期望输出** | thickness >= 0; thickness <= mesh.bounding_box.diagonal |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-002 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-015: 镜像对称部件对称性分数高

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ElongationSymmetryAnalyzer |
| **前置条件** | edge_cases/symmetric_arms.obj (左右对称结构) |
| **输入** | extract_geometry(mesh, regions) |
| **操作** | 对称性检测 |
| **期望输出** | symmetry_score > 0.8; 标识 SYMMETRIC_WITH 关系 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-004 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-016: 空间关系 + 测地距离计算

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | SpatialRelationBuilder |
| **前置条件** | edge_cases/two_disconnected_components.obj |
| **输入** | extract_geometry(mesh, regions) |
| **操作** | 构建 region 邻接 + 测地距离 |
| **期望输出** | geodesic_adjacency 反映真实邻接; 跨组件 region 距离 = +inf 或 sentinel |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-005 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-017: 中轴提取对管状结构有效

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MedialStructureExtractor |
| **前置条件** | edge_cases/cylinder_long.obj |
| **输入** | extract_geometry(mesh, regions[cylinder]) |
| **操作** | 中轴线提取 |
| **期望输出** | medial_summary 含 axis 起点/终点 + 半径; 与 cylinder 几何中心吻合 (容差 ±5%) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-006 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-018: 并行执行与串行结果一致

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 Estimator |
| **前置条件** | FIX-001 |
| **输入** | 两次调用: 并行 (rayon) vs 串行 (单线程) |
| **操作** | compare two outputs |
| **期望输出** | Map<RegionId, GeometryEvidence> 在忽略 field 顺序与浮点末位误差后等价 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-PERF-003 |
| **关联追踪** | UAI-DD-MOD-002, UAI-DD-NFR-001 |

#### UAI-UT-CASE-019: 单 region 失败不阻断其他

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | 任意 Estimator (注入 panic 模拟) |
| **前置条件** | FIX-001 + 在内部 Estimator 注入 Err |
| **输入** | extract_geometry 对 multi-region mesh |
| **操作** | 故障注入 |
| **期望输出** | 失败 region: evidence_incomplete=true; 成功 region 正常; 不 panic, 返回 Partial Result |
| **Mock 策略** | 无 (内部故障注入) |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | UAI-DD-MOD-002, UAI-DD-SEQ-§5.2 |

#### UAI-UT-CASE-020: GeometryEvidence schema_version 一致

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | GeometryEvidenceAggregator |
| **前置条件** | 任意输入 |
| **输入** | extract_geometry 任意 mesh |
| **操作** | 检查输出 schema_version |
| **期望输出** | 所有 evidence.schema_version 相同且等于当前 lib 常量 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DATA-003 |
| **关联追踪** | UAI-DD-MOD-002, UAI-DD-DATA-§3.2 |


---

### MOD-003 (UAI-DD-MOD-003) — Topology Feature Engine

**职责**: 计算连通性/组件/边界/缝合线/分支/环路/瓶颈评分/区域邻接

**内部组件**: `ConnectivityAnalyzer`, `BoundarySeamDetector`, `BranchLoopDetector`, `BottleneckScorer`, `RegionAdjacencyBuilder`

**关联追踪**: UAI-FR-TOP-001~006, UAI-BD-FUNC-002, UAI-DD-ALG-001

**测试目标**:
- BottleneckScorer 只产出连续分数, 不做布尔 Joint 判定 (强制 UAI-FR-TOP-006)
- Bottleneck 分数对已知强瓶颈案例产出高值, 但绝不直接标记 joint
- Region Adjacency Graph 满足无环/连通性等不变量

**测试用例**:

#### UAI-UT-CASE-021: BottleneckScorer 哑铃形高分数

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BottleneckScorer |
| **前置条件** | FIX-004 (哑铃形单一刚体 — 已知高 Bottleneck 非关节) |
| **输入** | extract_topology(mesh, regions) |
| **操作** | 瓶颈评分 |
| **期望输出** | bottleneck_score ∈ [0.7, 1.0]; 严禁 is_joint=true (该字段不存在) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-004, UAI-FR-TOP-006 (强约束) |
| **关联追踪** | UAI-DD-MOD-003, UAI-DD-ALG-001 |

#### UAI-UT-CASE-022: BottleneckScorer 圆柱形低分数

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BottleneckScorer |
| **前置条件** | edge_cases/cylinder_unifrom_thickness.obj (无明显收缩) |
| **输入** | extract_topology |
| **操作** | 瓶颈评分 |
| **期望输出** | bottleneck_score < 0.3 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-004 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-023: BottleneckScorer 仅产出证据分数 (类型检查)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | BottleneckScorer |
| **前置条件** | 任意输入 |
| **输入** | 检查 TopologyEvidence 字段定义 |
| **操作** | 编译期类型检查 + 运行时反射 |
| **期望输出** | TopologyEvidence 不含 is_joint / joint_type 字段; 仅含 bottleneck_score (Float32 0-1) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-006 (强制架构级约束) |
| **关联追踪** | UAI-DD-MOD-003, UAI-BD-FUNC-002 |

#### UAI-UT-CASE-024: 连体网格多组件正确分割

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ConnectivityAnalyzer |
| **前置条件** | edge_cases/two_disconnected_components.obj |
| **输入** | extract_topology |
| **操作** | 组件分析 |
| **期望输出** | connectivity_component_id 划分正确, 2 个 region 在不同 component |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-001 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-025: 分支环路检测 (树状结构)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BranchLoopDetector |
| **前置条件** | edge_cases/y_branch.obj (Y 形分叉) |
| **输入** | extract_topology |
| **操作** | 分支/环路分析 |
| **期望输出** | branch_count=1 (主分叉); loop_count=0 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-003 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-026: 环路检测 (闭合环结构)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BranchLoopDetector |
| **前置条件** | edge_cases/closed_loop.obj |
| **输入** | extract_topology |
| **操作** | 环路分析 |
| **期望输出** | loop_count >= 1 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-003 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-027: Region Adjacency Graph 无环不变量

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | RegionAdjacencyBuilder |
| **前置条件** | 20 个随机 region 划分 fixture |
| **输入** | 对每组输入构建邻接图 |
| **操作** | 属性测试 |
| **期望输出** | 邻接图无环 (PART_OF 边除外); 节点度满足基本约束 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-005 |
| **关联追踪** | UAI-DD-MOD-003, UAI-DD-REL-001 |

#### UAI-UT-CASE-028: BoundarySeamDetector 标识边界

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BoundarySeamDetector |
| **前置条件** | edge_cases/open_mesh.obj (有边界) |
| **输入** | extract_topology |
| **操作** | 边界检测 |
| **期望输出** | boundary_flag=true (至少一个 region) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-002 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-029: boundary 检测在闭合网格为 false

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BoundarySeamDetector |
| **前置条件** | edge_cases/closed_sphere.obj (无边界) |
| **输入** | extract_topology |
| **操作** | 边界检测 |
| **期望输出** | boundary_flag=false for all regions |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-002 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-030: 分支度异常 region 标记 incomplete

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | BranchLoopDetector |
| **前置条件** | edge_cases/branch_detection_fail.obj (故意构造异常拓扑) |
| **输入** | extract_topology |
| **操作** | 强制算法返回 Err |
| **期望输出** | 该 region evidence_incomplete=true; 邻接图其他部分正常 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | UAI-DD-MOD-003 |


---

### MOD-004 (UAI-DD-MOD-004) — Structural Decomposition Engine

**职责**: 执行层级化递归拆分, 应用 Structural Grammar 规则集, 判断拆分终止

**内部组件**: `GrammarRuleEngine`, `DecompositionController`, `PartGraphBuilder`

**关联追踪**: UAI-FR-DEC-001~004, UAI-FR-GRAM-001~003, UAI-DD-ALG-002

**测试目标**:
- GrammarRuleEngine 各规则判定逻辑可独立测试
- DecompositionController 终止判断与 §7.2 算法一致
- PartGraphBuilder 产出的层级树严格父子 (无环, 完整覆盖)
- 规则触发可追溯 (UAI-FR-GRAM-002)

**测试用例**:

#### UAI-UT-CASE-031: Bottleneck Rule 对高瓶颈 region 触发拆分

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | GrammarRuleEngine (Bottleneck Rule) |
| **前置条件** | FIX-004 (哑铃); region.bottleneck_score=0.85 |
| **输入** | rule.evaluate(region, evidence) |
| **操作** | 规则评估 |
| **期望输出** | RuleVerdict { trigger: true, confidence > 0.5, explanation 含 'bottleneck_score=0.85' } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-032: Motion Independence Rule 在无 motion 数据时不触发

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | GrammarRuleEngine (Motion Independence Rule) |
| **前置条件** | evidence.motion_summary = None |
| **输入** | rule.evaluate |
| **操作** | 规则评估 |
| **期望输出** | RuleVerdict { trigger: false, confidence: 0.0, explanation: 'no motion evidence' } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-033: Symmetry Rule 在对称 region 触发

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | GrammarRuleEngine (Symmetry Rule) |
| **前置条件** | edge_cases/symmetric_arms.obj; evidence.symmetry_score=0.9 |
| **输入** | rule.evaluate |
| **操作** | 规则评估 |
| **期望输出** | RuleVerdict { trigger: true, confidence > 0.7, explanation 含 symmetry_score } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-034: DecompositionController 终止判断

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DecompositionController |
| **前置条件** | 证据上下文无任何规则触发 (全 empty verdicts) |
| **输入** | should_decompose_further(region, evidence, grammar_rules) |
| **操作** | 调用 §7.2 算法 |
| **期望输出** | return Terminate |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-002 |
| **关联追踪** | UAI-DD-MOD-004, UAI-DD-ALG-002 |

#### UAI-UT-CASE-035: 多规则加权求和 (高权重触发)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DecompositionController |
| **前置条件** | 3 条规则: conf=[0.4, 0.3, 0.5], weight=[1, 2, 1]; weighted=0.4+0.6+0.5=1.5 |
| **输入** | should_decompose_further |
| **操作** | 调用加权算法 |
| **期望输出** | weighted_confidence (归一化后) > THRESHOLD_CONTINUE → ContinueDecompose |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001 |
| **关联追踪** | UAI-DD-MOD-004, UAI-DD-ALG-002 |

#### UAI-UT-CASE-036: PartGraphBuilder 输出严格层级树

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | PartGraphBuilder |
| **前置条件** | 20 个随机 region + 规则 verdict 序列 |
| **输入** | build(graph_input) |
| **操作** | 属性测试: 检查结构性不变量 |
| **期望输出** | (1) 树形 (无环, 除 PART_OF 边); (2) 根唯一 (asset 节点); (3) 每节点有触发规则引用 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-001, UAI-FR-GRAM-002 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-037: 未知类别 region 仍产出拆分建议

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | 全部 |
| **前置条件** | FIX-003 (未知/虚构类别, 训练库外) |
| **输入** | 完整 Decomposition 流程 |
| **操作** | end-to-end in single module |
| **期望输出** | 产出非空 PartGraph; 不抛 'unknown category' 异常 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-004, UAI-FR-DEC-003 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-038: 空输入 (无 region) 安全返回

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | DecompositionController, PartGraphBuilder |
| **前置条件** | empty regions set |
| **输入** | decompose(empty) |
| **操作** | 调用 |
| **期望输出** | Ok(PartGraph { nodes: [] }) 不 panic |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-039: 规则评估可追溯 (UAI-FR-GRAM-002)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PartGraphBuilder |
| **前置条件** | 任意输入 |
| **输入** | build 输出 |
| **操作** | 检查 PartGraph 节点字段 |
| **期望输出** | 每个节点含 triggering_rules: List<RuleReference> 字段 (非空) 指向 RuleVerdict |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-002 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-040: THRESHOLD_CONTINUE 配置可注入

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DecompositionController |
| **前置条件** | thresholds.continue_decompose = 0.7 (自定义) |
| **输入** | should_decompose_further with custom threshold |
| **操作** | 变更阈值观察行为 |
| **期望输出** | weighted_confidence=0.65 → Terminate; 0.75 → Continue; 边界 0.7 严格比较 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-002, UAI-DD-ALG-002 |
| **关联追踪** | UAI-DD-MOD-004 |


---

### MOD-005 (UAI-DD-MOD-005) — Retrieval Coordinator

**职责**: 协调 Vector 检索与 Graph 匹配, 产出候选相似结构与模式

**内部组件**: `VectorQueryClient`, `GraphMatcher`, `PatternCandidateRanker`

**关联追踪**: UAI-FR-VEC-001~004, UAI-FR-GRAPH-001~003, UAI-DD-IF-005

**测试目标**:
- VectorQueryClient 调用符合 §8.5 接口契约
- GraphMatcher 对 Vector 结果执行子图同构近似
- PatternCandidateRanker 综合向量相似度 + 图匹配度排序
- Provider 切换不需修改 MOD-005 代码 (UAI-NFR-EXT-001)

**测试用例**:

#### UAI-UT-CASE-041: VectorQueryClient 符合接口契约

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | VectorQueryClient |
| **前置条件** | Mock Vector Store 注入 |
| **输入** | query(vector=fixture_vec, top_k=5) |
| **操作** | 调用 |
| **期望输出** | 调用 Mock 的 query 方法且传参一致; 返回 List<{ref, score}>; score ∈ [0,1] |
| **Mock 策略** | VectorStore trait (mock) |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-DD-IF-005 |
| **关联追踪** | UAI-DD-MOD-005, UAI-DD-IF-005 |

#### UAI-UT-CASE-042: GraphMatcher 部分匹配产出匹配度

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | GraphMatcher |
| **前置条件** | query_subgraph 与候选 5 个 instance graph (3 个完全匹配, 2 个部分) |
| **输入** | match_pattern(query_subgraph) |
| **操作** | 近似子图匹配 |
| **期望输出** | 5 个结果; 完全匹配 score=1.0; 部分匹配 score ∈ (0, 1); 无匹配时为空 List |
| **Mock 策略** | GraphStore trait (mock) |
| **覆盖需求** | UAI-FR-GRAPH-002 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-043: 空候选结果处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | VectorQueryClient, GraphMatcher, PatternCandidateRanker |
| **前置条件** | Mock Vector Store 返回空 List |
| **输入** | retrieve(vector, k=10) |
| **操作** | 完整流程 |
| **期望输出** | Ok(List::new()) 不 panic; ranker 跳过空输入 |
| **Mock 策略** | VectorStore 返回 [] |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-044: Provider 切换 (Vector Local → Remote)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | VectorQueryClient |
| **前置条件** | 同一接口 Local impl (in-mem) vs Remote impl (HTTP mock) |
| **输入** | 同一调用, 不同实现注入 |
| **操作** | 两轮调用 |
| **期望输出** | 返回结构一致; 调用方代码无修改 |
| **Mock 策略** | 两种 VectorStore impl |
| **覆盖需求** | UAI-NFR-EXT-001 |
| **关联追踪** | UAI-DD-MOD-005, UAI-DEPLOY-CONF-001 |

#### UAI-UT-CASE-045: PatternCandidateRanker 排序稳定性

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | PatternCandidateRanker |
| **前置条件** | 30 组 (vector_sim, graph_match) 随机样本 |
| **输入** | rank(candidates) |
| **操作** | 属性测试 |
| **期望输出** | rank 结果按 final_score = α·sim + β·match_score 严格降序; α+β=1.0 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-VEC-003 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-046: top_k=0 边界

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | VectorQueryClient |
| **前置条件** | top_k=0 |
| **输入** | query(vec, k=0) |
| **操作** | 调用 |
| **期望输出** | Ok([]) 或 Err(SpecViolation), 取决于 §8.5 契约定义 (建议 Ok([])) |
| **Mock 策略** | VectorStore mock |
| **覆盖需求** | UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-047: Vector + Graph 联动顺序

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 |
| **前置条件** | Spy Vector Store + Spy Graph Store |
| **输入** | retrieve(vec, k=5) |
| **操作** | 调用顺序断言 |
| **期望输出** | Vector 必先调用, Graph 调用次数 ≤ Vector 返回数; 不可并行 (依赖) |
| **Mock 策略** | Spy 实现 |
| **覆盖需求** | UAI-FR-VEC-003 (Vector→Graph 顺序) |
| **关联追踪** | UAI-DD-MOD-005, UAI-BD-FLOW-001 |

#### UAI-UT-CASE-048: 图匹配超时不阻塞

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | GraphMatcher |
| **前置条件** | Mock Graph Store 模拟 5s 延迟 |
| **输入** | match_pattern 设置 timeout=100ms |
| **操作** | 超时处理 |
| **期望输出** | 返回 Err(Timeout) 或部分结果 (取决于 §8.5 契约) 不挂起 |
| **Mock 策略** | GraphStore mock 延迟 |
| **覆盖需求** | UAI-ERR-003 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-049: 候选输出含 source_instance_ref

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PatternCandidateRanker |
| **前置条件** | 任意输入 |
| **输入** | retrieve |
| **操作** | 检查输出字段 |
| **期望输出** | 每个 SimilarPatternCandidate 含 pattern_ref/vector_similarity/graph_match_score/source_instance_id |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-VEC-002, UAI-FR-GRAPH-002 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-050: K 大于候选数处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | VectorQueryClient |
| **前置条件** | Mock Vector 内部仅 3 个候选, k=10 |
| **输入** | query(vec, k=10) |
| **操作** | 调用 |
| **期望输出** | Ok(长度=3); 不报错 (允许 K>实际候选数, 按 UAI-MOCK-001 Part C.3 约定) |
| **Mock 策略** | VectorStore 固定 3 候选 |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | UAI-DD-MOD-005, UAI-MOCK-§C.3 |


---

### MOD-006 (UAI-DD-MOD-006) — Structural DSL Layer

**职责**: DSL 语法/语义校验, 承载 LLM 输出 (不执行编译)

**内部组件**: `DslGrammarSpec`, `DslSerializer`, `DslValidator`

**关联追踪**: UAI-FR-DSL-001~004, UAI-BD-DSL-001~004, UAI-DD-DSL-005~006

**测试目标**:
- DslValidator 区分语法错误与语义错误 (不同错误码)
- 语法错误用例: 不完整结构/缺失引号/非法关键字
- 语义错误用例: JOINT 出现在无 SEGMENT 的位置
- Validator 不做编译, 仅校验 (UAI-DD-MOD-006 范围)

**测试用例**:

#### UAI-UT-CASE-051: DSL 正常解析示例

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | DslSerializer, DslValidator |
| **前置条件** | fixture: dsl/valid_simple.dsl |
| **输入** | DslValidator::validate(text) |
| **操作** | 完整校验 |
| **期望输出** | Ok(Ast); source_rule_refs 字段填充 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DSL-001~002, UAI-BD-DSL-001~002 |
| **关联追踪** | UAI-DD-MOD-006, UAI-DD-DSL-005 |

#### UAI-UT-CASE-052: DSL 语法错误: 缺失大括号

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslValidator |
| **前置条件** | fixture: dsl/syntax_missing_brace.dsl |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(DslError::Syntax{line, col, expected: '}'}) (错误码 UAI-ERRC-2002 子类型 syntax) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DSL-006 (语法错误) |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-053: DSL 语法错误: 非法关键字

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslValidator |
| **前置条件** | fixture: dsl/syntax_invalid_keyword.dsl |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(Syntax{expected: 'PART|JOINT|SEGMENT|STRUCTURE'}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DSL-006 |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-054: DSL 语义错误: JOINT 孤悬

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslValidator |
| **前置条件** | fixture: dsl/semantic_orphan_joint.dsl (顶层 JOINT 无 PART 容器) |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(DslError::Semantic{kind: OrphanJoint, ...}) (与语法错误区分) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DSL-006 (语义错误) |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-055: DSL 语义错误: PART 缺 ROLE

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslValidator |
| **前置条件** | fixture: dsl/semantic_part_no_role.dsl |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(Semantic{kind: MissingPartRole}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-BD-DSL-002 (PART role 必填) |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-056: DSL 序列化往返一致

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | DslSerializer |
| **前置条件** | 50 个随机生成 Ast |
| **输入** | serialize → parse → compare |
| **操作** | 属性测试 |
| **期望输出** | Ast 等价 (忽略 source_rule_refs 字段); 无信息丢失 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-BD-DSL-004 |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-057: DSL 接受所有 joint_type 枚举

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | DslValidator |
| **前置条件** | 5 个 dsl fixture: rotational, hinge, ball, slider, fixed |
| **输入** | validate 每个 |
| **操作** | 校验 |
| **期望输出** | 全部 Ok |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-BD-DSL-003 |
| **关联追踪** | UAI-DD-MOD-006, UAI-BD-DSL-003 |

#### UAI-UT-CASE-058: DSL 校验不执行编译 (边界)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DslValidator |
| **前置条件** | 语法/语义有效但 referenced part 不存在的 dsl |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Ok(Ast); reference 解析留待 Compiler, Validator 不报错 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DSL-003 (Validator 职责边界) |
| **关联追踪** | UAI-DD-MOD-006, UAI-DD-MOD-008 |

#### UAI-UT-CASE-059: 空 DSL 输入处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | DslValidator |
| **前置条件** | input = "" |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(Syntax{expected: 'STRUCTURE'}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-060: DSL source_rule_refs 必填 (UAI-DD-DSL-005)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DslSerializer |
| **前置条件** | Ast with missing source_rule_refs |
| **输入** | serialize |
| **操作** | 序列化 |
| **期望输出** | Err(ValidationFailure{field: source_rule_refs}); 序列化时强制检查 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DSL-005, UAI-FR-GRAM-002 (端到端可解释) |
| **关联追踪** | UAI-DD-MOD-006, UAI-DD-DSL-005 |


---

### MOD-007 (UAI-DD-MOD-007) — LLM Reasoning Adapter

**职责**: 封装 LLM Provider 调用, 输入 Structural Evidence, 输出 DSL 假设 + 置信度

**内部组件**: `EvidenceSummarizer`, `PromptComposer`, `LlmProviderClient`, `DslResponseParser`, `HypothesisRanker (初步)`

**关联追踪**: UAI-FR-AI-001~006, UAI-NFR-EXT-001, UAI-DD-IF-005, UAI-DD-SEQ-§5.2

**测试目标**:
- EvidenceSummarizer 压缩原始证据为 LLM 友好摘要 (UAI-FR-AI-001)
- PromptComposer 使用固定字段模板, 便于版本化与回归
- DslResponseParser 解析失败触发降级路径 (UAI-DD-MOD-007-FALLBACK)
- Provider 抽象: 切换 mock/real LLM 不修改业务代码

**测试用例**:

#### UAI-UT-CASE-061: EvidenceSummarizer 不含原始几何

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | EvidenceSummarizer |
| **前置条件** | GeometryEvidence 含 curvature_stats/thickness 等 30+ 字段 |
| **输入** | summarize(evidence) |
| **操作** | 压缩 |
| **期望输出** | 输出含统计摘要字符串, 不含 vertex/face 数组; token 数 < N (建议 < 2000) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-001 (严禁原始几何) |
| **关联追踪** | UAI-DD-MOD-007, UAI-FR-AI-001 |

#### UAI-UT-CASE-062: PromptComposer 模板固定字段

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PromptComposer |
| **前置条件** | 证据摘要 + SimilarPattern |
| **输入** | compose |
| **操作** | 组装 |
| **期望输出** | prompt 字符串含固定 key: system_role / evidence_summary / similar_patterns / output_schema_spec; 版本号 v{date} |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-001 (结构化输入) |
| **关联追踪** | UAI-DD-MOD-007 |

#### UAI-UT-CASE-063: LlmProviderClient 符合 §8.5 契约

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | LlmProviderClient |
| **前置条件** | Mock LLM 注入 (见 UAI-MOCK-001 Part C.1) |
| **输入** | invoke(evidence_summary, timeout_ms=5000) |
| **操作** | 调用 |
| **期望输出** | 调用 Mock 的 invoke; 传参一致; 返回 Result<List<DslCandidate>, LlmError> |
| **Mock 策略** | LlmProvider trait mock |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-DD-IF-005 |
| **关联追踪** | UAI-DD-MOD-007, UAI-DD-IF-005 |

#### UAI-UT-CASE-064: DslResponseParser 正常解析

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | DslResponseParser |
| **前置条件** | LLM 返回 JSON: {hypotheses: [{dsl, confidence, rules}]} |
| **输入** | parse(json) |
| **操作** | 解析 |
| **期望输出** | Ok(List<DslCandidate>) 含主+备选 (≥2) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-003 (多假设) |
| **关联追踪** | UAI-DD-MOD-007 |

#### UAI-UT-CASE-065: DslResponseParser 触发降级 (不可解析)

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslResponseParser, UAI-DD-MOD-007-FALLBACK |
| **前置条件** | LLM 返回非 JSON / 截断的字符串 |
| **输入** | parse(invalid_response) |
| **操作** | 解析失败 |
| **期望输出** | 返回 Err(UnparsableDsl); Fallback 路径产出规则驱动假设 (minimum viable dsl) |
| **Mock 策略** | 无 (Fallback 由 GrammarRuleEngine 真实生成) |
| **覆盖需求** | UAI-ERR-002, UAI-DD-SEQ-§5.2 |
| **关联追踪** | UAI-DD-MOD-007, UAI-DD-SEQ-§5.2 |

#### UAI-UT-CASE-066: HypothesisRanker 初步排序 (LLM 自报 conf)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | HypothesisRanker |
| **前置条件** | 3 个 DslCandidate, self_conf=[0.7, 0.9, 0.5] |
| **输入** | rank(candidates) |
| **操作** | 排序 |
| **期望输出** | 输出按 self_conf 降序; rank 字段填充 0, 1, 2 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-004 (可解释输出含 confidence) |
| **关联追踪** | UAI-DD-MOD-007 |

#### UAI-UT-CASE-067: LLM 超时返回 Timeout 错误

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | LlmProviderClient |
| **前置条件** | Mock LLM 阻塞 timeout_ms 后返回 |
| **输入** | invoke(evidence, timeout_ms=200) |
| **操作** | 调用 + 等待 |
| **期望输出** | Err(LlmError::Timeout) 接近 timeout_ms 时刻返回 (容差 ±50ms) |
| **Mock 策略** | LlmProvider mock 阻塞 |
| **覆盖需求** | UAI-ERR-002, UAI-DD-SEQ-§5.2 |
| **关联追踪** | UAI-DD-MOD-007, UAI-DD-IF-005 |

#### UAI-UT-CASE-068: 主备选假设数 >= 2 (UAI-FR-AI-003)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DslResponseParser, HypothesisRanker |
| **前置条件** | LLM 返回单假设 |
| **输入** | parse + rank |
| **操作** | 解析后检查 is_alternative 数量 |
| **期望输出** | 若返回 < 2, 触发补充生成至少 1 个备选; 否则在 ProcessingRun.warning 记录 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-003 |
| **关联追踪** | UAI-DD-MOD-007, UAI-FR-AI-003 |

#### UAI-UT-CASE-069: Provider 切换 (Mock → Local GPT4All)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | LlmProviderClient |
| **前置条件** | 配置切换 LlmProvider 实现 |
| **输入** | 同一 invoke 调用, 不同 impl |
| **操作** | 回归调用方代码 |
| **期望输出** | 调用方无修改; 输出结构一致 |
| **Mock 策略** | 两种 LlmProvider impl |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-DEPLOY-CONF-001 |
| **关联追踪** | UAI-DD-MOD-007 |

#### UAI-UT-CASE-070: PromptComposer 不泄露凭据

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | PromptComposer |
| **前置条件** | 运行环境含 API key env var |
| **输入** | compose |
| **操作** | 检查 prompt 字符串 |
| **期望输出** | prompt 字符串不含 API key / token / 任何凭据 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-002, UAI-DD-NFR-004 |
| **关联追踪** | UAI-DD-MOD-007, UAI-NFR-SEC-002 |


---

### MOD-008 (UAI-DD-MOD-008) — Rig Compiler

**职责**: 确定性编译 DSL → Structural Graph / Articulation Graph / Rig Graph / Skeleton / Constraints / Skinning Regions

**内部组件**: `DslToStructuralGraphCompiler`, `StructuralToArticulationCompiler`, `ArticulationToRigCompiler`, `SkeletonExporter`, `SkinningRegionEstimator`, `ConstraintExporter`

**关联追踪**: UAI-FR-DSL-003~004, UAI-FR-RIG-001~006, UAI-BD-FUNC-006, UAI-BD-FUNC-011

**测试目标**:
- 四段编译链严格确定性 (相同输入相同输出)
- 任一子阶段失败返回结构化 CompileError, 不产出部分 Rig
- SkeletonExporter 产出符合 §A.2 MVP 子集
- SkinningRegionEstimator MVP 简化算法正确性

**测试用例**:

#### UAI-UT-CASE-071: DSL → Structural Graph 编译正确

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | DslToStructuralGraphCompiler |
| **前置条件** | fixture: dsl/valid_arm_with_hinge.dsl |
| **输入** | compile |
| **操作** | 调用第一段 |
| **期望输出** | StructuralGraph { nodes, edges }; 节点数 = PART+SEGMENT 数; 边 = PART_OF + SYMMETRIC_WITH |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DSL-003, UAI-FR-RIG-001 |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-072: Structural → Articulation 关节映射

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | StructuralToArticulationCompiler |
| **前置条件** | StructuralGraph 含 JOINT 类型标注 (rotational/hinge/ball) |
| **输入** | compile |
| **操作** | 关节类型映射 |
| **期望输出** | ArticulationGraph { joints: [{type: Hinge, ...}, {type: Ball, ...}] }; type 一一对应 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001, UAI-BD-DSL-003 |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-073: Articulation → Universal Rig Graph 实例化

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ArticulationToRigCompiler |
| **前置条件** | ArticulationGraph 含 Hinge/Ball/Fixed 三种 |
| **输入** | compile |
| **操作** | 原语实例化 |
| **期望输出** | UniversalRigGraph 含对应原语实例; instance_id 唯一; type 字段正确 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-074: SkeletonExporter 导出 MVP 子集

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | SkeletonExporter |
| **前置条件** | UniversalRigGraph 含 Bone/Hinge/Ball Joint |
| **输入** | export(rig_graph) |
| **操作** | 导出 |
| **期望输出** | Skeleton { bones[], joints[] }; MVP 子集: 至少 Bone/Hinge/Ball 覆盖 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-003, UAI-REQ-§39 |
| **关联追踪** | UAI-DD-MOD-008, UAI-BD-FUNC-011 |

#### UAI-UT-CASE-075: 编译失败不产出部分 Rig (UAI-FR-DSL-003)

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | 全部 Compiler |
| **前置条件** | DslValidator 已通过, 但 ArticulationToRigCompiler 注入失败 (例如 ref 无效) |
| **输入** | compile |
| **操作** | 调用链 |
| **期望输出** | Err(CompileError{stage, reason, dsl_fragment_ref}); 不返回 partial_rig |
| **Mock 策略** | 无 (内部故障注入) |
| **覆盖需求** | UAI-FR-DSL-003 (确定性) |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-076: 编译输出含 source_rule_refs (可追溯)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 Compiler |
| **前置条件** | 任意 dsl with source_rule_refs |
| **输入** | compile |
| **操作** | 完整编译 |
| **期望输出** | RigGraph 每个节点继承 source_rule_refs; 不为空 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-002, UAI-BD-DSL-004 |
| **关联追踪** | UAI-DD-MOD-008, UAI-BD-DSL-004 |

#### UAI-UT-CASE-077: SkinningRegionEstimator MVP 简化算法

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | SkinningRegionEstimator |
| **前置条件** | FIX-001 (含 Skeleton 的人类网格) |
| **输入** | estimate(rig_graph, mesh) |
| **操作** | 区域划分 |
| **期望输出** | SkinningRegion[] 每个 region 关联 joint; 覆盖全部 mesh vertices (无 orphan) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-004 (MVP 简化) |
| **关联追踪** | UAI-DD-MOD-008, UAI-FR-RIG-004 |

#### UAI-UT-CASE-078: Skin Weights 归一化

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | SkinningRegionEstimator |
| **前置条件** | FIX-001 |
| **输入** | estimate |
| **操作** | 属性测试: 对所有顶点 |
| **期望输出** | Σ weight (per vertex) ≈ 1.0 (容差 ±0.01); weight ∈ [0, 1] |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-004, UAI-FR-PHY-006 (weight discontinuity) |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-079: ConstraintExporter 产出 Constraint 描述

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ConstraintExporter |
| **前置条件** | RigGraph 含 Hinge 关节 (有 axis + limits) |
| **输入** | export |
| **操作** | 导出 |
| **期望输出** | Constraint { joint_ref, type, axis, lower_limit, upper_limit }; limits 符合 DSL 标注 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-005 |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-080: 黄金主测试: 完整四段编译 (snapshot)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 Compiler |
| **前置条件** | golden_inputs/standard_human_arm.dae (含 DSL 中间表示) |
| **输入** | compile end-to-end |
| **操作** | snapshot 比对 |
| **期望输出** | 输出与 baseline snapshot 一致 (跨平台字节级一致, 浮点使用 deterministic mode) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DSL-003 (确定性) |
| **关联追踪** | UAI-DD-MOD-008 |


---

### MOD-009 (UAI-DD-MOD-009) — Physics Validation Coordinator

**职责**: 协调物理引擎执行 Motion Probe / 仿真, 汇总 Validation Report

**内部组件**: `MotionProbeGenerator`, `PhysicsEngineClient`, `ValidationMetricsCollector`, `ValidationReportBuilder`

**关联追踪**: UAI-FR-PHY-001~009, UAI-NFR-EXT-001, UAI-DD-IF-005, UAI-DD-DATA-§3.4

**测试目标**:
- MotionProbeGenerator 对每个 Joint 生成标准化探测序列
- Provider 抽象: 切换 Mock/Real Physics 不修改业务代码
- ValidationReport 字段完整, MVP 三项必填 (Penetration/Stretching/Joint Instability)
- 物理引擎不可用时 validation_skipped=true (UAI-DD-SEQ-§5.2)

**测试用例**:

#### UAI-UT-CASE-081: MotionProbeGenerator 每个 Joint 独立探测

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MotionProbeGenerator |
| **前置条件** | RigGraph 含 3 个 Joint |
| **输入** | generate(rig_graph, config) |
| **操作** | 生成探测序列 |
| **期望输出** | MotionProbe 数 >= Joint 数; 每个 Joint 至少 1 个 Probe (轴向旋转 + 位移) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-PHY-001 |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-082: PhysicsEngineClient 符合 §8.5 契约

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PhysicsEngineClient |
| **前置条件** | Mock Physics (见 UAI-MOCK-001 Part C.2) |
| **输入** | simulate(rig, motion_probes, timeout_ms=10000) |
| **操作** | 调用 |
| **期望输出** | 调用 Mock simulate; 返回 Result<ValidationMetrics, PhysicsError> |
| **Mock 策略** | PhysicsEngine trait mock |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-DD-IF-005 |
| **关联追踪** | UAI-DD-MOD-009, UAI-DD-IF-005 |

#### UAI-UT-CASE-083: MVP 三项指标必填

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | Mock Physics 返回完整 ValidationMetrics |
| **输入** | build(metrics) |
| **操作** | 构建 |
| **期望输出** | Report 含 penetration_detected (Bool), stretching_score (Float32), joint_instability_score (Float32); 三项均非 null |
| **Mock 策略** | Mock Physics |
| **覆盖需求** | UAI-FR-PHY-002~004, UAI-REQ-§39 |
| **关联追踪** | UAI-DD-MOD-009, UAI-REQ-§39 |

#### UAI-UT-CASE-084: 物理引擎不可用降级 (validation_skipped)

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | Mock Physics 不可用 (返回连接错误, 非 LlmDegraded) |
| **输入** | simulate |
| **操作** | 调用失败处理 |
| **期望输出** | Report.validation_skipped=true, overall_pass=null (非 false!); degraded_mode_flags 含 PhysicsSkipped |
| **Mock 策略** | PhysicsEngine 不可用 |
| **覆盖需求** | UAI-DD-SEQ-§5.2, UAI-ERR-002 |
| **关联追踪** | UAI-DD-MOD-009, UAI-DD-SEQ-§5.2 |

#### UAI-UT-CASE-085: Penetration 检出触发 UAI-ERRC-3001

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | Mock Physics preset: penetration=true |
| **输入** | build |
| **操作** | 构建 |
| **期望输出** | Report.penetration_detected=true; 关联错误码 UAI-ERRC-3001; overall_pass=false |
| **Mock 策略** | Mock Physics (preset) |
| **覆盖需求** | UAI-FR-PHY-002, UAI-DD-ERRCODE-§9 |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-086: Joint Instability 检出触发 UAI-ERRC-3002

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | preset: joint_instability_score > 0.7 |
| **输入** | build |
| **操作** | 构建 |
| **期望输出** | Report.joint_instability_score > 0.7; 关联错误码 UAI-ERRC-3002 |
| **Mock 策略** | Mock Physics (preset) |
| **覆盖需求** | UAI-FR-PHY-004, UAI-DD-ERRCODE-§9 |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-087: MVP 范围: V1 项 (volume_loss) 可空

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | Mock Physics 不返回 V1 字段 |
| **输入** | build |
| **操作** | 构建 |
| **期望输出** | Report.volume_loss_score = None (V1); 序列化时字段缺失不报错 |
| **Mock 策略** | Mock Physics (MVP 模式) |
| **覆盖需求** | UAI-FR-PHY-003 (MVP 仅三项) |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-088: Provider 切换 (Mock → Real Physics)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PhysicsEngineClient |
| **前置条件** | 配置切换 Physics 实现 |
| **输入** | 同 simulate, 不同 impl |
| **操作** | 调用 |
| **期望输出** | 调用方无修改; 报告结构一致 |
| **Mock 策略** | 两种 PhysicsEngine impl |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-DEPLOY-CONF-001 |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-089: 超时返回 PhysicsError::Timeout

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | PhysicsEngineClient |
| **前置条件** | Mock Physics 阻塞 timeout_ms |
| **输入** | simulate 设置 timeout=100ms |
| **操作** | 调用 + 等待 |
| **期望输出** | Err(PhysicsError::Timeout) 接近 timeout; 不挂起 |
| **Mock 策略** | Mock Physics 阻塞 |
| **覆盖需求** | UAI-ERR-002, UAI-DD-IF-005 |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-090: ValidationReport schema_version 一致

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | 任意 |
| **输入** | build |
| **操作** | 检查 schema_version |
| **期望输出** | report.schema_version 等于当前 lib 常量; 与其他 Evidence 一致 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DATA-003 |
| **关联追踪** | UAI-DD-MOD-009, UAI-DD-DATA-§3.4 |


---

### MOD-010 (UAI-DD-MOD-010) — Confidence & Explanation Service

**职责**: 汇总证据/假设/验证, 产出结构化置信度 + 解释

**内部组件**: `EvidenceAggregator`, `ConfidenceCalculator`, `ExplanationComposer`

**关联追踪**: UAI-FR-CONF-001~003, UAI-DD-MOD-010-A, UAI-DD-ALG-003

**测试目标**:
- ConfidenceCalculator 按加权公式计算 final_confidence
- 正负证据区分 (UAI-FR-CONF-002)
- 降级模式下 (LlmDegraded/PhysicsSkipped) 相应分量降权, 不虚报高置信度
- 可解释输出含 Alternative + Reason + Validation Result

**测试用例**:

#### UAI-UT-CASE-091: ConfidenceCalculator 加权计算

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | rule_evidence=0.8, retrieval_sim=0.6, llm_conf=0.7, physics_score=0.9 |
| **输入** | calculate(weights=[0.3, 0.2, 0.2, 0.3]) |
| **操作** | 计算 |
| **期望输出** | final = 0.3·0.8 + 0.2·0.6 + 0.2·0.7 + 0.3·0.9 = 0.78 (容差 ±0.01) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001, UAI-DD-MOD-010-A |
| **关联追踪** | UAI-DD-MOD-010, UAI-DD-ALG-003 |

#### UAI-UT-CASE-092: LlmDegraded 降权 (非置零)

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | llm_self_confidence = null (degraded) |
| **输入** | calculate |
| **操作** | 降权逻辑 |
| **期望输出** | llm 分量权重降低 (建议 0.5x); 其他分量归一化; final 仍为有效值 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-SEQ-§5.2 (LlmDegraded 不虚报) |
| **关联追踪** | UAI-DD-MOD-010, UAI-DD-SEQ-§5.2 |

#### UAI-UT-CASE-093: PhysicsSkipped 降权

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | validation_skipped=true |
| **输入** | calculate |
| **操作** | 降权 |
| **期望输出** | physics 分量降权 (建议 0.5x); final ∈ [0, 1] |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-SEQ-§5.2 (PhysicsSkipped 不虚报) |
| **关联追踪** | UAI-DD-MOD-010, UAI-DD-SEQ-§5.2 |

#### UAI-UT-CASE-094: 正负证据区分 (UAI-FR-CONF-002)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | EvidenceAggregator |
| **前置条件** | 假设 h 含: positive=[rule_evidence, retrieval_match], negative=[no_motion_data, low_symmetry] |
| **输入** | aggregate |
| **操作** | 汇总 |
| **期望输出** | Explanation.positive_evidence 与 .negative_evidence 分别填充, 互不混合 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-002 |
| **关联追踪** | UAI-DD-MOD-010 |

#### UAI-UT-CASE-095: ExplanationComposer 结构化输出

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ExplanationComposer |
| **前置条件** | 含多假设 + 验证报告的输入 |
| **输入** | compose |
| **操作** | 生成解释 |
| **期望输出** | Explanation { confidence, positive_evidence, negative_evidence, alternatives_summary, reason, validation_result } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001 (五要素) |
| **关联追踪** | UAI-DD-MOD-010 |

#### UAI-UT-CASE-096: rank_hypotheses 排序稳定

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | ConfidenceCalculator (与 rank 联动) |
| **前置条件** | 10 个假设, random final_conf ∈ [0, 1] |
| **输入** | rank_hypotheses |
| **操作** | 属性测试 |
| **期望输出** | 严格降序; ties 维持原始顺序 (stable sort); rank 字段填充 0..N-1 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001, UAI-DD-ALG-003 |
| **关联追踪** | UAI-DD-MOD-010, UAI-DD-ALG-003 |

#### UAI-UT-CASE-097: 空假设列表安全返回

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | EvidenceAggregator |
| **前置条件** | hypotheses = [] |
| **输入** | aggregate |
| **操作** | 调用 |
| **期望输出** | Ok(EmptyExplanation) 不 panic |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-010 |

#### UAI-UT-CASE-098: 置信度越界保护 [0, 1]

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | 100 组随机输入 (含极端值) |
| **输入** | calculate |
| **操作** | 属性测试 |
| **期望输出** | final_confidence ∈ [0.0, 1.0]; 若 > 1 clamp 至 1; 若 < 0 clamp 至 0 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001 (有效置信度) |
| **关联追踪** | UAI-DD-MOD-010 |

#### UAI-UT-CASE-099: Confidence Calibration 离线评估支持 (UAI-FR-CONF-003)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | calibration_dataset (predicted, actual) 100 对 |
| **输入** | export_calibration_data |
| **操作** | 导出 calibration 数据 |
| **期望输出** | 可计算 ECE / Brier Score; 数据可序列化为 JSON |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-003 |
| **关联追踪** | UAI-DD-MOD-010, UAI-REQ-OI-02 |

#### UAI-UT-CASE-100: 多假设竞争: 高规则证据但低 physics 评分

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | h1: rule=0.9, physics=0.2; h2: rule=0.5, physics=0.95 |
| **输入** | rank |
| **操作** | 排序 |
| **期望输出** | 当 physics 权重 > rule 权重时, h2 rank 更靠前 (验证权重敏感性) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001, UAI-DD-ALG-003 |
| **关联追踪** | UAI-DD-MOD-010 |


---

### MOD-011 (UAI-DD-MOD-011) — Human-in-the-loop Correction Service

**职责**: 接收人工修正, 关联原始判断/修正结果/验证分数, 写入 Experience Graph

**内部组件**: `CorrectionRequestValidator`, `CorrectionSnapshotBuilder`, `CorrectionPersister`

**关联追踪**: UAI-FR-HIL-001~005, UAI-DD-DATA-§3.5

**测试目标**:
- CorrectionRecord 含原始快照 (回溯) + 修正结果 + 物理分数 + 标识
- 修正目标引用校验 (防 orphan record)
- 用户体验字段 (user_id) 脱敏处理
- 记录支持多次修正迭代 (不覆盖历史)

**测试用例**:

#### UAI-UT-CASE-101: 正常修正记录写入

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CorrectionRequestValidator, CorrectionPersister |
| **前置条件** | hypothesis_id 有效 (已存在); corrected_value 合法 |
| **输入** | submit_correction(req) |
| **操作** | 写入 |
| **期望输出** | Ok(correction_id); CorrectionRecord 写入 Experience Graph; 字段完整 |
| **Mock 策略** | ExperienceGraphStore trait |
| **覆盖需求** | UAI-FR-HIL-001 |
| **关联追踪** | UAI-DD-MOD-011, UAI-DD-DATA-§3.5 |

#### UAI-UT-CASE-102: 无效 hypothesis_id 拒绝

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | CorrectionRequestValidator |
| **前置条件** | hypothesis_id 不存在 |
| **输入** | submit_correction |
| **操作** | 校验 |
| **期望输出** | Err(InvalidTarget{hypothesis_id, reason: 'not found'}) |
| **Mock 策略** | ExperienceGraphStore 返回 None |
| **覆盖需求** | UAI-FR-HIL-001, UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-011 |

#### UAI-UT-CASE-103: 原始 AI 判断快照完整

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CorrectionSnapshotBuilder |
| **前置条件** | 已有 hypothesis 含 dsl/structural_graph/rig_graph/confidence |
| **输入** | build_snapshot(hypothesis) |
| **操作** | 快照构建 |
| **期望输出** | snapshot 含全部 hypothesis 字段; 可独立反序列化 (Pattern Mining 离线消费) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-003, UAI-FR-HIL-004 |
| **关联追踪** | UAI-DD-MOD-011, UAI-FR-LEARN-001 |

#### UAI-UT-CASE-104: physics_score_at_correction 准确记录

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CorrectionPersister |
| **前置条件** | 修正时刻的 ValidationReport 已存在 |
| **输入** | submit_correction(req with validation_report_id) |
| **操作** | 关联写入 |
| **期望输出** | CorrectionRecord.physics_score_at_correction = 该 validation_report 的 overall_score |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-003 |
| **关联追踪** | UAI-DD-MOD-011, UAI-FR-HIL-003 |

#### UAI-UT-CASE-105: 修正原因结构化标签 (UAI-FR-HIL-002)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CorrectionPersister |
| **前置条件** | reason_tags = ['joint_position_wrong'] |
| **输入** | submit_correction |
| **操作** | 写入 |
| **期望输出** | Record.reason_tags 包含该标签; reason_text 可选 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-002 |
| **关联追踪** | UAI-DD-MOD-011 |

#### UAI-UT-CASE-106: user_id 脱敏

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | CorrectionPersister |
| **前置条件** | corrected_by = 'user@example.com' (邮箱) |
| **输入** | submit_correction |
| **操作** | 写入 |
| **期望输出** | Record.corrected_by 存储为脱敏值 (e.g. hash or 'user_<short_hash>'); 不存明文邮箱 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-002, UAI-DD-DATA-§3.5 |
| **关联追踪** | UAI-DD-MOD-011, UAI-NFR-SEC-002 |

#### UAI-UT-CASE-107: 多次修正迭代 (不覆盖)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CorrectionPersister |
| **前置条件** | 同一 hypothesis_id 已存在 correction_id=1 |
| **输入** | submit_correction(同 hypothesis_id, 新 corrected_value) |
| **操作** | 再次写入 |
| **期望输出** | 产生新 correction_id=2; 旧 correction_id=1 仍可查询; 不覆盖 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-001, UAI-DD-REL-002 |
| **关联追踪** | UAI-DD-MOD-011, UAI-DD-REL-§4 |

#### UAI-UT-CASE-108: final_accepted 标记

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CorrectionPersister |
| **前置条件** | Artist 提交 final accepted 结果 |
| **输入** | submit_correction with final_accepted=true |
| **操作** | 写入 |
| **期望输出** | Record.final_accepted=true; 可被查询为'最终采纳'结果 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-001 |
| **关联追踪** | UAI-DD-MOD-011 |

#### UAI-UT-CASE-109: 聚焦不确定区域标记 (UAI-FR-HIL-005)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CorrectionRequestValidator (输出低置信度假设列表) |
| **前置条件** | 已有 hypotheses, 多个 final_confidence < 0.5 |
| **输入** | list_low_confidence_hypotheses(threshold=0.5) |
| **操作** | 查询 |
| **期望输出** | 返回低置信度假设列表; 与 UI/CLI 配合供 Artist 优先审查 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-005 |
| **关联追踪** | UAI-DD-MOD-011, UAI-FR-HIL-005 |

#### UAI-UT-CASE-110: Provider 抽象: ExperienceGraphStore 可替换

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CorrectionPersister |
| **前置条件** | In-memory vs Persistent 两种 impl |
| **输入** | 同 submit_correction, 不同 impl |
| **操作** | 调用 |
| **期望输出** | 调用方无修改; Record 写入两个不同 store 一致 |
| **Mock 策略** | 两种 ExperienceGraphStore impl |
| **覆盖需求** | UAI-NFR-EXT-001 |
| **关联追踪** | UAI-DD-MOD-011 |


---

### MOD-012 (UAI-DD-MOD-012) — Learning Loop / Pattern Mining Worker

**职责**: 离线/异步从 Experience Graph 挖掘 Pattern/Rule, 回写 Pattern Graph

**内部组件**: `ExperienceScanner`, `PatternAbstractor`, `PatternGraphWriter`

**关联追踪**: UAI-FR-LEARN-001~003, UAI-FR-GRAPH-003, UAI-DD-ALG-004

**测试目标**:
- ExperienceScanner 增量扫描基于 schema_version + 时间戳
- PatternAbstractor 聚类 + 规则归纳, support_count >= MIN_SUPPORT
- Pattern 版本管理 (pattern_version 递增)
- 失败案例保留, 不被静默丢弃 (UAI-FR-LEARN-002)

**测试用例**:

#### UAI-UT-CASE-111: ExperienceScanner 增量扫描

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ExperienceScanner |
| **前置条件** | ExperienceGraph 100 条记录, cursor=t |
| **输入** | scan(since=t, schema_version=current) |
| **操作** | 扫描 |
| **期望输出** | 仅返回 t 之后且 schema_version 匹配的记录; 不重复扫描 |
| **Mock 策略** | ExperienceGraphStore mock |
| **覆盖需求** | UAI-FR-LEARN-001, UAI-DATA-003 |
| **关联追踪** | UAI-DD-MOD-012 |

#### UAI-UT-CASE-112: PatternAbstractor 聚类生成 Pattern

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | PatternAbstractor |
| **前置条件** | 20 条相似 experience_records (相同 condition_signature) |
| **输入** | abstract(records, MIN_SUPPORT=10) |
| **操作** | 聚类 |
| **期望输出** | 产生 1 个 Pattern; support_count=20; condition_signature 稳定 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAPH-003, UAI-DD-ALG-004 |
| **关联追踪** | UAI-DD-MOD-012, UAI-DD-ALG-004 |

#### UAI-UT-CASE-113: PatternAbstractor support 不足不生成

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | PatternAbstractor |
| **前置条件** | 5 条相似 (MIN_SUPPORT=10) |
| **输入** | abstract |
| **操作** | 聚类 |
| **期望输出** | 不生成 Pattern; 返回 Ok(无变化) 或 Err(InsufficientSupport); 不写 Pattern Graph |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-ALG-004, UAI-FR-GRAPH-003 |
| **关联追踪** | UAI-DD-MOD-012 |

#### UAI-UT-CASE-114: Pattern 版本递增

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PatternGraphWriter |
| **前置条件** | 已有 Pattern(pattern_id=X, pattern_version=3) |
| **输入** | update_pattern(new_cluster) |
| **操作** | 更新 |
| **期望输出** | 新 Pattern: pattern_id=X, pattern_version=4; 旧版本仍可查询 (不覆盖) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-LEARN-003, UAI-DATA-003 |
| **关联追踪** | UAI-DD-MOD-012, UAI-FR-LEARN-003 |

#### UAI-UT-CASE-115: 失败案例保留参与挖掘 (UAI-FR-LEARN-002)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ExperienceScanner, PatternAbstractor |
| **前置条件** | ExperienceGraph 含 5 条 failed_validation + 5 条 corrected_by_human |
| **输入** | scan + abstract |
| **操作** | 扫描+挖掘 |
| **期望输出** | 失败/修正案例被纳入聚类; 产生的 Pattern 体现「失败模式」或「修正模式」 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-LEARN-002 |
| **关联追踪** | UAI-DD-MOD-012, UAI-FR-LEARN-002 |

#### UAI-UT-CASE-116: Counterexample 关联

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | PatternAbstractor |
| **前置条件** | Pattern A 含 counterexample 1 条 (相同 signature 但结论相反) |
| **输入** | abstract |
| **操作** | 挖掘 |
| **期望输出** | Pattern A.counterexample_refs 含该条引用 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAPH-003, UAI-DD-DATA-§3.6 |
| **关联追踪** | UAI-DD-MOD-012, UAI-DD-DATA-§3.6 |

#### UAI-UT-CASE-117: Pattern deprecation 不物理删除

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | PatternGraphWriter |
| **前置条件** | Pattern X 已被 update_pattern 替换为 V2 |
| **输入** | deprecate(X) |
| **操作** | 弃用 |
| **期望输出** | Pattern X 状态 = Deprecated (而非物理删除); 历史假设仍可追溯到 X |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-REL-§4, UAI-FR-GRAPH-003 |
| **关联追踪** | UAI-DD-MOD-012, UAI-DD-REL-§4 |

#### UAI-UT-CASE-118: Pattern 抽象的不变量

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | PatternAbstractor |
| **前置条件** | 30 组随机 experience_records (含高斯聚类) |
| **输入** | abstract |
| **操作** | 属性测试 |
| **期望输出** | (1) 支持数 ≥ MIN_SUPPORT; (2) confidence ∈ [0, 1]; (3) evidence_refs 非空; (4) support_count 与 evidence_refs 长度一致 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAPH-003, UAI-DD-DATA-§3.6 |
| **关联追踪** | UAI-DD-MOD-012 |

#### UAI-UT-CASE-119: Worker 异步执行不阻塞主流程

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 (异步执行) |
| **前置条件** | 后台 Worker 进程 |
| **输入** | start_worker() |
| **操作** | 启动 |
| **期望输出** | Worker 独立调度 (e.g. tokio::spawn); 不阻塞 ProcessingRun 主流程; 失败仅记录日志 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-PERF-002, UAI-BD-FUNC-010 |
| **关联追踪** | UAI-DD-MOD-012, UAI-BD-FUNC-010 |

#### UAI-UT-CASE-120: 数据保留策略 (UAI-DATA-004)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ExperienceScanner |
| **前置条件** | ExperienceGraph 大量历史记录 |
| **输入** | scan with retention_policy |
| **操作** | 扫描 + 归档 |
| **期望输出** | 不主动清理失败案例; 仅在显式 archive 调用下归档 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DATA-004 |
| **关联追踪** | UAI-DD-MOD-012, UAI-DATA-004 |


---

### MOD-013 (UAI-DD-MOD-013) — API Gateway / CLI

**职责**: 对外暴露资产提交/结果查询/修正提交接口; CLI 为 MVP 主要交互形态

**内部组件**: `RequestRouter`, `RequestSchemaValidator`, `ResponseSerializer`, `CliCommandDispatcher`

**关联追踪**: UAI-API-001~004, UAI-DD-IF-001~004, UAI-BD-IF-005, UAI-NFR-OBS-002

**测试目标**:
- RequestSchemaValidator 字段级校验 (对应 §8.1-8.3)
- ResponseSerializer 三段式封装 (status/data/error)
- CLI 子命令映射正确 (submit/status/result/correct/batch-submit/export)
- 请求路由到内部模块 1:1 (无业务逻辑)

**测试用例**:

#### UAI-UT-CASE-121: CLI submit 子命令映射

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CliCommandDispatcher |
| **前置条件** | uai submit test.obj --type static_mesh |
| **输入** | CLI parse + dispatch |
| **操作** | 调用 UAI-DD-IF-001 |
| **期望输出** | 请求字段: asset_content_ref, asset_type=StaticMesh; 响应 run_id, status=Accepted |
| **Mock 策略** | 无 (CLI 调内部模块) |
| **覆盖需求** | UAI-API-001, UAI-DD-IF-001 |
| **关联追踪** | UAI-DD-MOD-013, UAI-DD-IF-001 |

#### UAI-UT-CASE-122: CLI status / result 子命令

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CliCommandDispatcher |
| **前置条件** | uai status <run_id> / uai result <run_id> |
| **输入** | CLI parse + dispatch |
| **操作** | 调用 UAI-DD-IF-002 |
| **期望输出** | 请求: run_id; 响应: status, structural_part_graph, hypotheses 摘要, validation_reports, confidence_data, degraded_mode_flags |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-002, UAI-DD-IF-002 |
| **关联追踪** | UAI-DD-MOD-013 |

#### UAI-UT-CASE-123: CLI correct 子命令

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CliCommandDispatcher |
| **前置条件** | uai correct <hypothesis_id> --value <...> |
| **输入** | CLI parse + dispatch |
| **操作** | 调用 UAI-DD-IF-003 |
| **期望输出** | 请求: hypothesis_id, corrected_value; 响应: correction_id, accepted |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-003, UAI-DD-IF-003 |
| **关联追踪** | UAI-DD-MOD-013 |

#### UAI-UT-CASE-124: CLI batch-submit 异步队列

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CliCommandDispatcher |
| **前置条件** | uai batch-submit <dir> 含 10 个 .obj |
| **输入** | CLI parse + 异步循环 |
| **操作** | 10 次 UAI-DD-IF-001 |
| **期望输出** | 10 个 run_id; 不阻塞; 顺序或并行由实现决定 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-PERF-002, UAI-API-004 |
| **关联追踪** | UAI-DD-MOD-013, UAI-NFR-PERF-002 |

#### UAI-UT-CASE-125: CLI export 子命令

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CliCommandDispatcher |
| **前置条件** | uai export <run_id> --format skeleton |
| **输入** | CLI parse + 调用 UAI-BD-FUNC-011 导出 |
| **操作** | 导出 |
| **期望输出** | 本地文件: skeleton.fbx (或指定格式); 包含 Universal Rig 子集 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-003, UAI-BD-FUNC-011 |
| **关联追踪** | UAI-DD-MOD-013, UAI-DD-IF-004 |

#### UAI-UT-CASE-126: RequestSchemaValidator 字段级校验

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | RequestSchemaValidator |
| **前置条件** | 提交请求缺 asset_type 字段 |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(ValidationError{field: 'asset_type', reason: 'required'}); 不进入内部模块 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-001, UAI-ERR-001, UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-013, UAI-DD-IF-001 |

#### UAI-UT-CASE-127: ResponseSerializer 三段式封装

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ResponseSerializer |
| **前置条件** | 内部模块返回 Result<T, E> |
| **输入** | serialize |
| **操作** | 封装 |
| **期望输出** | Ok 时: {status: Success, data, error: null}; Err 时: {status: Error, data: null, error: {code, message, stage}} |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-IF-§8.0, UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-013, UAI-DD-IF-§8.0 |

#### UAI-UT-CASE-128: RequestRouter 1:1 路由到内部模块

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | RequestRouter |
| **前置条件** | 请求 ID = UAI-API-001 (submit) |
| **输入** | route |
| **操作** | 路由 |
| **期望输出** | 路由到 UAI-BD-FUNC-001 (Ingestion); 路由映射表静态可验证 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-001~005, UAI-BD-IF-001~004 |
| **关联追踪** | UAI-DD-MOD-013, UAI-BD-IF-§7 |

#### UAI-UT-CASE-129: CLI 错误友好提示 (UAI-NFR-OBS-001)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CliCommandDispatcher, ResponseSerializer |
| **前置条件** | 提交不存在的文件 |
| **输入** | uai submit nonexistent.obj |
| **操作** | 调用 |
| **期望输出** | stderr 友好错误: 'Error: file not found: nonexistent.obj'; 非 panic / stack trace |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-OBS-001, UAI-ERR-003 |
| **关联追踪** | UAI-DD-MOD-013 |

#### UAI-UT-CASE-130: V1+: API Gateway 网络层 (HTTP/gRPC)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | RequestRouter (V1+ 网络层扩展) |
| **前置条件** | V1+ 实现: HTTP server (e.g. axum) |
| **输入** | POST /v1/assets (JSON) |
| **操作** | HTTP 请求 |
| **期望输出** | 字段映射与 CLI 一致; 状态码对应 status (200 Success, 400 Rejected, 500 Error) |
| **Mock 策略** | HTTP test client |
| **覆盖需求** | UAI-API-001~005 (V1+ 网络化) |
| **关联追踪** | UAI-DD-MOD-013, UAI-BD-NFR-005 |


---
