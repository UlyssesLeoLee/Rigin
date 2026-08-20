# Part C. 详细设计（对应 UAI-DD-001 层级）

> 📄 **来源**: `UAI-MOCK-001 Part C` ([返回原文](../06-mock-testing/UAI-Mock-Test-Project-Design.md))  
> 📑 **所属文档**: UAI Mock 测试项目设计书  
> ⬅️ 上一节: [part-b-basic-design](part-b-basic-design.md) | ➡️ 下一节: [zz-self-review](zz-self-review.md)

---


## C.1 MockLlmProvider 内部设计

字段级配置：

| 字段 | 类型 | 说明 |
|---|---|---|
| scenario_id | String | 测试场景标识，用于查表 |
| mode | Enum{Normal, Timeout, UnparsableDsl} | 响应模式 |
| preset_hypotheses | List<DslCandidate> \| null | `mode=Normal` 时的预置 DSL 候选（含主假设与备选假设，落实 UAI-FR-AI-003） |
| preset_self_confidence | Float32 \| null | 预置的 LLM 自报置信度 |

处理契约：
```
invoke(evidence_summary, timeout_ms) -> Result<List<DslCandidate>, LlmError>
  按 scenario_id 查表：
    mode=Normal        → 立即返回 preset_hypotheses
    mode=Timeout        → 阻塞至 timeout_ms 后返回 LlmError::Timeout
    mode=UnparsableDsl  → 返回语法非法的 DSL 文本，交由 DslValidator 触发解析失败
```

## C.2 MockPhysicsProvider 内部设计

字段级配置：

| 字段 | 类型 | 说明 |
|---|---|---|
| scenario_id | String | — |
| preset_penetration | Bool | — |
| preset_stretching_score | Float32 | — |
| preset_joint_instability_score | Float32 | — |
| preset_overall_pass | Bool | — |

处理契约：
```
simulate(rig_hypothesis, motion_probes, timeout_ms) -> Result<ValidationMetrics, PhysicsError>
  按 scenario_id 查表，直接返回预置 ValidationMetrics，不执行真实仿真
```

## C.3 MockVectorStore / MockGraphStore 内部设计

```
query(vector, top_k) -> List<{ref, score}>
  返回按 scenario_id 预置的固定候选列表（长度可小于 top_k，用于验证候选不足时的下游处理）

match_pattern(query_subgraph) -> List<{matched_subgraph_ref, score}>
  返回预置匹配结果
```

## C.4 ScenarioRunner 处理时序

```
for each scenario in scenarios/:
    load fixture (Part B.4) + mock provider 配置 (C.1~C.3)
    调用 CLI 最小子集：submit(fixture) → status(run_id) 轮询至终态 → result(run_id)
    对照 §A.4 / PoC 计划书 §5 退出准则执行断言：
        - EXIT-001: result 非空且 run 状态非 Failed
        - EXIT-002: FIX-004 的 final_confidence 显著低于 FIX-005 同类关节候选
        - EXIT-003: mode=Timeout 场景下 degraded_mode_flags 含 LlmDegraded
        - EXIT-004: preset_overall_pass=false 场景下对应假设 rank 靠后
        - EXIT-005: mode=UnparsableDsl 场景下返回 CompileError，不产出部分 Rig
        - EXIT-006: stage_timeline 覆盖全部实际执行阶段
    记录断言结果 → 测试报告
```

## C.5 错误码与断言失败的区分

Mock 测试项目自身的断言失败（测试不通过）须与 UAI 核心的运行时错误码（`UAI-ERRC-*`，详细设计书 §9）在报告中分层展示：断言失败属于"测试项目层"，`UAI-ERRC-*` 属于"被测系统层"——一个场景可能是"系统正确返回了预期的 `UAI-ERRC-2002`（DSL 编译失败），因此测试断言通过"，避免二者混淆。

---
