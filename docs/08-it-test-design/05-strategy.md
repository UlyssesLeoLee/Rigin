# §5. 测试策略 (结合)

> 📄 **来源**: `UAI-IT-001 §5` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [04-preconditions-constraints](04-preconditions-constraints.md) | ➡️ 下一节: [06-integration-targets](06-integration-targets.md)

---


### 2.1 总体测试方法

以集成点 (Integration Point) 为单位组织, 每个集成点定义测试目标、数据契约、Mock 策略、用例清单。Mock 仅用于跨集成点边界的外部 Provider 与基础设施（DB/文件系统/网络），模块间调用为真实集成。

### 2.2 测试技术与适用场景

| 技术 | 适用场景 |
|---|---|
| **接口契约测试 (Contract)** | 对模块间数据契约（GeometryEvidence/RigHypothesis/ValidationReport 等）做 schema 验证, 确认上下游对字段语义理解一致 |
| **数据流追踪 (Data Flow)** | 对跨模块传递的关键对象, 在源/中/汇三处断言 schema_version/字段非空/引用有效 |
| **集成覆盖率 (Integration Coverage)** | 对每个集成点构造"调用对"覆盖率指标: 调用次数 / 错误传播路径数 / 降级路径命中数 |
| **降级路径传播 (Degraded Path)** | LlmDegraded/PhysicsSkipped 等降级标志在下游模块须被正确识别, 不虚报高置信度 |
| **Provider 切换集成 (Provider Swap)** | 同集成点切换 Mock/Real Provider, 调用方代码无修改 |
| **状态机跨模块 (Cross-Module State)** | ProcessingRun 状态机在多模块串联下的状态转移正确性 |
| **错误传播 (Error Propagation)** | 模块内错误须被下游正确接收并转化为合适的错误码 (UAI-ERRC-*) 与 ProcessingRun.degraded_mode_flags |
| **一致性 (Consistency)** | 相同输入在端到端集成下产出与单模块单元测试组合一致的最终结果 |

### 2.3 Mock 策略

| 维度 | 方针 |
|---|---|
| **philosophy** | 集成测试的核心是验证"模块协作", 因此 Mock 仅出现在集成点的外部边界; 模块间调用必须真实运行。 |
| **mock_layer** | Provider 层 (LLM/Physics/Vector/Graph/DCC) — 见 UAI-MOCK-001 |
| **mock_layer** | 基础设施层 (File System / Clock / Random) — 使用 in-memory / injected 实现 |
| **mock_layer** | 外部服务 (HTTP/gRPC) — 使用 wiremock 或 in-process server |
| **fixture** | 复用 UAI-MOCK-001 Part B.4 测试资产 (FIX-001~005); 集成测试额外准备"集成链路 fixture"(完整几何+拓扑证据上下文) |
| **determinism** | 时间、随机数、并发调度通过注入控制; LLM 输出预置 (UAI-MOCK-001 Part C.1 三模式) |
| **isolation** | 每个集成测试用例使用独立 fixture 实例, 避免跨用例污染 (e.g. 经验图/Pattern 图的读写) |

### 2.4 覆盖目标

| 指标 | 目标值 |
|---|---|
| **interface_coverage** | 每个模块间接口契约 (UAI-DD-IF-001~005, UAI-DD-REL-001~006) 100% 覆盖 |
| **data_flow_coverage** | 每个跨模块数据结构在至少 2 个集成点被验证 |
| **degraded_path_coverage** | 每个降级路径 (LlmDegraded/PhysicsSkipped/DccRpaFallbackUsed) 在 2 个以上集成点被验证 |
| **integration_call_coverage** | 相邻模块对的真实调用 100% 覆盖 (不允许空跑/跳过) |
| **performance_integration** | 主链路 (submit → result) 集成测试单次 < 5s (PoC); 端到端场景 < 60s (含 mock 物理仿真) |

### 2.5 命名约定

测试函数命名: `it_<from_module>_to_<to_module>_<scenario>_<expected>`, 例如 `it_ingest_to_geometry_clean_mesh_extracts_curvature_in_range`

### 2.6 测试隔离

每个集成测试用例初始化独立 in-memory store (Instance/Experience/Pattern Graph), 测试结束后清理; 跨测试不允许共享真实文件系统状态

### 2.7 异步处理

使用 #[tokio::test]; 跨模块异步调用通过 tokio::join! 或顺序 await 显式编排, 验证执行顺序


---
