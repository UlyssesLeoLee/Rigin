# §8. 非功能要件测试

> 📄 **来源**: `UAI-ST-001 §8` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [07-acceptance](07-acceptance.md) | ➡️ 下一节: [09-degraded-paths](09-degraded-paths.md)

---


本节覆盖性能、安全、兼容性、可用性四类非功能要件, 全部对应 UAI-NFR-* 需求。

### 8.1 性能测试

性能基线由 PoC 阶段建立, V1+ 持续回归。

### PERF-01: 性能: 单资产 E2E 延迟 (含 Mock 物理)

**类别**: performance

**关联 UC**: —

**关联追踪**: UAI-NFR-PERF-001, UAI-REQ-OI-01

**测试目标**: 单资产 (FIX-001) 端到端延迟 P95 < 60s (PoC, Mock 物理)。

**前置条件**:
- FIX-001
- Mock 全开

**测试步骤**:
1. uai submit + uai result × 30 次
2. 记录每次 end_at - start_at

**期望结果**:
- P50, P95, P99 记录; P95 < 60s (PoC 目标)

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-NFR-PERF-001

**关联 KPI**: End-to-end Latency

### PERF-02: 性能: 批量 (50 资产) 吞吐

**类别**: performance

**关联 UC**: UC-09

**关联追踪**: UAI-NFR-PERF-002, UAI-REQ-OI-01

**测试目标**: 批量 50 资产总耗时 < 30 min, 内存峰值 < 阈值。

**前置条件**:
- 50 个 .obj fixture (size 中等)

**测试步骤**:
1. uai batch-submit <dir> × 3 次
2. 记录 throughput (assets/sec)

**期望结果**:
- throughput 记录; 内存峰值 < 阈值 (由 PoC 实测)

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-NFR-PERF-002

**关联 KPI**: Throughput, Memory Peak

### PERF-03: 性能: 大网格 (1M 顶点) 处理能力

**类别**: performance

**关联 UC**: —

**关联追踪**: UAI-NFR-PERF-001

**测试目标**: 处理 1M 顶点的大网格, 不崩溃, 内存峰值可控。

**前置条件**:
- 合成 1M 顶点 fixture

**测试步骤**:
1. uai submit large_mesh.obj
2. 监控内存

**期望结果**:
- 不崩溃; 内存峰值 < 16 GB (建议阈值, PoC 实测调整)
- 可产出结果 (PartGraph + 至少 1 假设)

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-NFR-PERF-001

**关联 KPI**: Large Mesh Throughput

### PERF-04: 性能: 24h Soak 稳定性

**类别**: performance

**关联 UC**: —

**关联追踪**: UAI-NFR-PERF-005 (Rust 性能特性), 稳定性

**测试目标**: 24h 持续低负载运行, 内存无泄漏, 处理耗时稳定。

**前置条件**:
- 持续 fixture 集; 监控工具 (heaptrack/valgrind)

**测试步骤**:
1. 24h 持续跑小批量处理
2. 采样内存 + 耗时

**期望结果**:
- 无内存泄漏 (heap profile)
- P99 延迟无显著劣化 (漂移 < 10%)
- 无挂起/死锁

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-NFR-PERF-005 (稳定性)

**关联 KPI**: Memory Stability Index

### PERF-05: 性能: 并行几何/拓扑处理加速比

**类别**: performance

**关联 UC**: —

**关联追踪**: UAI-NFR-PERF-003, UAI-DD-NFR-001

**测试目标**: 并行模式相对串行有显著加速, 加速比符合预期 (≥ 4x on 8 cores)。

**前置条件**:
- 大 fixture
- 硬件: 8+ cores

**测试步骤**:
1. 对比并行 vs 串行 extract_geometry 时间

**期望结果**:
- 加速比 ≥ 4x (8 cores)
- 结果一致 (无并行副作用)

**Mock 策略**: 无

**覆盖需求**: UAI-NFR-PERF-003

**关联 KPI**: Parallel Speedup


### 8.2 安全测试

覆盖 UAI-NFR-SEC-001~003 + V1+ 网络层安全。

### SEC-01: 安全: 输入校验 (畸形资产不崩溃)

**类别**: security

**关联 UC**: —

**关联追踪**: UAI-NFR-SEC-001, UAI-ERR-001

**测试目标**: 对畸形/恶意构造的资产, 系统不 panic, 返回结构化错误。

**前置条件**:
- 10+ 个畸形 fixture: 空文件 / 非 mesh / 巨大坐标 / 非 ASCII 路径 / 路径穿越

**测试步骤**:
1. uai submit × 10

