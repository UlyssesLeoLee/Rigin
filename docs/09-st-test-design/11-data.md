# §11. 测试数据

> 📄 **来源**: `UAI-ST-001 §11` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [10-environment](10-environment.md) | ➡️ 下一节: [12-acceptance-kpi](12-acceptance-kpi.md)

---


| 类别 | 来源 | 存储 | 用途 |
|---|---|---|---|
| 基础 fixture | UAI-MOCK-001 FIX-001~005 | `tests/fixtures/` | UC-01~09 |
| 批量 fixture | 第三方公开数据集 + 手工 | `tests/fixtures/batch/` | UC-09, PERF-02 |
| 大规模 fixture | 合成 | `tests/fixtures/extreme/` | PERF-03 |
| V1+ 多类型 fixture | 第三方 + 手工 | `tests/fixtures/v1_plus/<type>/` | COMPAT-01 |
| 兼容性 DCC mock | UAI-MOCK-001 DCC 部分 | in-process | COMPAT-03, DEG-DCC-* |
| 已知基线结果 | PoC 实测 | `tests/fixtures/baseline/` | 回归对比 |

---
