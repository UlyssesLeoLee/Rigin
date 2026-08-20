# §4. 前提条件·制约条件

> 📄 **来源**: `UAI-ST-001 §4` ([返回原文](../09-st-test-design/UAI-System-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 系统测试设计书  
> ⬅️ 上一节: [03-terms](03-terms.md) | ➡️ 下一节: [05-strategy](05-strategy.md)

---


### 4.1 前提条件 (前提条件)

> 系统能够实施本文档定义内容所必须满足的前置条件。

- 上游设计文档 (UAI-REQ-001 v0.3 / UAI-BD-001 v0.3 / UAI-DD-001 v0.3) 已承認。
- UAI-UT-001 + UAI-IT-001 已通过 CI 必过门禁。
- UAI-MOCK-001 完整 Mock 项目已实现, ScenarioRunner 可扩展支持 ST 多场景编排。
- ST 专用 fixture (批量/极端规模/已知基线) 已准备。
- V1+ 测试需 DCC Mock session (Maya/Blender/Houdini/C4D/Unreal 等) 可用。

### 4.2 制约条件 (制約条件)

> 本文档需在以下制约条件下成立; 违反制约条件可能导致设计失效或需重新审视。

- PoC 阶段 ST 须以 CLI 子进程方式调用 uai-cli (而非进程内调用), 以验证完整 CLI 入口行为 (含退出码/stdout/stderr)。
- ST 须在独立的 test env 运行, 每次用例初始化独立 in-memory store, 不跨用例污染。
- 性能基线阈值由 PoC 阶段实测建立, 不得直接套用其他项目数值。
- 业务方签字门禁: AC-01~08 全部通过, 方可发布; 任意一条不通过, 阻止发布。
- Soak/Chaos 等长时测试 (24h) 不得阻塞 PR/CI 主流程, 仅 weekly 跑。

### 4.3 假设 (Assumptions)

> 当前阶段假定成立的外部条件, 若后续被推翻, 需重新审视本文档结论。

- A-ST-01: UAI-MOCK-001 的 Mock Provider 行为可代表 PoC 阶段所有外部依赖, 真实 Provider 接入后仅替换实现, 不修改调用方。
- A-ST-02: CLI/HTTP 入口的子进程测试可代表真实部署行为 (无 OS 层面兼容性问题)。
- A-ST-03: 性能基线在 PoC 实测后, V1+ 持续回归, 阈值由架构师最终签字。

---
