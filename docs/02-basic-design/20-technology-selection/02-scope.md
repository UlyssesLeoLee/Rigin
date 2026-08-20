# §2. 对象范围

> 📄 **来源**: `UAI-TECH-001 §2` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [01-purpose](01-purpose.md) | ➡️ 下一节: [03-terms](03-terms.md)

---


### 2.1 范围内 (Scope-in)

- 核心语言 (Rust + Python 边界) 的版本与工具链选型
- 异步运行时、序列化、错误处理、日志、CLI 等基础库
- 几何/拓扑/数学 (线性代数/图结构) 选型
- 物理仿真 Provider 选型 (PoC Mock → V1+ 真实)
- LLM/Vector/Graph Provider 的 SDK / 客户端选型
- 测试工具链 (单元/集成/E2E/属性测试/Snapshot)
- CI/CD 与质量门禁工具选型
- 依赖管理与版本策略 (Cargo.lock / cargo-audit / 升级策略)
- 决策记录 (ADR) 框架

### 2.2 范围外 (Scope-out)

- 具体第三方库的 API 调用代码 (实装阶段产出)
- DCC 软件本身的版本 (DCC 兼容矩阵见 UAI-ST-001 §10)
- V1+ 云端/k3s 部署相关容器/编排工具选型 (见 UAI-DEPLOY-001 V1+ 预留)
- GUI 框架 (PoC/V1+ 阶段不涉及 UI)

### 2.3 非目标 (Non-Goals)

- 不锁定具体 crate 的最终版本 (与 UAI-NFR-RUST-002 能力方向一致, 仅给出版本范围与升级策略)
- 不重复 UAI-REQ-001 §32 已声明的 Rust/Python 边界原则 (本文件是该原则的工程化展开)
- 不替代各模块详细设计 (UAI-DD-001), 选型在模块设计前确定

---
