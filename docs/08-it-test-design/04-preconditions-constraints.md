# §4. 前提条件·制约条件

> 📄 **来源**: `UAI-IT-001 §4` ([返回原文](../08-it-test-design/UAI-Integration-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 集成测试设计书  
> ⬅️ 上一节: [03-terms](03-terms.md) | ➡️ 下一节: [05-strategy](05-strategy.md)

---


### 4.1 前提条件 (前提条件)

> 系统能够实施本文档定义内容所必须满足的前置条件。

- 上游设计文档 (UAI-REQ-001 v0.3 / UAI-BD-001 v0.3 / UAI-DD-001 v0.3) 已承認。
- UAI-UT-001 单体测试已验证各模块内部行为, 为集成测试提供基础。
- UAI-MOCK-001 Mock Provider 实现完成且可注入 (UAI-MOCK-001 Part C.1~C.3)。
- In-Memory Store (Instance/Experience/Pattern Graph) 与生产接口一致, 可在测试中替换。

### 4.2 制约条件 (制約条件)

> 本文档需在以下制约条件下成立; 违反制约条件可能导致设计失效或需重新审视。

- 集成测试不得在测试间共享真实文件系统状态; 每次用例初始化独立 in-memory store。
- Mock Provider 调用次数/超时/分支条件须可通过配置预设, 不允许不可控的随机行为。
- 集成测试的 LLM/Physics/Vector/Graph 行为须与 UAI-MOCK-001 Part C 完全一致, 真实 Provider 接入后行为不可漂移 (UAI-POC-EXIT-008 验证)。
- 并行执行的集成测试须使用 --test-threads=N 控制, 避免共享资源竞争。

### 4.3 假设 (Assumptions)

> 当前阶段假定成立的外部条件, 若后续被推翻, 需重新审视本文档结论。

- A-IT-01: 集成测试可在单进程内完成 12 个集成点的全部覆盖, 无需多进程编排。
- A-IT-02: In-Memory Store 的行为与生产 Persistent Store 在数据语义层等价, 集成层验证可代表生产路径。

---
