# §10. 测试环境

> 📄 **来源**: `UAI-ST-001 §10` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [09-degraded-paths](09-degraded-paths.md) | ➡️ 下一节: [11-data](11-data.md)

---


### 10.1 与 UT/IT 的分工

| 维度 | 单元测试 (UAI-UT-001) | 集成测试 (UAI-IT-001) | 系统测试 (本文档) |
|---|---|---|---|
| 测试对象 | 模块内部函数 | 模块间接口 + 数据流 | 端到端业务场景 + 验收 + 非功能 |
| Mock 范围 | 外部 Provider + 跨模块 | 仅外部 Provider | PoC 全 Mock, V1+ 逐步真实 |
| 执行入口 | 进程内 #[test] | 进程内 #[test] | CLI 子进程 / HTTP server |
| 失败定位 | 函数级 | 模块/接口级 | 场景/链路级 |
| 数量 | 170 条 | 92 条 | 38 场景 (含多 Step) |
| 执行时间 | < 5 min | < 30 min | 小时级 (含 E2E 链路) |

### 10.2 测试设施

### 测试设施架构

建立 `tests/system/` 目录, 与单元/集成测试隔离; ST 入口通过 cargo test --test system 或独立二进制 (e.g. st-runner binary) 触发

### 各组件

| 设施 | 描述 |
|---|---|
| **cli_subprocess_runner** | 真实启动 uai-cli 子进程 (而非进程内调用), 验证 CLI 入口的完整行为, 包括退出码、stdout/stderr、文件输出 |
| **http_test_client** | V1+ 阶段对 HTTP API 用 axum::TestServer 或 reqwest test client 启动真实 server 并测试 |
| **fixture_catalog** | tests/fixtures/ 扩展: batch/ 目录 (50+ 资产), extreme/ 目录 (极端规模), baseline/ 目录 (已知基线结果) |
| **scenario_orchestrator** | 在 UAI-MOCK-001 ScenarioRunner 基础上扩展 ST 编排: 多场景顺序执行, 断言聚合, 报告生成 |
| **mock_provider_lifecycle** | Mock Provider 在 ST 启动/停止生命周期管理; 启动时检查状态, 失败注入通过 Mock 配置控制 |
| **performance_profiler** | Criterion 自定义 benchmark; tokio-console 集成; flamegraph 可选 |
| **result_diff_tool** | 对黄金主测试, insta 或类似 snapshot; 跨平台浮点用 deterministic mode |
| **regression_baseline** | PoC 实测建立基线 (latency P50/P95, throughput, memory peak); 后续版本与基线对比 |


---
