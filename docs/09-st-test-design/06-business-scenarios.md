# §6. 业务场景 (业务シナリオ)

> 📄 **来源**: `UAI-ST-001 §6` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [05-strategy](05-strategy.md) | ➡️ 下一节: [07-acceptance](07-acceptance.md)

---


本节针对 UAI-REQ-001 §11 定义的 9 个 Use Case (UC-01~09) 与 §10 User Journey 逐一定义 E2E 场景测试。

### 6.0 实现状态（2026-12-25 第 35 轮实测）

> 📌 本小节是**实测记录**，**不是**规格改写：每条「可执行」判定都对应仓内
> **一条可复跑的用例**（`uai-tests/tests/st_business_scenarios.rs`），
> 不可判定的部分**逐条登记为 BACKLOG**，**不**在本节改写任何期望。
> 聚合脚本 `scripts/run_st_uc_scenarios.ps1`，报告 `reports/st-uc/`。

| UC | 本轮用例 | 判定 | 不可判定的部分 |
|---|---|---|---|
| UC-01 | `st_uc01_static_mesh_decomposition_produces_part_graph` | pass | 前置资产 **FIX-001 / FIX-002 不在仓内**（用仓内非模板资产代表） |
| UC-02 | `st_uc02_hypotheses_include_primary_and_alternative` | partial | **逐假设**的 evidence / alternative 字段不在输出面 |
| UC-03 | `st_uc03_physics_veto_demotes_hypothesis_and_keeps_reports` | pass | —— |
| UC-04 | `st_uc04_similarity_retrieval_returns_topk_candidates_vector_before_graph` | partial | **逐 Part 节点**的 `similar_patterns` 不在数据模型内 |
| UC-05 | `st_uc05_human_correction_is_written_into_experience_graph` | pass | —— |
| UC-06 | —— | **不可执行** | `PatternGraph::mine*` **无生产调用者**（B-51 ④） |
| UC-07 | —— | **不可执行** | 规格自身标 `scenario-v1+`（V1+ 不在 PoC 范围；B-55 ① 口径待裁定） |
| UC-08 | `st_uc08_confidence_explanation_separates_positive_and_negative_evidence` | partial | **逐 `joint_candidate`** 的 alternative / reason / validation_result 不在输出面 |
| UC-09 | `st_uc09_batch_submit_ten_assets_yields_ten_run_ids` | pass | —— |

⚠️ **本节与 §7 的 `AC-01~08` 是两个不同集合** ⇒ 两套执行器、两个报告目录
（`reports/st/` 与 `reports/st-uc/`）、两个 KPI（`acceptance_pass_rate` 与
`business_scenario_pass_rate`）⇒ **互不污染**（聚合脚本按「文件名 + 内容」
双重排除自己的聚合产物，重复执行幂等）。

### UC-01-E2E: UC-01 E2E: 静态网格结构分解

**类别**: scenario

**关联 UC**: UC-01

**关联追踪**: UAI-REQ-§11 UC-01, UAI-BD-FLOW-001, UAI-REQ-§10 Journey A

**测试目标**: Artist 提交静态网格, 系统端到端产出 Structural Part Graph。

**前置条件**:
- FIX-001 (人形)
- FIX-002 (四足)

**测试步骤**:
1. uai submit
2. uai result

**期望结果**:
- Structural Part Graph 非空, 含层级
- PartGraph 节点含 triggering_rules 引用
- ProcessingRun.stage_timeline 记录完整

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-FR-DEC-001~004, UAI-FR-GRAM-001~003

**关联 KPI**: Structural Decomposition Accuracy (KPI-01)


---

### UC-02-E2E: UC-02 E2E: 关节假设生成 (主+备选)

**类别**: scenario

**关联 UC**: UC-02

**关联追踪**: UAI-REQ-§11 UC-02, UAI-FR-AI-003

**测试目标**: 基于证据生成多假设 Articulation Hypothesis (主+至少 1 备选)。

**前置条件**:
- FIX-001

**测试步骤**:
1. uai submit + result

**期望结果**:
- hypotheses 列表 ≥ 2 (1 主 + ≥1 备选)
- 每个含 confidence/evidence/alternative

**Mock 策略**: UAI-MOCK-001 (LLM mode=Normal 返回 1 主 + 2 备选)

**覆盖需求**: UAI-FR-AI-003, UAI-FR-AI-004, AC-03

**关联 KPI**: Confidence Calibration (KPI-12)


---

### UC-03-E2E: UC-03 E2E: 物理验证闭环

**类别**: scenario

**关联 UC**: UC-03

**关联追踪**: UAI-REQ-§11 UC-03, UAI-FR-PHY-001~009

**测试目标**: 对 Rig Hypothesis 执行 Motion Probe + 仿真校验, 产出 ValidationReport, 失败驱动重排序。

**前置条件**:
- FIX-001
- Mock Physics 预置 fail 场景

**测试步骤**:
1. uai submit (产生多假设)
2. uai result (含 validation_reports)

**期望结果**:
- 每个假设含 ValidationReport (MVP 三项: Penetration/Stretching/Joint Instability)
- fail 假设 final_confidence 降权 (rank 靠后)

**Mock 策略**: UAI-MOCK-001 (Physics preset: pass/fail)

**覆盖需求**: UAI-FR-PHY-001~009, UAI-FR-PHY-008 (闭环驱动修正)

