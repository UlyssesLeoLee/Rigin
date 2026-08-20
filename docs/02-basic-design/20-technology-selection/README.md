# Universal Articulation Intelligence — 技术选型书 — 拆分索引

> 📄 **文档 ID**: `UAI-TECH-001` &nbsp;|&nbsp; **版本**: v0.1
> 📁 **完整原文**: [`docs/02-basic-design/UAI-Technology-Selection.md`](../02-basic-design/UAI-Technology-Selection.md)（保留，作为单文件总览/PDF 来源）
> 📂 **本目录**: `02-basic-design/20-technology-selection/` — 按 §N / Part 拆分为独立 md 文件

**文档目的**: 为 UAI 项目补充独立的、可执行的技术选型基线：核心语言（Rust 主+Python 辅）、运行时、几何/拓扑/数学库、物理 Provider、知识库 Provider、HTTP/RPC、并行、测试工具链、CI/CD、文档、依赖治理，配套 6 项 ADR。

## 章节索引

| 章节引用 | 文件 | 摘要 |
|---|---|---|
| §0 | [`00-document-mgmt.md`](00-document-mgmt.md) | 文档管理信息（改订履历/承認/参照/用語/读者） |
| §1 | [`01-purpose.md`](01-purpose.md) | 目的（补足 REQ-001 §32 / BD-001 §10 的技术选定细节） |
| §2 | [`02-scope.md`](02-scope.md) | 对象范围（V1+ 全范围 + PoC 优先 / 排除项 / Non-Goals） |
| §3 | [`03-terms.md`](03-terms.md) | 用语定义（Crates.io / MSRV / Feature Flag / Provider 抽象 / PoC Mock / ADR / Cargo.lock 策略 / Snapshot / Mutation 等 9 条） |
| §4 | [`04-preconditions-constraints.md`](04-preconditions-constraints.md) | 前提条件·制约条件（含 A-TECH-01~03 假设） |
| §5 | [`05-selection-principles.md`](05-selection-principles.md) | 选型原则与评估方法（确定性 / 性能 / 可嵌入 / 生态 / 可验证 5 维评分） |
| §6 | [`06-core-language.md`](06-core-language.md) | 核心语言选型（Rust + Python 边界, ADR-001/005） |
| §7 | [`07-runtime-libraries.md`](07-runtime-libraries.md) | 运行时与基础库（tokio, serde, thiserror+anyhow, tracing, clap） |
| §8 | [`08-geometry-topology-math.md`](08-geometry-topology-math.md) | 几何/拓扑/数学（nalgebra, parry3d, petgraph, rstar） |
| §9 | [`09-physics-providers.md`](09-physics-providers.md) | 物理仿真 Provider（Mock PoC, Rapier3D V1+, ADR-002） |
| §10 | [`10-knowledge-providers.md`](10-knowledge-providers.md) | 知识库与外部 Provider（Vector/Graph in-memory PoC, LanceDB/Neo4j V1+, ADR-003） |
| §11 | [`11-http-rpc.md`](11-http-rpc.md) | HTTP/RPC 与序列化（axum V1+, tonic optional, ADR-004） |
| §12 | [`12-parallelism.md`](12-parallelism.md) | 并行与性能（rayon, ADR-006 异步 vs 并行决策） |
| §13 | [`13-testing-toolchain.md`](13-testing-toolchain.md) | 测试工具链（cargo test, rstest, mockall, proptest, insta, cargo-tarpaulin, cargo-mutants, criterion） |
| §14 | [`14-cicd-quality-gates.md`](14-cicd-quality-gates.md) | CI/CD 与质量门禁（GitHub Actions, cargo clippy/fmt, pre-commit） |
| §15 | [`15-documentation-examples.md`](15-documentation-examples.md) | 文档与示例（rustdoc, mdBook V1+） |
| §16 | [`16-dependency-management.md`](16-dependency-management.md) | 依赖管理策略（Cargo.lock, cargo-audit, cargo-outdated, 季度 minor bump） |
| §17 | [`17-risk-register.md`](17-risk-register.md) | 风险登记（R-TECH-01~06） |
| §18 | [`18-adr.md`](18-adr.md) | 决策记录 ADR-001~006（不可变） |
| §19 | [`19-cross-references.md`](19-cross-references.md) | 与既有设计文档的关联（追踪矩阵） |
| §20 | [`20-self-review.md`](20-self-review.md) | 自评（IPA 合规检查 + PoC 可执行性自检） |

## 使用说明

- 每个拆分文件的头部包含元信息（来源 / 所属文档 / 上一节 / 下一节），可逐节导航。
- 若需查阅完整上下文，请打开 [`../02-basic-design/UAI-Technology-Selection.md`](../02-basic-design/UAI-Technology-Selection.md) 原文。
- 跨节引用（如 §45 追踪矩阵 → §15 需求）请使用文档内文中的原始 §N 编号，新文件路径以文件名表为准。
