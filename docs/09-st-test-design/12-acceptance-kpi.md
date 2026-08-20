# §12. 完了基准 (Acceptance Criteria / KPI)

> 📄 **来源**: `UAI-ST-001 §12` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [11-data](11-data.md) | ➡️ 下一节: [13-cicd](13-cicd.md)

---


### 7.1 CI 必过门禁

- 编译通过 (cargo build --release)
- ST fast mode 通过 (UC-01~UC-09 端到端 happy path)
- AC-01~AC-08 全部通过 (UAI-REQ-§37)
- KPI 基线建立 (KPI-01~13 至少运行一次, 数值记录)
- 降级路径 E2E 通过 (LlmDegraded/PhysicsSkipped)

### 7.2 CI Nightly

- ST full mode (含 V1+ 系统测试)
- DCC 兼容性矩阵扫描 (每个 DCC 至少 1 个 happy path)
- 性能基准 (latency/throughput 回归检测)
- 安全扫描 (OWASP Top 10 基础项)

### 7.3 CI Weekly

- 24h soak test (稳定性)
- 故障注入混沌测试 (Provider 随机失败 10%/30%/50% 三档)
- DCC 全矩阵 (Maya/Blender/Houdini/C4D/Unreal 全面覆盖)
- V1+ 新输入类型 E2E 全部场景

### 7.4 发布前门禁

- AC-01~08 端到端验收 (业务方签字)
- KPI 全量回归 (对照上一发布版本)
- 性能 SLA 满足 (阈值由 PoC 阶段建立)
- 安全审计通过 (含凭据隔离验证)
- 降级路径全部验证 (含 DCC RPA)
- 兼容矩阵: 输入类型 × 输出原语 ≥ 80% 通过

### 7.5 度量采集

| 指标 | 用途 |
|---|---|
| `scenario_pass_rate (业务场景通过率)` | 持续观察, 趋势分析 |
| `acceptance_pass_rate (验收标准通过率)` | 持续观察, 趋势分析 |
| `kpi_values (KPI-01~13 当前数值)` | 持续观察, 趋势分析 |
| `latency_p50/p95/p99 (端到端延迟分布)` | 持续观察, 趋势分析 |
| `throughput (资产/秒)` | 持续观察, 趋势分析 |
| `memory_peak (峰值内存)` | 持续观察, 趋势分析 |
| `degraded_mode_hit_rate (降级路径触发频次)` | 持续观察, 趋势分析 |
| `provider_failure_recovery_time (Provider 故障恢复时间)` | 持续观察, 趋势分析 |


---
