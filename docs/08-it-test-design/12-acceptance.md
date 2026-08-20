# §12. 完了基准 (Acceptance Criteria)

> 📄 **来源**: `UAI-IT-001 §12` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [11-error-propagation](11-error-propagation.md) | ➡️ 下一节: [13-cicd](13-cicd.md)

---


### 7.1 CI 必过门禁

- 编译通过 (cargo build --tests --all-features)
- 静态分析 (cargo clippy --tests -- -D warnings)
- 集成测试 fast mode (cargo test --test integration --features=test-fast)
- 接口契约 100% 通过 (每个 UAI-DD-IF-* 与 UAI-DD-REL-* 至少 1 个集成用例覆盖)
- 降级路径用例全部通过 (LlmDegraded/PhysicsSkipped/DccRpaFallbackUsed)

### 7.2 CI Nightly

- full 集成测试 (含 V1+ 集成)
- 跨模块数据流快照测试 (data structure 字段级稳定)
- Provider 切换回归 (Mock↔Real 行为等价性)

### 7.3 发布前门禁

- 集成覆盖率审计 (集成点 100% 覆盖, 无 un-traced 集成点)
- Mock 切换 Real Provider dry-run (架构验证 UAI-POC-EXIT-008)
- ProcessingRun 状态机跨模块转移审计

### 7.4 度量采集

| 指标 | 用途 |
|---|---|
| `integration_coverage (集成点 100% 检查)` | 持续观察 |
| `data_structure_field_coverage (跨模块对象字段在源/中/汇 100% 覆盖)` | 持续观察 |
| `degraded_path_hit_count (降级路径实际命中数)` | 持续观察 |
| `provider_swap_success_rate (Mock↔Real 切换成功率)` | 持续观察 |
| `integration_test_execution_time (mean / p95)` | 持续观察 |


---
