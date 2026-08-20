# §8. 测试环境

> 📄 **来源**: `UAI-IT-001 §8` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [07-techniques](07-techniques.md) | ➡️ 下一节: [09-data](09-data.md)

---


### 测试设施架构

建立 `tests/integration/` 目录, 与单元测试隔离; 集成测试入口 `tests/integration/main.rs` (Rust) 或对应 `#[test]` 注解的 integration 目录。

### 各组件

| 设施 | 描述 |
|---|---|
| **in_memory_stores** | InstanceGraphStore / ExperienceGraphStore / PatternGraphStore 的 in-memory 实现, 与生产接口一致 (UAI-NFR-EXT-001); 集成测试使用 in-memory, 生产使用 persistent。 |
| **integration_fixtures** | 除 UAI-MOCK-001 的 FIX-001~005 外, 集成测试需要: 完整证据上下文 fixture (含已计算 Geometry/Topology Evidence 的中间态); 多假设 fixture (主+备选)。 |
| **provider_mock_advanced** | Provider Mock 行为可编排: 预设调用次数、超时注入、分支条件触发 (如"第 3 次调用返回 Timeout")。 |
| **schema_validator** | 对每个跨模块数据对象, 使用 JSON Schema 或 Rust type-level 反射做 schema 校验; 在集成测试中作为独立 assertion。 |
| **call_tracer** | 使用 trait spy 记录模块间调用序列; 验证调用顺序与参数 (e.g. Vector 必在 Graph 之前调用, UAI-BD-FLOW-001)。 |
| **parallel_test_isolation** | 并行执行时通过 cargo test --test-threads=N 控制, 避免共享资源竞争; 各集成测试使用独立 in-memory store 实例 |
| **fixture_reuse** | 复用 UAI-MOCK-001 Part B.4 的所有 fixture; 集成测试在 FIX-001~005 上构造完整链路, 验证端到端行为符合 Mock 项目设计 |


---
