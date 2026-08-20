# §17. 风险登记 (R-TECH)

> 📄 **来源**: `UAI-TECH-001 §17` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [16-dependency-management](16-dependency-management.md) | ➡️ 下一节: [18-adr](18-adr.md)

---


| ID | 风险 | 影响 | 缓解 |
|---|---|---|---|
| TECH-R-01 | Rust 学习曲线 | 高 (PoC 阶段 2-3 名 Rust Core 工程师须具备 Async/Trait/FFI 熟练度) | 外部 Rust 顾问支持 + 内部 training; 核心模块代码 review 制度; 关键库选型时优先文档/示例完整的 |
| TECH-R-02 | 生态成熟度差距 (V1+ 真实 Provider) | 中 (PoC 全 Mock; V1+ 接入真实 LLM/Physics/DCC 时, Rust 生态可能仍依赖 Python 适配) | PoC 阶段验证 Provider 抽象契约; V1+ 评估 rig-core / ollama-rs / Rapier 等候选; 关键路径允许 Python Adapter |
| TECH-R-03 | tokio/async-std 二选一锁定 | 中 (若 V1+ 评估某核心库仅支持 async-std, 切换成本高) | 模块化设计: I/O 边界 (CLI/HTTP/DB) 与 CPU 密集 (几何/拓扑) 分离; 后者用 rayon, 不依赖异步 runtime |
| TECH-R-04 | serde 反序列化安全 | 中 (UntrustedInput 经 DSL/JSON 解析进入内部, 未验证的 deserializer 可能 panic) | 所有外部输入经 Ingestion 阶段 (§1 校验), 内部不直接 trust serde; 大结构用 postcard 替代 JSON (二进制更安全) |
| TECH-R-05 | 浮点跨平台一致性 | 中 (snapshot/黄金主测试在 Linux/macOS/Windows 上浮点结果可能不一致) | 1) Deterministic mode (限 SIMD 指令集); 2) 关键算法用容差比对 (ulps); 3) 黄金主测试仅在 Linux 跑 |
| TECH-R-06 | 依赖供应链 (supply chain) | 中 (恶意或被攻陷的 crate 可能引入后门) | 1) cargo-deny 限制来源 (仅 crates.io + 指定 git); 2) 关键依赖锁定 + 审查; 3) CI cargo-audit + 定期 review |

---
