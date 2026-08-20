# §2. 对象范围

> 📄 **来源**: `UAI-UT-001 §2` ([返回原文](../07-ut-test-design/UAI-Unit-Test-Design.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 单元测试设计书  
> ⬅️ 上一节: [01-purpose](01-purpose.md) | ➡️ 下一节: [03-terms](03-terms.md)

---


### 2.1 范围内 (Scope-in)

- 13 个核心模块的内部组件/函数级单元测试设计（UAI-DD-MOD-001~013）
- V1+ 扩展层：DCC 集成层（UAI-DD-DCC-001~004）
- V1+ 扩展层：API Gateway 网络层（对应 UAI-API-001~005 的网络化实现）
- V1+ 扩展层：新输入类型适配层（Point Cloud / 3DGS / Video / Mocap 适配模块，需求附录 A.1）
- V1+ 扩展层：新输出原语编译器（Muscle / Tendon / Cable / Soft Structure 等，需求附录 A.2）
- 共享测试设施：Test Double 策略、Fixture 管理、Assertion 库、覆盖率度量

### 2.2 范围外 (Scope-out)

- 模块间集成测试（UAI-IT-001）
- 端到端/验收测试（UAI-ST-001）
- 性能基准与压测（ST 或专项）
- 安全渗透测试（ST）
- DCC 软件兼容性矩阵测试（ST）

### 2.3 非目标 (Non-Goals)

- 不包含集成测试设计（见 UAI-IT-001）
- 不包含端到端系统测试设计（见 UAI-ST-001）
- 不锁定具体测试框架（如 cargo test、rstest、mockall 等），仅给出能力方向
- 不包含性能/负载/安全等非功能测试详细设计（这些纳入系统测试 ST 或专项测试设计）

---