**期望结果**:
- 全部返回结构化错误 (IngestError 等)
- 无 panic, 无 stack trace 暴露给用户
- 无文件读取越界 (路径穿越拦截)

**Mock 策略**: 无

**覆盖需求**: UAI-NFR-SEC-001, UAI-ERR-001

**关联 KPI**: — (健壮性)

### SEC-02: 安全: 凭据隔离 (LLM/云服务 key 不进日志/响应)

**类别**: security

**关联 UC**: —

**关联追踪**: UAI-NFR-SEC-002, UAI-DD-NFR-004

**测试目标**: LLM/云服务调用凭据不进入日志、ProcessingRun、Response 任何字段。

**前置条件**:
- config 含 OPENAI_API_KEY 等

**测试步骤**:
1. 跑一次完整链路, 抓取所有日志/Response/Evidence
2. grep API_KEY 检查

**期望结果**:
- 日志中无 OPENAI_API_KEY=... 等明文
- Response JSON 中无凭据字段
- Evidence/ProcessingRun 结构无凭据字段

**Mock 策略**: 无 (真实密钥)

**覆盖需求**: UAI-NFR-SEC-002, UAI-DD-NFR-004

**关联 KPI**: — (合规)

### SEC-03: 安全: 本地数据默认不外传 (UAI-NFR-SEC-003)

**类别**: security

**关联 UC**: —

**关联追踪**: UAI-NFR-SEC-003

**测试目标**: Local-first 模式下, 资产几何数据默认不离开本机, 除非显式配置。

**前置条件**:
- Mock 网络监控 (egress detection)
- 默认配置 (无云端 Provider)

**测试步骤**:
1. uai submit × 5
2. 监控网络出口

**期望结果**:
- 无出网请求 (除本地)
- 若需 LLM 走云端, 须显式 --enable-cloud-llm flag

**Mock 策略**: 无

**覆盖需求**: UAI-NFR-SEC-003

**关联 KPI**: — (隐私)

### SEC-04: 安全: HTTP API 认证 (V1+)

**类别**: security-v1+

**关联 UC**: — (V1+)

**关联追踪**: UAI-NFR-SEC-002, UAI-API-001~005 (网络化)

**测试目标**: HTTP API 须认证, 无 token 拒绝, 过期 token 拒绝。

**前置条件**:
- HTTP server 启动 (V1+)

**测试步骤**:
1. 无 token: GET /v1/runs/1
2. 过期 token: GET /v1/runs/1
3. 有效 token: GET /v1/runs/1

**期望结果**:
- 无: 401
- 过期: 401
- 有效: 200

**Mock 策略**: Mock Auth provider

**覆盖需求**: UAI-NFR-SEC-002, UAI-UT-CASE-164

**关联 KPI**: — (安全)

### SEC-05: 安全: 限流 (Rate Limiting) (V1+)

**类别**: security-v1+

**关联 UC**: — (V1+)

**关联追踪**: UAI-NFR-SEC-002

**测试目标**: HTTP API 限流生效, 持续高频请求返回 429。

**前置条件**:
- HTTP server 启动
- rate_limit=100 req/s

**测试步骤**:
1. 200 个 GET /v1/runs/1 在 1s 内

**期望结果**:
- 前 ~100 个 200, 之后 429

**Mock 策略**: 无

**覆盖需求**: UAI-NFR-SEC-002, UAI-UT-CASE-165

**关联 KPI**: — (安全)


### 8.3 兼容性测试

覆盖输入类型矩阵、输出原语矩阵、DCC 软件矩阵 (V1+)。

### COMPAT-01: 兼容性: 输入类型矩阵 (Static Mesh 主, V1+ 扩展)

**类别**: compatibility

**关联 UC**: —

**关联追踪**: UAI-REQ-附录A.1

**测试目标**: 对每种支持输入类型, 端到端可跑通。

**前置条件**:
- 各类型 fixture: Static Mesh (MVP), Point Cloud / Mesh Sequence (V1), Video (V1+), 3DGS (Research)

**测试步骤**:
1. uai submit × N (每种类型)

**期望结果**:
- Static Mesh: 100% 跑通
- Point Cloud / Mesh Sequence: ≥ 80% 跑通 (V1)
- Video / 3DGS: 至少能解析 (V1+/Research)

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-REQ-附录A.1

**关联 KPI**: Input Type Coverage

### COMPAT-02: 兼容性: 输出原语矩阵 (Rigid MVP, Soft V1+)

**类别**: compatibility

**关联 UC**: —

**关联追踪**: UAI-REQ-附录A.2, UAI-FR-RIG-001

**测试目标**: 对每种支持的输出原语, 端到端可产出。

