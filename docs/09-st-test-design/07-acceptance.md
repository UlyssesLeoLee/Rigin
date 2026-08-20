# §7. 验收测试 (受け入れテスト)

> 📄 **来源**: `UAI-ST-001 §7` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [06-business-scenarios](06-business-scenarios.md) | ➡️ 下一节: [08-non-functional](08-non-functional.md)

---


本节针对 UAI-REQ-001 §37 定义的 8 条验收标准 (AC-01~08) 逐一定义系统级验收测试。验收测试由业务方与 QA 共同签字。

**AC 是 ST 的硬性门禁, 不通过任意一条, 系统不得发布。**

### AC-01: AC-01: 未知类别资产产出非空结果

**类别**: acceptance

**关联 UC**: UC-01, UC-09

**关联追踪**: UAI-REQ-§37 AC-01, UAI-FR-DEC-004, KPI: Unknown Category Generalization

**测试目标**: 对训练库外的未知类别资产, 系统能产出非空 Structural Part Graph + 至少 1 个 Articulation Hypothesis (验收硬性要求)。

**前置条件**:
- 至少 1 个未知/虚构类别测试资产 (FIX-003)
- CLI uai 可执行; Mock Providers 已启动 (PoC)

**测试步骤**:
1. uai submit FIX-003.obj --type static_mesh
2. uai status <run_id> 轮询至终态
3. uai result <run_id> 读取结果

**期望结果**:
- Run status = Completed 或 PartiallyCompleted
- structural_part_graph 非空 (至少 1 节点)
- hypotheses 列表非空 (至少 1 个主假设)
- 不抛 'unknown category' 错误

**Mock 策略**: UAI-MOCK-001 完整 Mock 项目

**覆盖需求**: UAI-FR-DEC-003, UAI-FR-DEC-004, AC-01

**关联 KPI**: Unknown Category Generalization (KPI-11)


---

### AC-02: AC-02: 高 Bottleneck 但非关节反例不误判

**类别**: acceptance

**关联 UC**: UC-01, UC-08

**关联追踪**: UAI-REQ-§37 AC-02, UAI-FR-TOP-006 ★ 强约束, UAI-BD-TEST-002

**测试目标**: 对存在 Topological Bottleneck 但已知非关节的构造测试用例, 系统不得将其误判为 Joint; 置信度应显著低于真实关节案例 (验收硬性要求, R-02 风险验证)。

**前置条件**:
- FIX-004 (哑铃形单一刚体, 已知高 Bottleneck 但物理不可动)
- FIX-005 (铰接双段, 真实关节对照组)

**测试步骤**:
1. 对 FIX-004 跑完整链路, 收集 final_confidence
2. 对 FIX-005 跑完整链路, 收集 final_confidence
3. 对比两个 final_confidence

**期望结果**:
- FIX-004 final_confidence 显著低于 FIX-005 (建议差值 > 0.3)
- FIX-004 不被输出为 Joint Candidate (高置信度)
- FIX-005 关节候选 confidence > 0.7

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-FR-TOP-006 ★ 强约束, R-02, AC-02, PoC-EXIT-002

**关联 KPI**: Joint Discovery Accuracy (KPI-02)


---

### AC-03: AC-03: Joint Candidate 附 Confidence/Evidence/Alternative

**类别**: acceptance

**关联 UC**: UC-08

**关联追踪**: UAI-REQ-§37 AC-03, UAI-FR-CONF-001~002

**测试目标**: 每个输出的 Joint Candidate 均附带 Confidence、Evidence、Alternative 三项 (UAI-FR-CONF-001)。

**前置条件**:
- FIX-001 或 FIX-005

**测试步骤**:
1. uai submit + uai result

**期望结果**:
- 每个 Joint Candidate 含 confidence (Float32 0-1)
- 每个 Joint Candidate 含 evidence 列表 (含 triggering_rules 引用)
- 每个 Joint Candidate 含 alternative (主+备选, 至少 1 备选)

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-FR-CONF-001, UAI-FR-CONF-002, UAI-FR-AI-003, AC-03

**关联 KPI**: Confidence Calibration (KPI-12)


---

### AC-04: AC-04: Rig Hypothesis 物理验证通过率 ≥ 60%

**类别**: acceptance

**关联 UC**: UC-03

**关联追踪**: UAI-REQ-§37 AC-04 (MVP 目标), UAI-FR-PHY-001~009, KPI: Physics Stability

**测试目标**: 至少 60% (MVP 目标) 的 Rig Hypothesis 通过基础物理验证 (无严重穿透/关节失稳)。

**前置条件**:
- 10+ 个不同测试资产
- Mock Physics 预置正常通过场景 ≥ 70%

**测试步骤**:
1. 批量跑 10 个资产
2. 统计 ValidationReport.overall_pass=true 的比例

**期望结果**:
- 通过率 ≥ 60% (MVP 目标)
- 失败案例不静默丢弃 (写入 Experience Graph)

