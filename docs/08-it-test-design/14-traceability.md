# §14. 需求追踪矩阵

> 📄 **来源**: `UAI-IT-001 §14` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [13-cicd](13-cicd.md) | ➡️ 下一节: [15-self-review](15-self-review.md)

---


### 10.1 按集成点追踪

将 IT-CASE 与集成点/需求/基本设计/详细设计追踪, 用于覆盖审计与集成点完整性验证。

| 集成点 | 覆盖用例 |
|---|---|
| IP-01 Ingestion→Geometry | UAI-IT-CASE-001~008 |
| IP-02 Ingestion→Topology | UAI-IT-CASE-009~015 |
| IP-03 Geometry+Topology→Decomposition | UAI-IT-CASE-016~023 |
| IP-04 Decomposition→Retrieval | UAI-IT-CASE-024~031 |
| IP-05 Retrieval+LLM→Hypothesis | UAI-IT-CASE-032~039 |
| IP-06 Hypothesis→Compiler | UAI-IT-CASE-040~047 |
| IP-07 Compiler→Physics | UAI-IT-CASE-048~055 |
| IP-08 Physics+LLM+Rule→Confidence | UAI-IT-CASE-056~062 |
| IP-09 Confidence→CLI | UAI-IT-CASE-063~070 |
| IP-10 HIL→Experience→Learning | UAI-IT-CASE-071~078 |
| IP-11 DCC 集成层 (V1+) | UAI-IT-CASE-079~086 |
| IP-12 V1+ 新输入 + 新输出 | UAI-IT-CASE-087~092 |

### 10.2 按需求追踪

| 需求 ID | 覆盖用例 |
|---|---|
| `UAI-FR-GEO-001~006` | IT-001~008, IT-016 |
| `UAI-FR-TOP-001~006` | IT-009~015 (含 IT-010 ★ Bottleneck≠Joint 强约束集成验证) |
| `UAI-FR-DEC-001~004` | IT-016~023 |
| `UAI-FR-GRAM-001~003` | IT-016, IT-022, IT-023 |
| `UAI-FR-DSL-001~004` | IT-040~047 (含 IT-041 强约束) |
| `UAI-FR-VEC-001~004` | IT-024~031 |
| `UAI-FR-GRAPH-001~005` | IT-024~031, IT-073~076 |
| `UAI-FR-AI-001~006` | IT-032~039 (含 IT-032 ★ 严禁原始数据集成验证) |
| `UAI-FR-PHY-001~009` | IT-048~055 (含 IT-061 闭环驱动排序) |
| `UAI-FR-RIG-001~006` | IT-040~047, IT-079~086 (V1+ Soft) |
| `UAI-FR-CONF-001~003` | IT-056~062 |
| `UAI-FR-HIL-001~005` | IT-071~078 |
| `UAI-FR-LEARN-001~003` | IT-073~078 |
| `UAI-NFR-EXT-001` | IT-026, IT-037, IT-050 (Provider 切换集成验证) |
| `UAI-NFR-PERF-002` | IT-067 (batch 集成) |
| `UAI-NFR-PERF-003` | IT-005, IT-013, IT-053 (并行集成) |
| `UAI-NFR-SEC-002` | IT-077 (user_id 脱敏集成) |
| `UAI-NFR-RUST-003` | IT-084 (DCC 进程隔离) |
| `UAI-NFR-OBS-002` | IT-003, IT-007, IT-015, IT-021, IT-064 (可追溯集成) |
| `UAI-DATA-001~004` | IT-001, IT-009, IT-063 (schema_version 集成) |
| `UAI-API-001~005` | IT-063~070, IT-070 (V1+ HTTP) |
| `UAI-ERR-001~003` | IT-004, IT-007, IT-014, IT-021, IT-027, IT-029, IT-031, IT-035, IT-036, IT-046, IT-051, IT-052, IT-065, IT-069 |
| `UAI-ERRC-§9` | IT-047, IT-054 (错误码跨模块) |
| `UAI-DD-DCC-000~004` | IT-079~086 |
| `UAI-POC-EXIT-003` | IT-036 (LLM 降级) |
| `UAI-POC-EXIT-004` | IT-051 (Physics 降级) |
| `UAI-POC-EXIT-008` | IT-026, IT-037, IT-050 (Provider 切换) |

### 10.3 覆盖审计

- 12 个集成点对应 92 条用例
- 每个集成点至少 6 条用例覆盖 (含 happy-path / error / contract / property / v1+ 多个维度)
- 强约束项 (UAI-FR-TOP-006 / UAI-FR-DSL-003 / UAI-FR-AI-001) 在集成层级有专门用例

---
