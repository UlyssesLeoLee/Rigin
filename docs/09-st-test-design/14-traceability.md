# §14. 需求追踪矩阵

> 📄 **来源**: `UAI-ST-001 §14` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [13-cicd](13-cicd.md) | ➡️ 下一节: [15-self-review](15-self-review.md)

---


### 10.1 按场景类型追踪

将 ST-CASE 与业务场景/验收标准/需求/UC/KPI 追踪, 用于业务验收审计与覆盖完整性。

| 场景类型 | 覆盖用例 |
|---|---|
| acceptance (AC-01~08) | ST-AC-01~08 |
| E2E scenario (UC-01~09) | ST-UC-01~09 |
| 降级 E2E | ST-DEG-LLM, DEG-PHY, DEG-RETRIEVAL, DEG-DCC-RPA, DEG-RPA-DISABLED |
| 性能 | ST-PERF-01~05 |
| 安全 | ST-SEC-01~05 |
| 兼容性 | ST-COMPAT-01~03 |
| 可用性/可观测性 | ST-UX-01~04 |

### 10.2 按需求追踪

| 需求 ID | 覆盖用例 |
|---|---|
| `UAI-REQ-§37 AC-01` | ST-AC-01 |
| `UAI-REQ-§37 AC-02` | ST-AC-02 (★ UAI-FR-TOP-006 验收) |
| `UAI-REQ-§37 AC-03` | ST-AC-03 |
| `UAI-REQ-§37 AC-04` | ST-AC-04 (KPI: Physics Stability) |
| `UAI-REQ-§37 AC-05` | ST-AC-05 |
| `UAI-REQ-§37 AC-06` | ST-AC-06 (UAI-NFR-GEN/RUST) |
| `UAI-REQ-§37 AC-07` | ST-AC-07 (UAI-FR-LEARN-002) |
| `UAI-REQ-§37 AC-08` | ST-AC-08 (UAI-REQ-§39 MVP) |
| `UAI-REQ-§11 UC-01` | ST-UC-01 |
| `UAI-REQ-§11 UC-02` | ST-UC-02 |
| `UAI-REQ-§11 UC-03` | ST-UC-03 |
| `UAI-REQ-§11 UC-04` | ST-UC-04 |
| `UAI-REQ-§11 UC-05` | ST-UC-05 |
| `UAI-REQ-§11 UC-06` | ST-UC-06 |
| `UAI-REQ-§11 UC-07 (V1+)` | ST-UC-07 |
| `UAI-REQ-§11 UC-08` | ST-UC-08 |
| `UAI-REQ-§11 UC-09` | ST-UC-09 |
| `UAI-REQ-§39 MVP Scope` | ST-AC-08, ST-UC-01~09 |
| `UAI-REQ-§10 Journey A` | ST-UC-01 |
| `UAI-REQ-§10 Journey B` | ST-UC-07 (V1+) |
| `UAI-NFR-PERF-001~005` | ST-PERF-01~05 |
| `UAI-NFR-SEC-001~003` | ST-SEC-01~05 |
| `UAI-NFR-OBS-001~003` | ST-UX-02, UX-03 |
| `UAI-REQ-附录A.1 (输入类型)` | ST-COMPAT-01 |
| `UAI-REQ-附录A.2 (输出原语)` | ST-COMPAT-02 |
| `UAI-API-001~005 (V1+ 网络化)` | ST-SEC-04, SEC-05 |
| `UAI-DD-DCC-000~004` | ST-DEG-DCC-RPA, DEG-RPA-DISABLED, COMPAT-03 |
| `UAI-POC-EXIT-001` | ST-AC-08 |
| `UAI-POC-EXIT-002` | ST-AC-02 |
| `UAI-POC-EXIT-003` | ST-DEG-LLM |
| `UAI-POC-EXIT-004` | ST-DEG-PHY |
| `UAI-POC-EXIT-006` | ST-UX-02 |

### 10.3 按 KPI 追踪

| KPI | 覆盖用例 |
|---|---|
| KPI-01 Structural Decomposition Accuracy | ST-UC-01, AC-08 |
| KPI-02 Joint Discovery Accuracy | ST-AC-02, UC-07 |
| KPI-03 Joint Position Error | ST-UC-02 (后续量化) |
| KPI-04 Joint Axis Error | ST-UC-02 (后续量化) |
| KPI-05 DOF Accuracy | ST-UC-02 (后续量化) |
| KPI-06 Skinning Quality | ST-UC-02 (后续量化) |
| KPI-07 Deformation Error | ST-UC-03 (后续量化) |
| KPI-08 Penetration Rate | ST-AC-04 |
| KPI-09 Volume Preservation | ST-AC-04 |
| KPI-10 Physics Stability | ST-AC-04, UC-03 |
| KPI-11 Unknown Category Generalization | ST-AC-01 ★ |
| KPI-12 Confidence Calibration | ST-AC-03, UC-08 |
| KPI-13 Human Correction Time | ST-UC-05, AC-05 |

---
