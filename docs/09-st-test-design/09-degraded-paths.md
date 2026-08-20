# §9. 降级路径 E2E

> 📄 **来源**: `UAI-ST-001 §9` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [08-non-functional](08-non-functional.md) | ➡️ 下一节: [10-environment](10-environment.md)

---


降级路径是 R-01/R-07 风险的核心验证。本节针对 LLM/Physics/Retrieval/DCC 的不可用场景, 验证系统韧性。

### DEG-LLM: 降级 E2E: LLM 不可用, 规则驱动假设

**类别**: degraded

**关联 UC**: UC-02 (降级路径)

**关联追踪**: UAI-BD-RISK-001, UAI-DD-SEQ-§5.2, PoC-EXIT-003

**测试目标**: LLM 超时/失败, 系统降级至 GrammarRuleEngine 规则驱动假设, 不崩溃, 不虚报置信度。

**前置条件**:
- Mock LLM 配置 timeout=true (UAI-MOCK-001 Part C.1 mode=Timeout)
- FIX-001

**测试步骤**:
1. uai submit
2. uai result

**期望结果**:
- Run 不挂起/不崩溃
- degraded_mode_flags 含 LlmDegraded
- 仍产出 hypotheses (基于规则驱动, 主+备选)
- Confidence 合理降权 (LlmDegraded 0.5x)

**Mock 策略**: UAI-MOCK-001 (LLM mode=Timeout)

**覆盖需求**: UAI-BD-RISK-001, UAI-ERR-002, UAI-DD-SEQ-§5.2, PoC-EXIT-003

**关联 KPI**: Degraded Mode Hit Rate, LLM Self-Conf Calibration (空时降权)

### DEG-PHY: 降级 E2E: Physics 不可用, validation_skipped

**类别**: degraded

**关联 UC**: UC-03 (降级路径)

**关联追踪**: UAI-BD-RISK-005, UAI-DD-SEQ-§5.2, PoC-EXIT-004

**测试目标**: Physics 引擎不可用, 系统标记 validation_skipped=true, Confidence 降权, 不虚报。

**前置条件**:
- Mock Physics 配置 unavailable
- FIX-001

**测试步骤**:
1. uai submit
2. uai result

**期望结果**:
- validation_reports[].validation_skipped=true
- overall_pass=null (非 false)
- degraded_mode_flags 含 PhysicsSkipped
- Confidence 降权 (PhysicsSkipped 0.5x)

**Mock 策略**: UAI-MOCK-001 (Physics unavailable)

**覆盖需求**: UAI-BD-RISK-005, UAI-ERR-002, UAI-DD-SEQ-§5.2, PoC-EXIT-004

**关联 KPI**: Degraded Mode Hit Rate

### DEG-RETRIEVAL: 降级 E2E: Vector/Graph Store 不可用, LLM 仍可基于规则生成

**类别**: degraded

**关联 UC**: UC-04 (降级路径)

**关联追踪**: UAI-NFR-EXT-001, UAI-DD-SEQ-§5.2

**测试目标**: Vector/Graph 不可用, 系统降级至无相似案例的 LLM 假设生成。

**前置条件**:
- Mock Vector + Graph Store unavailable
- FIX-001

**测试步骤**:
1. uai submit
2. uai result

**期望结果**:
- similar_patterns 为空 (或部分空)
- degraded_mode_flags 含 RetrievalSkipped 或 GraphMatchSkipped
- 链路继续, LLM 假设仍产出

**Mock 策略**: UAI-MOCK-001 (Vector+Graph unavailable)

**覆盖需求**: UAI-NFR-EXT-001, UAI-ERR-002

**关联 KPI**: — (韧性)

### DEG-DCC-RPA: 降级 E2E: DCC Native 缺失, RPA 兜底 (V1+)

**类别**: degraded-v1+

**关联 UC**: — (V1+)

**关联追踪**: UAI-DD-DCC-000, UAI-DD-DCC-002, UAI-DD-§11.5.5

**测试目标**: 目标 DCC 无 Native 绑定, 系统回退到 RPA 通道并标记降级。

**前置条件**:
- 目标 DCC=Legacy (无 Native, 有 RPA profile)
- RPA 通道显式启用

**测试步骤**:
1. uai export --via-dcc Legacy

**期望结果**:
- Native 不可用 → 自动选 RPA channel
- degraded_mode_flags 含 DccRpaFallbackUsed
- 操作执行成功 (StateVerifier 验证)

**Mock 策略**: UAI-MOCK-001 (DCC Native unavailable, RPA available)

**覆盖需求**: UAI-DD-DCC-000, UAI-DD-DCC-002

**关联 KPI**: DCC 兼容性 (内部)

### DEG-RPA-DISABLED: 降级 E2E: DCC RPA 默认禁用, 显式启用后生效 (V1+)

**类别**: degraded-v1+

**关联 UC**: — (V1+)

**关联追踪**: UAI-DD-DCC-004, UAI-§11.5.5

**测试目标**: RPA 通道未显式启用时, 不应被激活; 显式启用后才生效 (避免静默操控 UI)。

**前置条件**:
- RPA 未在 config 启用
- 目标 DCC=Legacy

**测试步骤**:
1. uai export --via-dcc Legacy (无 enable flag)
2. uai export --via-dcc Legacy --enable-rpa

**期望结果**:
- 第一次: Unsupported(reason: rpa_disabled)
- 第二次: 成功, degraded_mode_flags 含 DccRpaFallbackUsed

**Mock 策略**: 无

**覆盖需求**: UAI-DD-DCC-004 (默认禁用)

**关联 KPI**: — (安全)


---
