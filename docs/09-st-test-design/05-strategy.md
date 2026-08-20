# §5. 测试策略

> 📄 **来源**: `UAI-ST-001 §5` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [04-preconditions-constraints](04-preconditions-constraints.md) | ➡️ 下一节: [06-business-scenarios](06-business-scenarios.md)

---


### 2.1 总体测试方法

以业务场景和验收标准为核心, 端到端执行 CLI/API 完整链路。在 PoC 阶段, 外部 Provider (LLM/Physics/Vector/Graph) 使用 UAI-MOCK-001 提供的 Mock + ScenarioRunner, 但 Mock 行为必须覆盖正常/失败/边界三种模式, 以验证降级路径。V1+ 阶段逐步替换为真实 Provider, 验证 UAI-NFR-EXT-001 (Backend 可替换) 架构约束。

### 2.2 测试技术与适用场景

| 技术 | 适用场景 |
|---|---|
| **场景测试 (Scenario)** | 按业务场景 (Use Case UC-01~UC-09) 端到端验证; 场景来自 UAI-REQ-001 §10 User Journey 与 §11 Use Case |
| **验收测试 (Acceptance)** | AC-01~08 每条对应至少 1 个 ST 用例, 覆盖 UAI-REQ-001 §37 |
| **KPI 度量** | KPI-01~13 (Structural Decomposition Accuracy 等) 通过 ST 跑分建立基线 |
| **降级路径 E2E** | Mock LLM/Physics 注入失败, 验证降级 + degraded_mode_flags + 不虚报置信度 |
| **性能基准** | Criterion/Hyperfine 跑延迟/吞吐; SLA 阈值由 PoC 实测建立 |
| **安全扫描** | OWASP Top 10 基础扫描, 凭据隔离, 输入注入 |
| **兼容性矩阵** | 输入类型 × 输出原语 × DCC 软件 三维矩阵 |
| **故障注入 (Chaos)** | 随机 Provider 故障注入, 验证系统韧性 |
| **回归 (Regression)** | 每发布版本跑全部 ST; 失败阻塞 release |

### 2.3 Mock 策略

| 维度 | 方针 |
|---|---|
| **philosophy** | PoC 阶段使用 UAI-MOCK-001 完整 Mock 项目; V1+ 逐步替换真实 Provider, 保持调用方代码不变 (UAI-NFR-EXT-001)。 |
| **poc_phase** | 全 Mock: LLM/Physics/Vector/Graph/DCC 全部使用 UAI-MOCK-001 的 Mock 实现; 真实产品行为通过 Mock 行为预置验证 |
| **v1_phase** | 按替换顺序: Vector/Graph → LLM → Physics → DCC (低风险到高风险), 每次替换验证架构不变性 |
| **fixture** | 除 UAI-MOCK-001 FIX-001~005, 系统测试额外准备: 批量 fixture 集 (50+ 资产), 极端规模 fixture, 已知基线结果 |
| **scenario_runner** | 复用 UAI-MOCK-001 Part C.4 ScenarioRunner; 扩展支持 ST 多场景编排与断言聚合 |

### 2.4 覆盖目标

| 指标 | 目标值 |
|---|---|
| **scenario_coverage** | UC-01~UC-09 全部覆盖; User Journey A/B 端到端 |
| **acceptance_coverage** | AC-01~AC-08 100% 覆盖 (UAI-REQ-001 §37) |
| **kpi_coverage** | KPI-01~13 在 PoC 阶段至少建立基线 (量化值可后置) |
| **degraded_path_e2e** | LlmDegraded/PhysicsSkipped/DccRpaFallbackUsed 各至少 2 个 E2E 场景 |
| **compatibility_matrix** | 输入类型 × 输出原语覆盖 ≥ 80% |
| **performance_sla** | 主链路 E2E < 60s (PoC, 含 Mock 物理); 批量 100 资产 < 30 min |

### 2.5 命名约定

测试函数命名: `st_<scenario>_<variant>_<expected>`, 例如 `st_submit_known_humanoid_outputs_non_empty_skeleton`

### 2.6 测试隔离

每个 ST 用例初始化独立 test env (in-memory store, fresh fixture); 不跨用例共享真实文件/DB 状态

### 2.7 执行模式

PoC 阶段 fast/full/nightly 三档; V1+ 阶段加 stress/soak (持续 24h) 用于稳定性验证


---