**Mock 策略**: UAI-MOCK-001 (PoC); V1+ 真实 Physics

**覆盖需求**: UAI-FR-PHY-001~009, AC-04

**关联 KPI**: Physics Stability (KPI-10), Penetration Rate (KPI-08), Volume Preservation (KPI-09)


---

### AC-05: AC-05: 人工修正可被提交/存储/查询

**类别**: acceptance

**关联 UC**: UC-05

**关联追踪**: UAI-REQ-§37 AC-05, UAI-FR-HIL-001, 003, 004

**测试目标**: 人工修正可被提交、存储, 并可在 Experience Graph 中查询到。

**前置条件**:
- 已有 run_id + hypothesis_id

**测试步骤**:
1. uai correct <hypothesis_id> --value <JSON>
2. 查询 Experience Graph 验证记录存在

**期望结果**:
- CLI 返回 correction_id
- Experience Graph 含 CorrectionRecord (含 original_snapshot)
- Record 字段完整 (corrected_value, reason, physics_score_at_correction)

**Mock 策略**: UAI-MOCK-001 (PoC); V1+ 真实 ExperienceGraphStore

**覆盖需求**: UAI-FR-HIL-001, UAI-FR-HIL-003, UAI-FR-HIL-004, AC-05

**关联 KPI**: Human Correction Time (KPI-13)


---

### AC-06: AC-06: 核心领域逻辑以 Rust 实现, Python 仅限 AI Adapter

**类别**: acceptance

**关联 UC**: —

**关联追踪**: UAI-REQ-§37 AC-06, UAI-NFR-GEN-001~003, UAI-NFR-RUST-001~003

**测试目标**: 核心领域逻辑代码 (几何/拓扑/图/DSL/Compiler/验证协调) 以 Rust 实现; Python 代码 (如有) 仅存在于隔离的 AI Adapter 层, 可通过代码审查验证。

**前置条件**:
- PoC 代码库完成

**测试步骤**:
1. 代码审查: 统计 Rust/Python 代码量与位置
2. CI 检查: Python 文件不在 core/ 目录
3. Linter: 检测 core 目录的 import 路径, 禁止从 Python 侧 import core domain

**期望结果**:
- Core domain (lib.rs 起的 domain 层) 100% Rust
- Python 仅存在于 adapters/llm/ 或类似隔离目录
- AI Adapter 进程边界清晰 (subprocess/IPC, 非共享内存)

**Mock 策略**: 无 (代码审查)

**覆盖需求**: UAI-NFR-GEN-001~003, UAI-NFR-RUST-001~003, R-04, AC-06

**关联 KPI**: — (架构合规性)


---

### AC-07: AC-07: 失败案例可被查询, 不被丢弃

**类别**: acceptance

**关联 UC**: —

**关联追踪**: UAI-REQ-§37 AC-07, UAI-FR-LEARN-002, UAI-FR-GRAPH-005

**测试目标**: 失败案例在系统中可查询, 不因处理失败而被丢弃 (R-09 学习闭环风险验证)。

**前置条件**:
- 至少 5 个失败案例 (ValidationReport.overall_pass=false)

**测试步骤**:
1. 跑批量, 收集失败案例
2. 查询 Experience Graph: 失败案例数 == 处理失败数
3. Pattern Mining Worker 扫描: 失败案例被纳入聚类

**期望结果**:
- 失败案例数 = ProcessingRun.status=Failed 或 PartiallyCompleted 数
- Experience Graph 包含失败案例 (含 ValidationReport)
- Pattern Abstractor 失败案例被纳入 (产生「失败模式」Pattern)

**Mock 策略**: UAI-MOCK-001 (注入失败)

**覆盖需求**: UAI-FR-LEARN-002, UAI-FR-GRAPH-005, R-09, AC-07

**关联 KPI**: — (闭环完整性)


---

### AC-08: AC-08: MVP 全链路端到端可跑通

**类别**: acceptance

**关联 UC**: UC-01~UC-08

**关联追踪**: UAI-REQ-§37 AC-08, UAI-REQ-§39 MVP Scope, PoC-EXIT-001

**测试目标**: MVP 全链路 (Static Mesh → Geometry/Topology 特征 → Region Graph → 层级拆分 → 检索 → LLM 假设 → Joint Candidate → 简化物理验证) 可端到端跑通并产出结果。

**前置条件**:
- 至少 3 个 MVP 范围资产 (FIX-001~005 子集)

**测试步骤**:
1. 跑 MVP 链路: submit → result
2. 验证每个阶段产出

**期望结果**:
- 链路不崩溃/不挂起
- 每阶段产出符合 §39 MVP 范围 (含 Skeleton 基础子集 + ValidationReport 简化三项)
- ProcessingRun.status = Completed

**Mock 策略**: UAI-MOCK-001 (PoC)

**覆盖需求**: UAI-REQ-§39, AC-08, PoC-EXIT-001

**关联 KPI**: End-to-end Success Rate


---
