# §12. 完了基准 (Acceptance Criteria)

> 📄 **来源**: `UAI-UT-001 §12` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [11-test-cases-v1-plus](11-test-cases-v1-plus.md) | ➡️ 下一节: [13-cicd](13-cicd.md)

---


### 7.1 CI 必过门禁 (Required)

- 编译通过 (cargo build --all-targets)
- 静态分析 (cargo clippy -- -D warnings)
- format 检查 (cargo fmt --check)
- unit tests fast (cargo test --lib --bins)
- coverage 报告生成 (cargo-tarpaulin)
- 覆盖率门禁: core 模块语句 ≥ 0.85, 分支 ≥ 0.75（V1+ 扩展模块 ≥ 0.70/0.60）

### 7.2 CI Nightly (强烈建议)

- full unit tests (含 marked_slow)
- mutation testing (cargo-mutants) on core modules
- property tests (proptest default cases 10000)
- doc tests (cargo test --doc)

### 7.3 发布前门禁 (Pre-release)

- 覆盖率人工 review 漏测区域
- 测试用例与需求追踪矩阵对齐 (无 orphan case / 无 un-traced requirement)
- 新增/修改代码的测试 review 强制门禁

### 7.4 度量采集

| 指标 | 用途 |
|---|---|
| `line_coverage / branch_coverage / region_coverage / mutation_score` | 持续观察, 趋势分析 |
| `test_count (按模块/按类别)` | 持续观察, 趋势分析 |
| `test_execution_time (mean / p95 / p99)` | 持续观察, 趋势分析 |
| `test_flakiness_rate (重跑成功率)` | 持续观察, 趋势分析 |


---
