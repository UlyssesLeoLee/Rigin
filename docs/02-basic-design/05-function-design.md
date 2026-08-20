# §5. 机能设计（UAI-BD-FUNC-*）

> 📄 **来源**: `UAI-BD-001 §5` ([返回原文](../02-basic-design/UAI-Basic-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 基本设计书  
> ⬅️ 上一节: [04-system-architecture](04-system-architecture.md) | ➡️ 下一节: [06-data-design](06-data-design.md)

---


对每个核心处理阶段给出：输入、处理概要、输出、异常处理方针。（详细算法留待详细设计阶段）

### 5.1 UAI-BD-FUNC-001 几何特征抽取

- 输入：Ingestion 后的内部统一网格表示
- 处理概要：并行计算曲率/厚度/体积/伸长度/对称性/空间关系/测地距离/中轴结构，产出 GeometryEvidence 记录
- 输出：GeometryEvidence（关联至 Region ID）
- 异常处理：退化网格（非流形/孤立顶点）须被 Ingestion 阶段提前拦截（UAI-BD-FUNC-013）；若局部特征计算失败，标记该 Region 特征缺失，不阻断整体流程（对应 UAI-ERR-002）
- 对应需求：UAI-FR-GEO-001~006

### 5.2 UAI-BD-FUNC-002 拓扑特征抽取

- 输入：内部统一网格表示
- 处理概要：计算连通性/组件/边界/缝合线/分支/环路/瓶颈/区域邻接，产出 TopologyEvidence 与 Region Adjacency Graph
- 输出：TopologyEvidence、Region Adjacency Graph
- 设计约束：瓶颈检测结果须以"证据强度分数"形式输出，不得直接输出布尔型"是否为关节"结论（对应 UAI-FR-TOP-006 的设计落地）
- 对应需求：UAI-FR-TOP-001~006

### 5.3 UAI-BD-FUNC-003 层级化结构拆分

- 输入：GeometryEvidence、TopologyEvidence、Region Adjacency Graph
- 处理概要：自顶向下递归应用 Structural Grammar 规则集（Bottleneck/Motion Independence/Deformation Continuity/Symmetry/Repetition/Chain/Hub/Physics Override Rule），对每个 Region 输出"继续拆分 / 终止"判定及触发规则引用
- 输出：Structural Part Graph（层级树 + 每层判定依据）
- 对应需求：UAI-FR-DEC-001~004、UAI-FR-GRAM-001~003

### 5.4 UAI-BD-FUNC-004 向量+图联合检索

- 输入：Structural Part Graph 中各 Region 的特征向量（Geometry/Topology Vector，MVP 子集）
- 处理概要：先执行向量近似最近邻检索获得候选相似历史 Region 集合，再对候选集合执行 Graph Matching（比对 Instance Graph 关系模式），输出结构化 Similar Pattern 候选列表
- 输出：Similar Pattern 候选（含相似度分数、来源 Instance/Pattern 引用）
- 对应需求：UAI-FR-VEC-001~004、UAI-FR-GRAPH-001~003

### 5.5 UAI-BD-FUNC-005 LLM 结构假设生成

- 输入：Structural Evidence（Geometry+Topology+可选 Motion/Physics 摘要）+ Similar Pattern 候选
- 处理概要：调用 LLM Reasoning Adapter，输入结构化证据摘要（非原始几何），输出至少一个主假设与一个备选假设，每个假设以 Structural DSL 表达，附带触发规则/证据引用
- 输出：DSL 假设列表（主 + 备选），每项含 Confidence（初步，未经物理验证）
- 异常处理：LLM 调用失败或返回不可解析 DSL 时，须触发降级路径（如回退至纯规则驱动假设），不得让整体流程失败
- 对应需求：UAI-FR-AI-001~006、UAI-FR-DSL-001~002

### 5.6 UAI-BD-FUNC-006 DSL 编译

- 输入：DSL 假设
- 处理概要：确定性编译为 Structural Graph / Articulation Graph / Rig Graph（Universal Rig Graph 子集）/ Skeleton / Constraints / Skinning Regions
- 输出：编译后的 Rig Hypothesis（结构化，非 DSL 文本）
- 异常处理：DSL 语法/语义非法时拒绝编译并返回结构化错误（阶段+原因），不得静默产出不完整 Rig
- 对应需求：UAI-FR-DSL-003、UAI-FR-RIG-001~003

### 5.7 UAI-BD-FUNC-007 物理验证

- 输入：Rig Hypothesis（一个或多个）
- 处理概要：对每个假设执行 Motion Probe，驱动物理仿真，检测 Penetration/Stretching/Volume Loss/Joint Instability/Constraint Violation（MVP 三项：Penetration/Stretching/Joint Instability，见需求 §39）
- 输出：Validation Report（每假设一份，含通过/失败项与量化分数）
- 处理：验证结果反馈至假设排序（重排序或触发修正建议）
- 对应需求：UAI-FR-PHY-001~009

### 5.8 UAI-BD-FUNC-008 置信度与解释汇总

- 输入：Rig Hypothesis 列表 + Validation Report + Similar Pattern 引用
- 处理概要：综合规则触发证据、检索相似度、物理验证结果，计算最终 Confidence，生成正/负证据说明与备选假设摘要
- 输出：Confidence Data（对应需求结构：Confidence/Evidence/Alternative/Reason/Validation Result）
- 对应需求：UAI-FR-CONF-001~003

### 5.9 UAI-BD-FUNC-009 人工修正录入

- 输入：Artist 提交的修正（针对特定 Joint Candidate / Region）
- 处理概要：记录原始 AI 判断快照、修正结果、修正原因（可选结构化标签+自由文本）、当前 Physics Score，标记 Final Accepted Result
- 输出：Correction Record（写入 Experience Graph）
- 对应需求：UAI-FR-HIL-001~005

### 5.10 UAI-BD-FUNC-010 经验回写与规律挖掘

- 输入：Experience Graph 中新增的处理记录（含成功/失败/人工修正）
- 处理概要：异步批处理任务定期（或触发式）扫描新增记录，聚合相似证据模式，更新或新增 Pattern/Rule（含 Confidence/Support/Evidence/Counterexample/Version）
- 输出：Pattern Graph 更新
- 对应需求：UAI-FR-LEARN-001~003、UAI-FR-GRAPH-003、UAI-FR-GRAPH-005

### 5.11 UAI-BD-FUNC-011 Rig 结果导出

- 输入：最终确认（或高置信度未修正）的 Rig Hypothesis
- 处理概要：将 Universal Rig Graph 导出为 Skeleton（含 Joint/Axis/DOF/Range of Motion，MVP 子集）
- 输出：导出结果（对应需求定义书 附录 A.2 输出范围分级）
- 对应需求：UAI-FR-RIG-003~006

### 5.12 UAI-BD-FUNC-012 API/CLI 请求处理

- 输入：外部请求（资产提交/结果查询/修正提交）
- 处理概要：请求校验 → 路由至对应内部服务 → 结构化响应
- 输出：API/CLI 响应（见 §7 接口设计）
- 对应需求：UAI-API-001~005

### 5.13 UAI-BD-FUNC-013 输入校验（Ingestion）

- 输入：原始资产文件
- 处理概要：格式校验、非流形/退化几何检测、大小限制校验
- 输出：内部统一表示 或 结构化拒绝原因
- 对应需求：UAI-NFR-SEC-001、UAI-ERR-001

---