**前置条件**:
- 各类原语 DSL fixture: Bone/Rigid/Hinge/Ball (MVP), Muscle/Tendon/Cable/Soft (V1+), Retarget (V1+ Research)

**测试步骤**:
1. uai submit + export × N

**期望结果**:
- MVP 原语 100% 产出
- V1+ 原语: Universal Rig Graph 含该原语节点; 导出可被 DCC 读取 (Mock DCC session 验证)

**Mock 策略**: UAI-MOCK-001

**覆盖需求**: UAI-REQ-附录A.2, UAI-FR-RIG-001

**关联 KPI**: Output Primitive Coverage

### COMPAT-03: 兼容性: DCC 软件矩阵 (V1+)

**类别**: compatibility-v1+

**关联 UC**: — (V1+)

**关联追踪**: UAI-DD-DCC-001, UAI-API-005

**测试目标**: 对每个目标 DCC 软件, 至少 1 个 happy path 通过。

**前置条件**:
- Mock DCC sessions: Maya, Blender, Houdini, C4D, Unreal, 3ds Max, Legacy (RPA only)

**测试步骤**:
1. uai export --via-dcc <DCC> × N

**期望结果**:
- 每个 DCC 至少 1 happy path 通过
- 无 Native 绑定的 DCC 自动回退 RPA (若有 profile)
- 无 Native 无 RPA 的 DCC 返回 Unsupported

**Mock 策略**: UAI-MOCK-001 (DCC Native/RPA Mock)

**覆盖需求**: UAI-DD-DCC-002, UAI-DD-DCC-003

**关联 KPI**: DCC Coverage (内部)


### 8.4 可用性与可观测性测试

覆盖 UAI-NFR-OBS-001~003 + UX 体验。

### UX-01: 可用性: 错误信息友好性 (无 stack trace 暴露)

**类别**: usability

**关联 UC**: —

**关联追踪**: UAI-NFR-OBS-001, UAI-ERR-003

**测试目标**: CLI 错误信息对艺术家友好, 含问题类别 + 修复建议。

**前置条件**:
- 10 个常见错误场景

**测试步骤**:
1. 触发各错误
2. 捕获 stderr + 退出码

**期望结果**:
- 无 panic / stack trace
- 错误信息含 what (问题) + why (原因) + how (建议)
- 退出码: 0 成功, 1 输入错误, 2 内部错误, 3 验证失败 (建议)

**Mock 策略**: 无

**覆盖需求**: UAI-NFR-OBS-001, UAI-ERR-003, UAI-UT-CASE-129

**关联 KPI**: — (UX)

### UX-02: 可观测性: stage_timeline 完整性

**类别**: observability

**关联 UC**: —

**关联追踪**: UAI-NFR-OBS-002, UAI-DD-NFR-003

**测试目标**: ProcessingRun.stage_timeline 完整记录实际参与的所有阶段, 满足 UAI-NFR-OBS-002 可追溯性。

**前置条件**:
- 任意 run

**测试步骤**:
1. 检查 stage_timeline 字段

**期望结果**:
- stage_timeline 阶段 1-10 中实际参与的阶段均有记录
- 每阶段含 start_at, end_at, status, warnings[]
- 降级模式时 degraded_mode_flags 准确

**Mock 策略**: 无

**覆盖需求**: UAI-NFR-OBS-002, UAI-DD-NFR-003, PoC-EXIT-006

**关联 KPI**: Trace Completeness

### UX-03: 可观测性: 日志结构化 (JSON 格式)

**类别**: observability

**关联 UC**: —

**关联追踪**: UAI-NFR-OBS-001, UAI-DD-OPS-001

**测试目标**: 关键处理阶段输出结构化日志, 可关联到具体资产/假设 ID。

**前置条件**:
- 运行 uai submit

**测试步骤**:
1. 检查 stdout/stderr 日志格式

**期望结果**:
- 日志为 JSON 格式 (key-value)
- 含 run_id, asset_id, hypothesis_id 字段
- 可被 ELK / Loki 解析

**Mock 策略**: 无

**覆盖需求**: UAI-NFR-OBS-001

**关联 KPI**: Log Parsability

### UX-04: 可用性: CLI 帮助文本完整

**类别**: usability

**关联 UC**: —

**关联追踪**: UAI-API-004 (CLI)

**测试目标**: CLI --help 输出完整, 含所有子命令与示例。

**前置条件**:
- uai --help

**测试步骤**:
1. uai --help; uai submit --help; 等

**期望结果**:
- 每个子命令 --help 含 usage, args, options, examples
- 全局 --version 输出版本

**Mock 策略**: 无

**覆盖需求**: UAI-API-004

**关联 KPI**: — (DX)


---
