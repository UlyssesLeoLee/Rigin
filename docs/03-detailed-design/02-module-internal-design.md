# §2. 模块内部设计（UAI-DD-MOD-*）

> 📄 **来源**: `UAI-DD-001 §2` ([返回原文](../03-detailed-design/UAI-Detailed-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 详细设计书  
> ⬅️ 上一节: [01-purpose-scope](01-purpose-scope.md) | ➡️ 下一节: [03-data-design](03-data-design.md)

---


> 每个模块对应 `UAI-BD-001` §4.2 的一个 UAI-BD-ARC-*。内部组件以"职责单元"描述，非具体类/结构体代码。

### 2.1 UAI-DD-MOD-001（对应 UAI-BD-ARC-001 Ingestion & Validation）

内部组件：
- `FormatDetector`：识别输入资产文件格式，路由至对应 Parser。
- `MeshParser`（MVP：Static Mesh 专用）：解析为内部统一网格表示（顶点/面/法线/UV，概念结构见 §3.1）。
- `IntegrityValidator`：检测非流形边、孤立顶点、退化三角形、超出大小限制的资产。
- `IngestResultEmitter`：产出 `ProcessingRun`（状态=Accepted/Rejected）。

处理契约（概念级，非代码）：
```
ingest(raw_asset: AssetFile, asset_type: AssetTypeTag) -> Result<InternalMesh, IngestError>
```
判定条件：`IntegrityValidator` 发现严重缺陷（非流形比例 > 阈值 T_manifold，具体数值留待 PoC 基准确定）时返回 `IngestError::IntegrityViolation`；轻微缺陷（如孤立顶点少量存在）允许通过但记录 `warnings[]`。

### 2.2 UAI-DD-MOD-002（对应 UAI-BD-ARC-002 Geometry Feature Engine）

内部组件：
- `CurvatureEstimator`：逐顶点/逐面曲率估计。
- `ThicknessVolumeEstimator`：局部厚度与体积估计（如基于射线投射或距离场近似，具体算法见 §7.2）。
- `ElongationSymmetryAnalyzer`：形状伸长度与对称性分析。
- `SpatialRelationBuilder`：区域间空间关系与测地距离计算。
- `MedialStructureExtractor`：中轴/骨架结构提取。
- `GeometryEvidenceAggregator`：汇总以上输出为统一 `GeometryEvidence` 记录（字段见 §3.2）。

处理契约：
```
extract_geometry(mesh: InternalMesh, regions: RegionSet) -> Map<RegionId, GeometryEvidence>
```
并行化设计：以 Region 为并行任务单元（对应 UAI-BD-NFR-001），各 Region 计算相互独立，聚合阶段串行合并。

### 2.3 UAI-DD-MOD-003（对应 UAI-BD-ARC-003 Topology Feature Engine）

内部组件：
- `ConnectivityAnalyzer`：连通分量与组件划分。
- `BoundarySeamDetector`：边界与缝合线检测。
- `BranchLoopDetector`：分支与环路检测（基于图论：度数分析、环检测算法）。
- `BottleneckScorer`：瓶颈强度评分（输出连续分数 `bottleneck_score ∈ [0,1]`，**不输出布尔关节判定**，落实 UAI-FR-TOP-006 / UAI-BD-FUNC-002 设计约束）。
- `RegionAdjacencyBuilder`：构建 Region Adjacency Graph。

处理契约：
```
extract_topology(mesh: InternalMesh, regions: RegionSet) -> Map<RegionId, TopologyEvidence> + RegionAdjacencyGraph
```

### 2.4 UAI-DD-MOD-004（对应 UAI-BD-ARC-004 Structural Decomposition Engine）

内部组件：
- `GrammarRuleEngine`：加载并执行 Structural Grammar 规则集（Bottleneck/Motion Independence/Deformation Continuity/Symmetry/Repetition/Chain/Hub/Physics Override Rule），每条规则实现统一接口 `evaluate(region, evidence_context) -> RuleVerdict{trigger: bool, confidence: f32, explanation: String}`。
- `DecompositionController`：自顶向下递归调用 `GrammarRuleEngine`，对每个 Region 综合多条规则判定结果决定"继续拆分/终止"。
- `PartGraphBuilder`：将判定结果组装为 Structural Part Graph（层级树，节点含触发规则引用列表）。

判定综合方针（UAI-DD-MOD-004-A）：多规则判定采用"加权证据累积"方式（非简单投票），具体权重与阈值留待 PoC 阶段基于标注数据校准；每次判定须记录参与投票的规则集合与各自 `confidence`，保证可解释性（对应 UAI-FR-GRAM-002）。

### 2.5 UAI-DD-MOD-005（对应 UAI-BD-ARC-005 Retrieval Coordinator）

内部组件：
- `VectorQueryClient`：向 Vector Store 抽象接口发起 Top-K 近似最近邻查询（K 为可配置参数）。
- `GraphMatcher`：对 Top-K 候选执行关系模式匹配（子图同构近似匹配，允许部分匹配并输出匹配度分数）。
- `PatternCandidateRanker`：综合向量相似度与图匹配度产出最终 Similar Pattern 候选列表。

处理契约：
```
retrieve(region_vector: GeometryVector + TopologyVector, k: u32) -> List<SimilarPatternCandidate{pattern_ref, vector_similarity, graph_match_score}>
```

### 2.6 UAI-DD-MOD-006（对应 UAI-BD-ARC-006 Structural DSL Layer）

内部组件：
- `DslGrammarSpec`：DSL 语法定义（对应 UAI-BD-DSL-001~004 设计方针的正式化，语法规则见 §6）。
- `DslSerializer` / `DslValidator`：DSL 文本的语法/语义合法性校验（不做编译，仅校验）。

### 2.7 UAI-DD-MOD-007（对应 UAI-BD-ARC-007 LLM Reasoning Adapter）

内部组件：
- `EvidenceSummarizer`：将 GeometryEvidence/TopologyEvidence/SimilarPatternCandidate 压缩为面向 LLM 的结构化摘要（避免传入原始几何，落实 UAI-FR-AI-001）。
- `PromptComposer`：组装结构化输入（非自由文本拼接，采用固定字段模板，便于版本化与回归测试）。
- `LlmProviderClient`：调用抽象 LLM Provider 接口（§8.5）。
- `DslResponseParser`：解析 LLM 输出为候选 DSL 假设列表；解析失败触发降级路径（UAI-DD-MOD-007-FALLBACK，见 §5.2）。
- `HypothesisRanker`（初步）：按 LLM 自报置信度与规则触发强度做初排序（非最终排序，最终排序在物理验证后由模块 010 完成）。

### 2.8 UAI-DD-MOD-008（对应 UAI-BD-ARC-008 Rig Compiler）

内部组件：
- `DslToStructuralGraphCompiler`：DSL → Structural Graph（确定性映射）。
- `StructuralToArticulationCompiler`：Structural Graph → Articulation Graph（关节类型映射，依据 UAI-BD-DSL-003 的 JOINT 类型标注）。
- `ArticulationToRigCompiler`：Articulation Graph → Universal Rig Graph（Bone/Hinge/Ball Joint 等原语实例化，MVP 子集）。
- `SkeletonExporter` / `SkinningRegionEstimator` / `ConstraintExporter`：从 Universal Rig Graph 派生传统 Skeleton/Skinning/Constraints 表示。

编译错误处理：任一编译子阶段失败均返回结构化 `CompileError{stage, reason, dsl_fragment_ref}`，不产出部分 Rig（保证 UAI-FR-DSL-003 的"确定性"语义——要么完整编译成功，要么明确失败）。

### 2.9 UAI-DD-MOD-009（对应 UAI-BD-ARC-009 Physics Validation Coordinator）

内部组件：
- `MotionProbeGenerator`：为给定 Rig Hypothesis 生成标准化运动探测序列（如对每个 Joint 独立施加小幅度旋转/位移，观察形变响应）。
- `PhysicsEngineClient`：调用抽象物理引擎接口（§8.5）执行仿真。
- `ValidationMetricsCollector`：收集 Penetration/Stretching/Volume Loss/Joint Instability/Constraint Violation 等指标（MVP：前三项，见 UAI-BD-FUNC-007）。
- `ValidationReportBuilder`：汇总为 `ValidationReport`（字段见 §3.4）。

### 2.10 UAI-DD-MOD-010（对应 UAI-BD-ARC-010 Confidence & Explanation Service）

内部组件：
- `EvidenceAggregator`：汇总规则触发证据、检索相似度、LLM 自报置信度、物理验证结果。
- `ConfidenceCalculator`：按加权公式（设计方针见 UAI-DD-MOD-010-A）计算最终 Confidence。
- `ExplanationComposer`：生成正/负证据说明文本（结构化字段，非纯自由文本，便于 UI/CLI 一致渲染）。

UAI-DD-MOD-010-A（置信度计算设计方针）：`final_confidence = f(rule_evidence_strength, retrieval_similarity, llm_self_confidence, physics_validation_score)`，具体函数形式（线性加权 vs 学习型校准模型）与各分量权重留待 PoC 阶段基于 Confidence Calibration 实验确定（对应需求 Open Issue OI-02），本阶段仅确定输入分量与输出契约。

### 2.11 UAI-DD-MOD-011（对应 UAI-BD-ARC-011 Human-in-the-loop Correction Service）

内部组件：
- `CorrectionRequestValidator`：校验修正请求的目标引用有效性。
- `CorrectionSnapshotBuilder`：记录修正前的 AI 判断快照（避免后续 Pattern Mining 时原始状态不可追溯）。
- `CorrectionPersister`：写入 `CorrectionRecord`（字段见 §3.5），关联 Experience Graph。

### 2.12 UAI-DD-MOD-012（对应 UAI-BD-ARC-012 Learning Loop / Pattern Mining Worker）

内部组件：
- `ExperienceScanner`：定期扫描 Experience Graph 新增记录（增量扫描，基于 `schema_version` + 时间戳游标）。
- `PatternAbstractor`：从相似证据模式的多个实例中抽象候选 Pattern（聚类 + 规则归纳，具体算法方针见 §7.4）。
- `PatternGraphWriter`：写入/更新 Pattern/Rule（含版本号递增、Counterexample 关联）。

### 2.13 UAI-DD-MOD-013（对应 UAI-BD-ARC-013 API Gateway / CLI）

内部组件：
- `RequestRouter`：路由至内部模块（013 是唯一直接暴露给外部 Client 的模块）。
- `RequestSchemaValidator`：字段级请求校验（与 §5 接口详细设计一致）。
- `ResponseSerializer`：统一响应封装（含 `status`/`data`/`error` 三段式，见 §5.0）。
- `CliCommandDispatcher`：CLI 子命令（`submit`/`status`/`result`/`correct`/`batch-submit`/`export`）到内部 API 调用的映射。

---
