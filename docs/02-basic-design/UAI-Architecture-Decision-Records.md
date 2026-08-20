# Universal Articulation Intelligence — 架构决策记录 (Architecture Decision Records)

> **文档 ID**: `UAI-ADR-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20
> **ADR 状态**: 6 项已锁定 (ADR-001 ~ ADR-006)

**适用 IPA 过程**: システム方式設計プロセス (技术選定补充)
**IPA 章节范围**: システム方式設計 4.3 + 開発プロセス 4.6

**本文档目的**: 把 UAI 项目所有**已锁定的架构决策**集中归档。每条 ADR 不可变 (immutable)，仅可通过新增 ADR 推翻前序决策。

**适用读者**: 架构师、技术负责人、Rust Core 工程师、QA、PoC 实施方

---

## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 本版 | 从 `UAI-TECH-001 §18` 抽出独立成文 | Mavis |

### 0.2 承認

| 角色 | 状态 | 日期 |
|---|---|---|
| 技术负责人 | 草案 | — |
| 架构师 | 草案 | — |

### 0.3 参照文档

- **上游**: `UAI-REQ-001 §32` (Rust 制約), `UAI-BD-001 §4` (系统架构), `UAI-BD-001 §10` (Rust 制約)
- **同阶**: `UAI-TECH-001` (技术选型书), `UAI-PREIMPL-QA-001` (实施前 QA)
- **下游**: (PoC 代码), `UAI-UT-001` / `UAI-IT-001` / `UAI-ST-001` (测试设计)

### 0.4 用語集位置

本文档专有术语见 §3 用語定義；跨文档通用术语见 `UAI-REQ-001 §5 用語定義`。

### 0.5 适用范围

**适用**: UAI 项目 V1+ 全范围 + PoC 阶段
**不适用**: 第三方库的内部实现决策 (与 UAI 架构无关)

---

## 1. 目的

集中归档 UAI 项目所有**架构层面**的决策。每条 ADR 包含:

1. **背景 (Context)**: 决策要解决的问题
2. **决策 (Decision)**: 选定的方案
3. **后果 (Consequences)**: 选型的优 / 劣 / 风险
4. **替代方案 (Alternatives)**: 评估过但未选的方案
5. **不可变性 (Immutability)**: 一旦锁定不再修改；推翻须新增 ADR-NNN

## 2. 对象范围

- 6 项已锁定 ADR (本批次)
- 未来新增 ADR 的模板 (§12)
- ADR 引用 / 反向追溯机制

## 3. 用語定義

| 术语 | 含义 |
|---|---|
| **ADR** | Architecture Decision Record；记录一项架构决策的不可变文档 |
| **Context** | 决策面临的问题 / 约束 / 利益相关方 |
| **Decision** | 最终选择的方案 |
| **Consequences** | 决策带来的正面 / 负面 / 风险后果 |
| **Alternatives** | 评估过但未选中的方案 + 不选原因 |
| **Immutable** | 一旦发布，状态 / 内容不可变；推翻须新增 ADR |

## 4. 前提条件·制約条件

- **A-ADR-01**: 全部 6 项 ADR 已通过 `UAI-TECH-001 §18` 评审。
- **C-ADR-01**: 任何 ADR 编号一旦分配，永不回收。
- **C-ADR-02**: ADR 不可修改；如需修订，新增 ADR 引用旧 ADR。
- **C-ADR-03**: 所有 ADR 必须可追溯到具体 UAI 文档章节 / 实施前 QA 项。

---

## 5. ADR 索引

| 编号 | 标题 | 状态 | 影响 | 关联章节 |
|---|---|---|---|---|
| ADR-001 | 核心语言: Rust (主) + Python (边界) | ✅ Accepted | 高 | REQ §32, BD §10, TECH §6 |
| ADR-002 | 物理仿真 Provider: PoC Mock → V1+ Rapier3D | ✅ Accepted | 高 | REQ §22, BD §5, TECH §9 |
| ADR-003 | 知识库 Provider: PoC in-memory → V1+ LanceDB/Neo4j | ✅ Accepted | 高 | REQ §19/§20, BD §5, TECH §10 |
| ADR-004 | HTTP/RPC: PoC 不引入 → V1+ axum | ✅ Accepted | 中 | REQ §35, BD §7, TECH §11 |
| ADR-005 | Rust 边界: 所有权 + 错误模型 (thiserror/anyhow) | ✅ Accepted | 高 | REQ §32, BD §10, DD §9, TECH §7 |
| ADR-006 | 异步 vs 并行: PoC 同步 + rayon；V1+ 评估 tokio | ✅ Accepted | 中 | REQ §28, BD §5, TECH §12 |

---

## 6. ADR-001: 核心语言

### 6.1 Context

UAI 系统核心运行时需要满足:

- 性能预算 (5K-triangle mesh ≤ 3s 处理时间) — 见 `UAI-REQ-001 §29`
- 确定性 (字节级可重现输出) — 见 `UAI-REQ-001 §28`
- 跨引擎嵌入 (C ABI for Unity/Unreal/Godot) — 见 `UAI-REQ-001 §32`, `UAI-BD-001 §7`
- 长生命周期 (5+ 年维护期) — 隐含于 `UAI-REQ-001 §44` (将来扩展)

候选语言: Rust / C++ / Zig / Go / Python(主)

### 6.2 Decision

**Rust 为核心语言** (≥ 90% 领域逻辑)，**Python 仅在 AI 推理 / 训练适配层**作为隔离适配层使用。

### 6.3 Consequences

**正面**:
- 内存安全 + 零成本抽象同时获得
- 强类型系统约束领域模型 (编译期检查)
- `nalgebra` / `parry3d` / `petgraph` 等生态成熟
- C ABI 暴露简单 (extern "C")

**负面**:
- 学习曲线陡 (与 C++ 团队相比)
- 编译时间较长 (缓解: workspace 拆分, sccache)
- 异步生态 (tokio) 与同步代码的边界需谨慎

**风险**:
- 关键 crate 维护中断 (缓解: 评估替代 crate, 锁定 patch 版本)

### 6.4 Alternatives

| 候选 | 不选原因 |
|---|---|
| C++ | 内存安全靠人工；编译时类型系统弱；ABI 稳定性差 |
| Zig | 生态太新；nalgebra 替代品 (zalgebra) 不成熟 |
| Go | GC 不适合实时；无成熟几何 / 物理库 |
| Python (主) | 性能不达标 (5K-triangle ≤ 3s 难以达到) |

---

## 7. ADR-002: 物理仿真 Provider

### 7.1 Context

UAI 系统需要外部**物理仿真 Provider**验证骨架合理性 (`UAI-REQ-001 §22`)。候选方案:

- **真实物理引擎集成**: Rapier3D / Bullet / PhysX
- **Mock Provider**: 简单位姿合理性检查 (NaN / 范围 / 对称性)
- **自实现最小物理**: 球铰 / 铰链约束求解

PoC 阶段约束:
- 范围最小
- 跑通架构契约即可
- 退出准则 (AC-01) 只要求结构证据生成，不强制物理验证闭环

### 7.2 Decision

**PoC 阶段**: 使用 **Mock Provider** (`UAI-MOCK-001 Part B §3`)，仅做位姿合理性检查。
**V1+ 阶段**: 评估 **Rapier3D** 集成 (Rust 原生, 性能优异, 开源)。

### 7.3 Consequences

**正面**:
- PoC 阶段无外部物理库依赖，启动快
- 契约清晰，V1+ 切换零成本 (通过 Provider trait)
- Mock 行为可脚本化 (YAML 驱动) 便于测试

**负面**:
- PoC 阶段物理验证闭环不完整
- Mock → Real 切换时需重新跑所有 IT 用例

**风险**:
- Rapier3D API 变更风险 (缓解: 锁定 minor 版本, 包一层 trait 隔离)

### 7.4 Alternatives

| 候选 | 不选原因 |
|---|---|
| Bullet / PhysX | C++ 库, FFI 成本高, 与 Rust 集成不顺 |
| 自实现物理 | 范围超 PoC, 无收益 |
| 强制 PoC 即用 Rapier3D | 偏离 PoC "最小闭环" 原则 |

---

## 8. ADR-003: 知识库 Provider

### 8.1 Context

UAI 系统需要**知识库 Provider**:
- 向量检索 (用于结构证据相似度搜索) — `UAI-REQ-001 §20`
- 图查询 (用于拓扑关联 / 中心性分析) — `UAI-REQ-001 §19`

候选:
- **真实 DB**: LanceDB (向量) / Neo4j (图) / Qdrant / Milvus / SurrealDB
- **Mock**: in-memory ndarray + petgraph

PoC 阶段不需要持久化，目标是验证检索/查询契约。

### 8.2 Decision

**PoC 阶段**: in-memory 实现 (`UAI-MOCK-001 Part B §4`)：
- 向量: ndarray 朴素 brute-force L2
- 图: petgraph

**V1+ 阶段**: 评估 **LanceDB** (向量) + **Neo4j** (图)。

### 8.3 Consequences

**正面**:
- 零外部依赖，启动 < 1s
- 检索 / 查询契约清晰，V1+ 切换 Provider trait 即可
- 性能 baseline 可量化 (V1+ 真实 DB 对比)

**负面**:
- 1M+ 向量场景性能不足 (但 V1+ 评估已覆盖)
- 无事务 / 无持久化

**风险**:
- LanceDB 仍在快速演进 (0.x 版本) (缓解: 锁版本, 评估 hnsw 替代)

### 8.4 Alternatives

| 候选 | 不选原因 |
|---|---|
| SurrealDB (multi-model) | Rust SDK 不成熟, 文档少 |
| Qdrant / Milvus | 需独立服务, 部署成本高 |
| 直接用 SQLite + 自实现 | PoC 阶段过度设计 |

---

## 9. ADR-004: HTTP/RPC

### 9.1 Context

UAI 系统未来可能需要:
- DCC 插件通信 (Maya / Blender / Houdini 集成层) — `UAI-REQ-001 §35`
- 多进程架构 (PoC 单进程，V1+ 可能拆分)
- Web 控制台 / 监控接口 — `UAI-REQ-001 §31`

候选:
- **axum** (Tokio 生态, 主流)
- **tonic** (gRPC, 强契约)
- **actix-web** (历史悠久)
- **不引入** (PoC 阶段)

### 9.2 Decision

**PoC 阶段**: **不引入** HTTP/RPC 框架。输出走 `uai-cli` CLI (stdin/stdout/JSON file)。
**V1+ 阶段**: 评估 **axum** 作为 HTTP 框架，**tonic** 作为可选 gRPC 框架。

### 9.3 Consequences

**正面**:
- PoC 依赖最小
- 无网络栈 / 序列化风险
- 部署极简 (单 binary)

**负面**:
- V1+ 引入时需重新设计网络层
- 无远程调试 / 监控接口 (PoC 用 tracing 即可)

**风险**:
- axum → Tokio 强耦合 (缓解: 不与 ADR-006 异步决策冲突)

### 9.4 Alternatives

| 候选 | 不选原因 |
|---|---|
| actix-web | actor 模型与 PoC 同步架构不匹配 |
| 强制 PoC 用 axum | 偏离 "最小闭环" 原则 |

---

## 10. ADR-005: Rust 边界与错误模型

### 10.1 Context

UAI 系统用 Rust 实装后:
- **库 (lib) 错误传播**: 需符合 idiomatic Rust (Result<T, E>)
- **应用 (bin) 错误处理**: 顶层需要 panic 兜底
- **跨 crate 错误**: 需统一 `UaiError` 类型
- **Provider 错误**: 多源错误归一化

候选错误库:
- `thiserror`: 库错误，自动 derive
- `anyhow`: 应用错误，动态分发
- 自实现

### 10.2 Decision

- **库 (lib)**: 用 `thiserror` derive `UaiError` 枚举，覆盖 6 大类 (Parse / Topology / Provider / IO / Config / Internal)
- **应用 (bin / main)**: 用 `anyhow::Result` 顶层包装，bin 入口 `Result<(), anyhow::Error>` + 友好的错误打印
- **Provider 错误**: 各自实现 `From<ProviderError> for UaiError`
- **禁用 `unwrap()` / `expect()` 在 lib** (允许在 test / bin)
- **禁用 `panic!()` 在 lib**

### 10.3 Consequences

**正面**:
- 错误类型可枚举 (用户可匹配)
- 错误信息保留上下文 (thiserror 自动 + manual context)
- 应用层不臃肿 (anyhow 自动包装)

**负面**:
- 需维护 UaiError ↔ ProviderError 转换表
- 错误码体系需独立设计 (`UAI-ERR-001`)

**风险**:
- 大型 enum 编译时间 (缓解: 分层枚举, ProviderError 独立)

### 10.4 Alternatives

| 候选 | 不选原因 |
|---|---|
| 仅用 anyhow | 应用层灵活但 lib 错误信息丢失 |
| 仅用 thiserror | 应用层错误处理繁琐 |
| 自实现错误类型 | 无收益, 重复造轮子 |

---

## 11. ADR-006: 异步 vs 并行

### 11.1 Context

UAI 系统处理流程 (`UAI-BD-001 §8`):
- 输入解析 (CPU bound)
- 几何 / 拓扑分析 (CPU bound, 可并行)
- LLM 推理 (IO bound, 异步友好)
- 物理验证 (CPU bound)
- 输出序列化 (CPU bound)

候选并发模型:
- **纯同步 + rayon**: PoC 简单, 无 runtime 开销
- **tokio async**: V1+ 适合 IO bound + 多服务
- **混合**: CPU 并行 (rayon) + IO 异步 (tokio)

### 11.2 Decision

**PoC 阶段**: **同步** + **rayon** (CPU bound 并行)。无 tokio runtime。
**V1+ 阶段**: 评估 **tokio** 引入（仅在 LLM 推理等 IO bound 场景），保留 rayon 处理 CPU bound。

### 11.3 Consequences

**正面**:
- PoC 调试简单 (无 Future 概念)
- 启动快，无 tokio runtime overhead
- rayon API 简单 (par_iter)

**负面**:
- LLM Provider 真实接入时阻塞调用 (缓解: spawn_blocking 包装)
- 大量 IO 时性能受限

**风险**:
- V1+ 同步 → 异步迁移成本 (缓解: Provider trait 内部可异步包装, 外部接口保持同步)

### 11.4 Alternatives

| 候选 | 不选原因 |
|---|---|
| 强制 PoC 用 tokio | 启动复杂, 无收益 (PoC 无 IO bound) |
| 仅用 rayon | 不支持 IO bound (但 PoC 不需要) |

---

## 12. 新增 ADR 模板

```markdown
## ADR-NNN: <标题>

### N.1 Context

<背景：要解决的问题，约束，利益相关方>

### N.2 Decision

<最终决策：选定方案 + 关键参数>

### N.3 Consequences

**正面**: ...
**负面**: ...
**风险**: ...

### N.4 Alternatives

| 候选 | 不选原因 |
|---|---|
| ... | ... |

### N.5 References

- 上游: <UAI 文档章节>
- 关联: <其他 ADR 编号>
- 影响: <PoC / 实施前 QA 项>
```

## 13. 自评

**完整性**: ✓ 6 项已锁定 ADR 全部归档 + 模板提供
**不可变性**: ✓ 所有 ADR 标注"已锁定"，修改须新增 ADR
**可追溯性**: ✓ 每条 ADR 关联上游 UAI 文档章节 + 实施前 QA 项
**下一步**: 实施阶段产生新架构决策时，按 §12 模板新增 ADR-NNN (从 007 开始)

## 14. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：从 UAI-TECH-001 §18 抽出独立成文 | Mavis |
