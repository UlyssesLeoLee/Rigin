# §5. 选型原则与评估方法

> 📄 **来源**: `UAI-TECH-001 §5` ([返回原文](../02-basic-design/UAI-Technology-Selection.md))  
> 📑 **所属文档**: Universal Articulation Intelligence — 技术选型书  
> ⬅️ 上一节: [04-preconditions-constraints](04-preconditions-constraints.md) | ➡️ 下一节: [06-core-language](06-core-language.md)

---


### 5.1 选型总体原则

技术选型遵循 UAI-REQ-001 §28.1 / §32 的 'Rust 核心 + Python AI 边界' 原则, 在此前提下选择成熟、稳定、性能优先的生态项目。

### 5.2 评估准则

| 准则 | 说明 |
|---|---|
| **成熟度 (Maturity)** | crates.io 下载量, GitHub 活跃度, 1.0+ 稳定发布, 至少 6 个月无重大破坏性变更 |
| **性能特性 (Performance)** | 零成本抽象 (zero-cost abstraction), 异步友好, 内存可控, 必要时支持并行 (rayon) |
| **安全保证 (Safety)** | 尽可能使用 Safe Rust; unsafe 须隔离且 review; 关键库维护活跃 |
| **生态契合 (Ecosystem Fit)** | 与 Rust 异步运行时 (tokio) 兼容; 与 tokio/serde/tracing 等核心库无冲突 |
| **License (许可证)** | Apache-2.0 / MIT / BSD 优先; GPL/LGPL 须评估传染性 |
| **维护状态 (Maintenance)** | 近 6 个月有提交; issue 响应及时; 主要维护者 >= 1 人 |
| **文档质量 (Documentation)** | 官方文档完整; API doc 完整; 至少 1 个完整示例项目 |
| **V1+ 演进性** | 为 V1+ 真实 Provider 接入 / DCC 集成 / GPU 加速留有扩展空间 |

### 5.3 决策流程

1) 候选清单 (≥ 2 个); 2) 对照评估准则打分 (1-5); 3) 与本项目 13 个模块的需求做适配性分析; 4) PoC spike 验证 (1-2 天原型); 5) 决策记录 (ADR) 入档。

### 5.4 例外处理

因生态限制 (无成熟 crate) 或研究属性强 (V1+ 探索) 导致选型不满足部分准则的, 须在 ADR 中显式声明风险与备选方案, 不在主流程中静默使用。


---