**关联 KPI**: Physics Stability (KPI-10)


---

### UC-04-E2E: UC-04 E2E: 相似结构检索 (Vector + Graph)

**类别**: scenario

**关联 UC**: UC-04

**关联追踪**: UAI-REQ-§11 UC-04, UAI-FR-VEC-001~004, UAI-FR-GRAPH-001~003

**测试目标**: Vector + Graph 联合检索, 找出相似历史结构。

**前置条件**:
- Mock Vector Store 预置 ≥ 5 候选
- Mock Graph Store 预置 ≥ 3 关系模式

**测试步骤**:
1. uai submit + result

**期望结果**:
- 每个 Part 节点的 similar_patterns 非空 (Top-K)
- Vector 检索在 Graph 之前调用
- 候选含 pattern_ref/vector_similarity/graph_match_score

**Mock 策略**: UAI-MOCK-001 (Vector + Graph)

**覆盖需求**: UAI-FR-VEC-001~004, UAI-FR-GRAPH-001~003

**关联 KPI**: Retrieval Recall (内部)


---

### UC-05-E2E: UC-05 E2E: 人工修正录入 + Experience 回写

**类别**: scenario

**关联 UC**: UC-05

**关联追踪**: UAI-REQ-§11 UC-05, UAI-FR-HIL-001~005

**测试目标**: Artist 修正 AI 判断, 系统记录修正原因与结果。

**前置条件**:
- 已有 run_id

**测试步骤**:
1. uai correct <hypothesis_id> --value {...} --reason 'joint_position_off'
2. 查询 Experience Graph 验证记录

**期望结果**:
- CorrectionRecord 写入 ExperienceGraph
- reason_tags=['joint_position_off'] 记录
- physics_score_at_correction 关联

**Mock 策略**: UAI-MOCK-001 (ExperienceGraphStore in-memory)

**覆盖需求**: UAI-FR-HIL-001, 002, 003, 004

**关联 KPI**: Human Correction Time (KPI-13)


---

### UC-06-E2E: UC-06 E2E: 经验回写与 Pattern Mining

**类别**: scenario

**关联 UC**: UC-06

**关联追踪**: UAI-REQ-§11 UC-06, UAI-FR-LEARN-001~003

**测试目标**: 成功/失败案例沉淀为 Pattern/Rule。

**前置条件**:
- Experience Graph ≥ 20 条相似 CorrectionRecord
- Worker 后台运行

**测试步骤**:
1. 触发 Worker 一次扫描
2. 查询 Pattern Graph 新增

**期望结果**:
- 新 Pattern 生成 (support_count ≥ MIN_SUPPORT)
- pattern_version 递增
- 失败案例参与挖掘 (counterexample 关联)

**Mock 策略**: UAI-MOCK-001 (in-memory ExperienceGraph + PatternGraph)

**覆盖需求**: UAI-FR-LEARN-001~003, UAI-FR-GRAPH-003

**关联 KPI**: Pattern 命中率 (内部)


---

### UC-07-E2E: UC-07 E2E: 运动证据驱动结构发现 (V1+)

**类别**: scenario-v1+

**关联 UC**: UC-07

**关联追踪**: UAI-REQ-§11 UC-07, UAI-REQ-§10 Journey B, UAI-REQ-附录A.1

**测试目标**: 基于视频/序列证据推导结构与关节。

**前置条件**:
- fixture: video/v1/walking_figure.mp4
- VideoAdapter 启用

**测试步骤**:
1. uai submit walking_figure.mp4 --type video
2. uai result

**期望结果**:
- Motion Evidence 抽取成功
- 含 motion 的假设置信度显著高于无 motion (Journey B 核心)

**Mock 策略**: UAI-MOCK-001 (V1+ Video Adapter)

**覆盖需求**: UAI-REQ-Journey B, UAI-REQ-附录A.1 (V1+)

**关联 KPI**: Joint Discovery Accuracy (KPI-02, motion-enhanced)


---

### UC-08-E2E: UC-08 E2E: 置信度与解释查询

**类别**: scenario

**关联 UC**: UC-08

**关联追踪**: UAI-REQ-§11 UC-08, UAI-FR-CONF-001~003

**测试目标**: Artist 查询某关节判断的证据、置信度、备选假设。

**前置条件**:
- 已有 run_id

**测试步骤**:
1. uai result <run_id>

**期望结果**:
- 每个 joint_candidate 含 confidence/evidence/alternative/reason/validation_result
- 正负证据分别列出 (UAI-FR-CONF-002)

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-FR-CONF-001~003

**关联 KPI**: Confidence Calibration (KPI-12)


---

### UC-09-E2E: UC-09 E2E: 批量资产处理 (≥ 10)

**类别**: scenario

**关联 UC**: UC-09

**关联追踪**: UAI-REQ-§11 UC-09, UAI-NFR-PERF-002

**测试目标**: Pipeline 工程师批量提交资产, 异步获取结构与 Rig 结果。

**前置条件**:
- ≥ 10 个 .obj fixture
- uai batch-submit 可用

**测试步骤**:
1. uai batch-submit <dir>
2. uai status <run_id> 轮询

**期望结果**:
- 10 个 run_id 返回
- 总耗时 < 30 min (PoC, Mock Provider)
- 无资产丢失, 无 OOM

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-NFR-PERF-002, UAI-UT-CASE-124

**关联 KPI**: Throughput (assets/sec)


---
