# §19. 与既有设计文档的关联

> 📄 **来源**: `UAI-TECH-001 §19` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [18-adr](18-adr.md) | ➡️ 下一节: [20-self-review](20-self-review.md)

---


本文件补充并细化以下既有约束/设计, 不替代:

| 来源文档 | 来源章节 | 约束/设计要点 | 本文件响应章节 |
|---|---|---|---|
| UAI-REQ-001 | §28.1 UAI-NFR-GEN-001~003 | 核心领域逻辑必须 Rust; Python 仅 AI Adapter 边界 | §6 核心语言选型 (ADR-001/005) |
| UAI-REQ-001 | §32 UAI-NFR-RUST-001~003 | Rust 工具链能力方向; 不锁具体库; Python 进程隔离 | §6, §7, §11, §14 (能力方向) |
| UAI-REQ-001 | §29 UAI-NFR-PERF-001~005 | 大网格处理/批量/并行 | §12 rayon; §8 nalgebra |
| UAI-REQ-001 | §30 UAI-NFR-SEC-001~003 | 输入校验/凭据隔离/本地数据 | §10 axum (V1+); §6 Python 边界; §16 依赖管理 |
| UAI-REQ-001 | §31 UAI-NFR-OBS-001~003 | 结构化日志/可追溯 | §7 tracing |
| UAI-BD-001 | §4 系统构成 | 13 模块 + Provider 抽象 | §7-§10 (各模块对应选型) |
| UAI-BD-001 | §7.5 Provider 抽象 | LLM/Physics/Vector/Graph 四类 Provider 接口 | §9 Provider SDK 选型 |
| UAI-BD-001 | §10 Rust 技术约束 | 工具链方向/Feature 方向/能力方向 | §6, §7, §14 工具链选型 |
| UAI-DD-001 | §2 模块内部 | 13 模块内部组件/函数 | §7-§13 对应每个模块的选型说明 |
| UAI-DD-001 | §8.5 Provider 契约 | 抽象接口形状 (4 类 Provider) | §9-§11 (含 V1+ 候选) |
| UAI-DD-001 | §11.5 DCC 集成 | 双通道 (Native + RPA) | §9 DCC Runtime Provider 选型 |
| UAI-POC-001 | §2 最小闭环 | Mock 全替代 | ADR-003 PoC 阶段全 Mock |
| UAI-POC-001 | §5 EXIT-008 | Provider 切换架构验证 | §9 选型 (Mock/Real 并存) |
| UAI-DEPLOY-001 | §2 运行环境 | OS/Rust/GPU/存储/网络 | §6/§7 (Rust/Linux/CPU), §11 (V1+ 容器化待评估) |
| UAI-UT-001 | §4 测试设施 | Test Double / Property / Snapshot / Coverage | §13 测试工具链 |
| UAI-IT-001 | §5 集成点 | 跨模块接口 + Provider 切换 | §9 (Provider 切换集成) |
| UAI-ST-001 | §8 性能 | P50/P95/P99 基准 | §13 criterion + §12 rayon |

---
