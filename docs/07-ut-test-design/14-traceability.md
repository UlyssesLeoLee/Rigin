# §14. 需求追踪矩阵

> 📄 **来源**: `UAI-UT-001 §14` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [13-cicd](13-cicd.md) | ➡️ 下一节: [15-self-review](15-self-review.md)

---


### 10.1 按需求追踪

将 UT-CASE 与需求/基本设计/详细设计追踪, 用于覆盖率审计与孤儿用例检测。

| 需求 ID | 覆盖用例 |
|---|---|
| `UAI-FR-GEO-001~006` | UAI-UT-CASE-011~020 |
| `UAI-FR-TOP-001~006` | UAI-UT-CASE-021~030 (含 UAI-FR-TOP-006 强约束) |
| `UAI-FR-DEC-001~004` | UAI-UT-CASE-031~040 |
| `UAI-FR-GRAM-001~003` | UAI-UT-CASE-031, 033, 035, 036, 039 |
| `UAI-FR-DSL-001~004` | UAI-UT-CASE-051~060 |
| `UAI-FR-GRAPH-001~005` | UAI-UT-CASE-041~050, 111~120 |
| `UAI-FR-VEC-001~004` | UAI-UT-CASE-041, 045~050 |
| `UAI-FR-AI-001~006` | UAI-UT-CASE-061~070 |
| `UAI-FR-PHY-001~009` | UAI-UT-CASE-081~090 |
| `UAI-FR-RIG-001~006` | UAI-UT-CASE-071~080, 151~160 |
| `UAI-FR-CONF-001~003` | UAI-UT-CASE-091~100 |
| `UAI-FR-HIL-001~005` | UAI-UT-CASE-101~110 |
| `UAI-FR-LEARN-001~003` | UAI-UT-CASE-111~120 |
| `UAI-NFR-EXT-001` | UAI-UT-CASE-044, 069, 088, 110, 167 |
| `UAI-NFR-PERF-003` | UAI-UT-CASE-018 |
| `UAI-NFR-SEC-001` | UAI-UT-CASE-001, 003, 008, 150 |
| `UAI-NFR-SEC-002` | UAI-UT-CASE-070, 106, 164, 165, 169, 170 |
| `UAI-NFR-OBS-001~003` | UAI-UT-CASE-129, 166 |
| `UAI-NFR-RUST-003` | UAI-UT-CASE-140 |
| `UAI-DATA-001~004` | UAI-UT-CASE-002, 020, 111, 114, 117, 120, 158 |
| `UAI-API-001~005` | UAI-UT-CASE-121~130, 161~170 |
| `UAI-ERR-001~003` | UAI-UT-CASE-003, 004, 007, 019, 046, 065, 067, 089, 102, 126, 146, 147 |
| `UAI-DD-DCC-000~004` | UAI-UT-CASE-131~140 |

### 10.2 按模块追踪

| 模块 | 覆盖用例 |
|---|---|
| `UAI-DD-MOD-001` | UAI-UT-CASE-001~010 |
| `UAI-DD-MOD-002` | UAI-UT-CASE-011~020 |
| `UAI-DD-MOD-003` | UAI-UT-CASE-021~030 |
| `UAI-DD-MOD-004` | UAI-UT-CASE-031~040 |
| `UAI-DD-MOD-005` | UAI-UT-CASE-041~050 |
| `UAI-DD-MOD-006` | UAI-UT-CASE-051~060 |
| `UAI-DD-MOD-007` | UAI-UT-CASE-061~070 |
| `UAI-DD-MOD-008` | UAI-UT-CASE-071~080, 151~160 |
| `UAI-DD-MOD-009` | UAI-UT-CASE-081~090 |
| `UAI-DD-MOD-010` | UAI-UT-CASE-091~100 |
| `UAI-DD-MOD-011` | UAI-UT-CASE-101~110 |
| `UAI-DD-MOD-012` | UAI-UT-CASE-111~120 |
| `UAI-DD-MOD-013` | UAI-UT-CASE-121~130, 161~170 |
| `UAI-DD-DCC-001~004` | UAI-UT-CASE-131~140 |
| `V1-INPUT (新输入类型)` | UAI-UT-CASE-141~150 |
| `V1-OUTPUT (新输出原语)` | UAI-UT-CASE-151~160 |
| `V1-API (网络层)` | UAI-UT-CASE-161~170 |

### 10.3 覆盖审计方法

- 每个 PR 须保持 10.1 矩阵行集合不缩减 (即不允许悄悄删除覆盖某需求的用例)
- 每个新需求须有对应 UT-CASE, 由 PR review checklist 检查
- 覆盖率报告应能生成 `requirement_id → covered_cases` 反向索引

---
