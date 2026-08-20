# §2. 对象范围

> 📄 **来源**: `UAI-ST-001 §2` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [01-purpose](01-purpose.md) | ➡️ 下一节: [03-terms](03-terms.md)

---


### 2.1 范围内 (Scope-in)

- 端到端业务场景测试 (CLI submit → result 完整链路, 静态资产/批量)
- 验收标准 AC-01~08 系统级验证（UAI-REQ-§37）
- KPI 度量采集（UAI-REQ-§38, Structural Decomposition Accuracy / Joint Discovery Accuracy / 等）
- 性能测试（吞吐/延迟/资源占用, UAI-NFR-PERF-001~005）
- 安全测试（认证/授权/输入校验/凭据隔离, UAI-NFR-SEC-001~003）
- 兼容性测试（不同输入类型 × 不同输出原语 × 不同 DCC 软件）
- 降级路径 E2E 验证（LLM 降级, Physics 降级, DCC RPA 降级）
- 可用性测试（错误信息友好性, CLI 体验, 日志可读性）
- 可观测性测试（stage_timeline 完整性, degraded_mode_flags 准确性, 日志结构化）
- V1+ 范围：多输入类型 E2E (Point Cloud/3DGS/Video/Mocap)
- V1+ 范围：新输出原语 E2E (Muscle/Tendon/Cable/Soft)
- V1+ 范围：DCC 软件集成 E2E (Maya/Blender/Houdini/等)

### 2.2 范围外 (Scope-out)

- 单元测试（见 UAI-UT-001）
- 集成测试（见 UAI-IT-001）
- 生产运维监控（独立运维文档）
- 成本/资源估算（独立容量规划文档）

### 2.3 非目标 (Non-Goals)

- 不重复模块内单元测试（见 UAI-UT-001）
- 不重复模块间接口契约测试（见 UAI-IT-001）
- 不锁定具体基准测试工具（Criterion/自定义均可, 能力方向）
- 不定义生产运维 SLO/SLI（由运维方针 UAI-DEPLOY-001 §6 定义, 本文档仅测试其可达性）

---
