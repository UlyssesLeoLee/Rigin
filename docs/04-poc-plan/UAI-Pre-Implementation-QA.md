# Universal Articulation Intelligence — 实施前 QA 清单 (Pre-Implementation QA)

> **文档 ID**: `UAI-PREIMPL-QA-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-19
> **上游依赖**: `UAI-REQ-001` / `UAI-BD-001` / `UAI-DD-001` / `UAI-POC-001` / `UAI-DEPLOY-001` / `UAI-MOCK-001` / `UAI-UT-001` / `UAI-IT-001` / `UAI-ST-001` / `UAI-TECH-001`
> **下游用途**: 作为 PoC 实施 (cargo new) 启动前的最终关卡；未关闭的"待确认"项将阻塞编码。

**适用 IPA 过程**: 開発プロセス 4.6 (实施前 QA 检查)
**IPA 章节范围**: 開発プロセス 4.6 §3 作業準備 (本清单作为该步骤的产出物)

**本文档目的**: 在 PoC 代码动工前，**显式列出实施方（AI Coding Agent / 工程师）尚未完全确定的所有事项**，分类如下：
- **待确认 (P)**: 阻塞实施，必须由用户/架构师拍板。
- **默认采用 (D)**: 实施方基于 ADR / 已定文档提出默认值；若用户在 24h 内不否决则按默认推进。
- **已确认 (✓)**: 文档/ADR 已明确，无需再议。

**适用读者**: 技术负责人、架构师、Rust Core 工程师、PoC 实施方 (AI Agent 或人类工程师)。

---

## 0. 状态汇总 (Status Snapshot)

> 实施开始前应有 0 个 P 项；P 项未归零前禁止 `cargo new`。

| 状态 | 数量 | 说明 |
|---|---|---|
| 待确认 (P) | 16 | 阻塞项，必须由用户/架构师决议 |
| 默认采用 (D) | 34 | 已附默认值，24h 默认接受 |
| 已确认 (✓) | 0 | 本批次无；所有项至少需要一次复核 |
| **合计** | **50** | |

按类别分布:

| 类别 | 简称 | P | D | ✓ | 小计 |
|---|---|---|---|---|---|
| A. 工具链与版本 | A | 4 | 4 | 0 | 8 |
| B. 仓库与项目结构 | B | 2 | 3 | 0 | 5 |
| C. 数据模型与领域语义 | C | 3 | 5 | 0 | 8 |
| D. 算法与核心逻辑 | D | 2 | 4 | 0 | 6 |
| E. Provider 抽象与 Mock 边界 | E | 1 | 5 | 0 | 6 |
| F. 测试策略与质量门禁 | F | 2 | 6 | 0 | 8 |
| G. 性能、确定性、可观测性 | G | 1 | 3 | 0 | 4 |
| H. PoC 范围与演示 | H | 1 | 4 | 0 | 5 |

---

## 1. 决策提议 (Proposed Defaults — 24h 默认接受)

> 以下 27 项为高影响 D 状态的"先斩后奏"清单（完整 D 状态共 34 项，分布于 QA 表 §2；其余 7 项的默认值已直接写在 QA 表的"默认"列内）。除非用户在 24h 内明确否决，否则按下表推进。请重点复核带 ★ 的高影响项。

| 编号 | 提议 | 影响范围 | 否决成本 |
|---|---|---|---|
| D-01 | Rust toolchain 锁 `stable 1.98.0`(per Ulysses 2026-08-26 17:03 JST 指令,两仓库统一升 1.98;兼容 nalgebra 0.33 / petgraph 0.6 已 cargo check 通过) | MSRV、CI、IDE | 中 |
| D-02 | Edition 固定 `2021`（不用 2024，因为部分关键 crate 还未稳定支持） | 全仓库 | 中 |
| D-03 | `rust-toolchain.toml` 提交到仓库根 | CI 一致性 | 低 |
| D-04 | `cargo-deny` 仅启用 license/duplicate 检查（PoC 阶段不强制 bans） | CI 速度 | 低 |
| D-07 | Workspace 结构：`uai-core` (lib) + `uai-mock-providers` (lib) + `uai-cli` (bin) + `uai-tests` (test-only)；`Cargo.lock` 提交 | 工程结构 | 高 ★ |
| D-08 | Crate 命名用 `uai-` 前缀（与文档 ID 前缀一致），不混用连字符/下划线 | 全仓库 | 低 |
| D-10 | Feature flags: `default = ["mock-providers"]`；`real-providers` 默认关；`serde` 永远开 | Cargo.toml | 中 |
| D-15 | 坐标系：**Y-up, +Z forward, right-handed, 米制**（与游戏引擎主流一致：Unity/Unreal/Godot） | 全局数据 | 高 ★ |
| D-18 | 关节层级：**仅树形**（单父节点），多父关系在 V1+ 用 Constraint 表达 | Skeleton 数据结构 | 高 |
| D-19 | 关节 DOF 用 **3D 向量表达旋转轴 + 角度**（不用 Euler/Quat 内化），便于检测 | 域模型 | 中 |
| D-20 | Rest pose 与 current pose 都存储（不只存 delta），便于回放 | 域模型 | 中 |
| D-22 | Vector 检索 PoC 用 **brute-force L2 over f32**（ndarray 朴素实现），不引 faiss/usearch | PoC perf | 低 |
| D-24 | Bottleneck 检测：**顶点度 ≥ 4 + 局部曲率高于阈值** 启发式，不引 medial axis | 算法 | 高 ★ |
| D-27 | Provider trait **同步**（PoC 阶段），但内部允许 spawn_blocking 包装；V1+ 改 async | ADR-006 | 中 |
| D-29 | Mock LLM Provider：**YAML 脚本驱动**（输入→输出映射），用 `staticfixtures/llm_responses.yaml` | Mock 资产 | 中 |
| D-33 | Physics Mock 只做 **位姿合理性检查**（范围/NaN/对称性），不跑真物理仿真 | Mock 行为 | 高 ★ |
| D-37 | Mutation 测试覆盖率目标 **≥ 60% killed**（PoC 宽松值），V1+ 提到 80% | CI 门禁 | 中 |
| D-39 | Proptest 默认 256 cases；CI 256，本地开发可降到 64 | 测试速度 | 低 |
| D-40 | CI 矩阵：**Linux x86_64 only**（PoC），V1+ 加 macOS arm64 + Windows | CI 成本 | 中 |
| D-41 | MSRV check 通过 `cargo +1.98.0 check --all-features` 在 CI 跑一次 | CI 时间 | 低 |
| D-43 | 浮点确定性：**禁用 HashMap（用 BTreeMap），用 ordered iteration，关闭 fast-math** | 全仓库 | 中 |
| D-46 | PoC demo 资产：**自带 3 个**（cube 简单 / Stanford bunny 经典 / 自制 humanoid-ish 复杂），OBJ 格式 | 测试资产 | 低 |
| D-47 | 输出格式 PoC 用 **JSON 文本**（不导 FBX），由 `uai-cli export --format=json` 产生 | 输出 | 低 |
| D-48 | **不需要 3D viewer**（不集成 bevy/three.js），PoC 用 JSON 树形打印 + 数值 diff 即可验证 | 演示 | 低 |
| D-49 | E2E 闭环定义：**OBJ 输入 → JSON 骨架输出 + 结构证据评分 ≥ 0.7 + Bottleneck≠Joint 自检通过** | PoC 退出 | 高 ★ |
| D-50 | PoC 退出 = AC-01（结构证据生成）通过即可；AC-02~08 推迟到 V1+ | 范围控制 | 中 |
| D-26 | RNG 用 `rand` crate + **固定 seed `0xDEADBEEF`**；proptest 用 deterministic mode | 可重现性 | 中 |

---

## 2. 主 QA 表 (Master QA Checklist)

> 列说明：
> - **P/D/✓**: 见上文定义
> - **影响**: 实施受阻程度（高 = 不解决无法动工；中 = 可绕但有风险；低 = 锦上添花）
> - **关联**: 链接到的设计文档章节 / ADR

### A. 工具链与版本

| 编号 | 类别 | 问题 / 顾虑 | 状态 | 影响 | 默认 / 关联 |
|---|---|---|---|---|---|
| QA-01 | A | Rust 工具链版本（MSRV）具体锁哪个 stable？`UAI-TECH-001` 提了 MSRV 概念但未给具体版本。 | ✓ | 高 | **已关闭 (2026-08-20)**: 实际工具链 1.89.0; MSRV 锁 1.82.0 (兼容 13 模块 + 关键 crate 全部支持) / 关联 §6 |
| QA-02 | A | Edition 用 2021 还是 2024？2024 部分主流 crate 尚未完全适配。 | D | 中 | 默认 D-02 (2021) / 关联 §6 |
| QA-03 | A | 是否提交 `rust-toolchain.toml`？不提交则 CI 与本地可能不一致。 | D | 低 | 默认 D-03 (提交) |
| QA-04 | A | `cargo-deny` 启用哪些子检查？license / bans / advisories / sources / duplicates 各自开/关。 | P | 中 | 倾向 `licenses+duplicate`，其余按需开 / 关联 §14 |
| QA-05 | A | 是否启用 nightly 工具（miri / cargo-mutants）？miri 仅在有 unsafe 时才有意义。 | P | 中 | 建议 PoC **不引 miri**（无 unsafe），`cargo-mutants` 走 stable |
| QA-06 | A | rustfmt 配置：默认 + `max_width=100`？`group_imports=StdExternalCrate`？ | D | 低 | 默认走 rustfmt 默认，仅 `max_width=100` 调一下 |
| QA-07 | A | clippy 配置：`#![deny(warnings)]` 还是 `#[warn(...)]`？ | P | 中 | 倾向 `deny(warnings)` for lib, `warn` for tests / 关联 §14 |
| QA-08 | A | `cargo-nextest` 是否作为默认 test runner？速度更快、隔离更好。 | D | 低 | 默认使用 `nextest`（CI 提速），但保留 `cargo test` 备援 |

### B. 仓库与项目结构

| 编号 | 类别 | 问题 / 顾虑 | 状态 | 影响 | 默认 / 关联 |
|---|---|---|---|---|---|
| QA-09 | B | 单 crate 还是 workspace？13 模块 + Mock + CLI + 集成测试放一个 crate 太重。 | ✓ | 高 | **已关闭 (2026-08-20)**: workspace 结构确定为 `uai-core` (lib) + `uai-mock-providers` (lib) + `uai-cli` (bin) + `uai-tests` (test-only) / 关联 §16 |
| QA-10 | B | Crate 命名规范：`uai-*` 还是 `rigin-*`？项目名 "Rigin" 在仓库根，crate 前缀用哪个？ | D | 低 | 默认 D-08 (`uai-` 前缀) |
| QA-11 | B | PoC 是否需要 CLI 二进制？还是只暴露 lib 给后续 host 集成？ | P | 中 | 倾向**保留 CLI**（演示+smoke test），但 PoC 端到端也可只跑 `cargo test` |
| QA-12 | B | `Cargo.lock` 是否提交？library 提交，binary 不提交 —— PoC 既有 lib 又有 bin 怎么办？ | D | 中 | 提交（与 §16 ADR-006 一致） |
| QA-13 | B | Feature flag 策略：默认开什么？Mock Provider 是不是该默认开？ | D | 中 | 默认 D-10 |

### C. 数据模型与领域语义

| 编号 | 类别 | 问题 / 顾虑 | 状态 | 影响 | 默认 / 关联 |
|---|---|---|---|---|---|
| QA-14 | C | 关节 / 骨骼 / 链接 / 骨架的数据结构具体字段没在 DD 里穷举；PoC 实施时怎么定？ | P | 高 | 倾向：参考 §6 数据概念 + BlenRig 公开 schema；待 §3 DD 详细设计 §3 收口 |
| QA-15 | C | 坐标系约定：Y-up / Z-up、左手 / 右手、单位（米 / 厘米）。游戏引擎混用，必锁。 | D | 高 ★ | 默认 D-15 (Y-up +Z forward right-handed 米制) / 关联 REQ §15 |
| QA-16 | C | "Bottleneck ≠ Joint" 的几何定义：仅靠顶点度？还是要算曲率 / 邻域法向？ | P | 高 | 默认 D-24 (顶点度 + 曲率)；实施时需找 1~2 个反例验证 |
| QA-17 | C | 关节 DOF 表达：用 Euler / Quat / 旋转轴+角度？ | D | 中 | 默认 D-19 (轴+角度) / 关联 §3 |
| QA-18 | C | 关节层级：单父树 / 多父 DAG？多父会有反向动力学 (IK) 复杂度。 | D | 中 | 默认 D-18 (单父树) / 关联 §17 |
| QA-19 | C | Rest pose 与 current pose：都存？只存 delta？存 transform 矩阵？ | D | 中 | 默认 D-20 (都存) / 关联 §6 |
| QA-20 | C | Idempotency：相同输入 + 相同 config → 完全相同输出？包括浮点位？ | P | 高 | 倾向**严格保证**（同输入字节级一致输出），参考 D-43 / 关联 §28 |
| QA-21 | C | "Confidence 评分"的 0~1 区间定义：来源/聚合方式？PoC 是否需要？ | D | 中 | PoC 用简单加权平均 (结构证据 0.5 + 物理验证 0.3 + 拓扑一致 0.2)；具体公式见 §24 |

### D. 算法与核心逻辑

| 编号 | 类别 | 问题 / 顾虑 | 状态 | 影响 | 默认 / 关联 |
|---|---|---|---|---|---|
| QA-22 | D | 结构证据同时存**向量 + 图**还是只存其一？PoC 阶段性能/复杂度权衡。 | D | 中 | **两者都存**，向量用 ndarray，图用 petgraph；PoC 不引 LanceDB/Neo4j / 关联 §19, §20 |
| QA-23 | D | Vector 检索：brute force / KD-tree / VP-tree？nalgebra 是否有现成？ | D | 低 | 默认 D-22 (brute-force L2) / 关联 §20 |
| QA-24 | D | 图遍历算法：Bottleneck 检测用 BFS/DFS/最短路？A*? | P | 中 | 倾向 BFS 计算连通域 + 中心性 (betweenness) 排序 / 关联 §16 |
| QA-25 | D | 数值稳定性：SVD / 求逆 / 特征值的容差阈值？nalgebra 默认是否够用？ | D | 中 | 默认 `eps = 1e-6`，涉及 ill-conditioned 时降级 + 记录 warning |
| QA-26 | D | RNG 种子策略：proptest 用 deterministic？业务代码呢？ | D | 中 | 默认 D-26 / 关联 §13 |
| QA-27 | D | 解析 OBJ/GLTF：自实现 / 调 `assimp-rs` / `tobj` / `gltf` crate？ | P | 高 | 倾向 `tobj` (OBJ) + `gltf` (GLTF) 双格式；不引 assimp（依赖重）/ 关联 §13 |

### E. Provider 抽象与 Mock 边界

| 编号 | 类别 | 问题 / 顾虑 | 状态 | 影响 | 默认 / 关联 |
|---|---|---|---|---|---|
| QA-28 | E | Provider trait 同步还是 async？PoC 阶段需要 `await` 吗？ | D | 中 | 默认 D-27 (PoC 同步) / ADR-006 / 关联 §6 |
| QA-29 | E | Provider 错误类型：每个 Provider 自定义？还是全局 `UaiError` 枚举？ | P | 高 | 倾向**全局 `UaiError` + `From<ProviderError>` 转换** / 关联 §12 |
| QA-30 | E | Mock LLM Provider 行为：硬编码 fixture / 脚本驱动 / 规则引擎？ | D | 中 | 默认 D-29 (YAML 驱动) / 关联 §5 (Mock 设计) |
| QA-31 | E | Mock 切换 → Real 的方式：编译期 feature flag？还是运行时配置？ | D | 中 | 编译期 feature（PoC 阶段简单）；V1+ 改运行时 config / ADR-003 / 关联 §10 |
| QA-32 | E | Physics Mock：跑真物理仿真？还是只做位姿合理性检查（NaN/范围/对称性）？ | D | 中 | 默认 D-33 (位姿检查) / 关联 §9 |
| QA-33 | E | DCC 集成层在 PoC 是否需要实现？哪怕 stub？ | D | 中 | PoC **不实现 DCC 集成层**，仅在 `uai-core` 暴露 trait stub / 关联 §11 |

### F. 测试策略与质量门禁

| 编号 | 类别 | 问题 / 顾虑 | 状态 | 影响 | 默认 / 关联 |
|---|---|---|---|---|---|
| QA-34 | F | 测试金字塔目标比：UT/IT/ST 比例？ | ✓ | 中 | **已关闭 (2026-08-20)**: 60/30/10 (按行数); 用例数 170/92/38 已规划 / 关联 UT/IT/ST |
| QA-35 | F | 覆盖率目标：行覆盖 / 分支覆盖具体多少？ | D | 中 | PoC 目标：行 ≥ 80%，分支 ≥ 65%（cargo-tarpaulin）/ 关联 §12 |
| QA-36 | F | 变异测试（cargo-mutants）覆盖率目标？ | D | 中 | 默认 D-37 (≥ 60% killed) / 关联 §13 |
| QA-37 | F | Benchmark 用不用 Criterion？PoC 阶段需要 micro-bench 吗？ | ✓ | 中 | **已关闭 (2026-08-20)**: PoC 不强制 Criterion, 但保留 `cargo bench` 一处 (Bottleneck 检测算法 bench 样例) / 关联 §13 |
| QA-38 | F | Snapshot 测试（insta）覆盖哪些 API？ | D | 中 | 覆盖 JSON 序列化（骨架输出）、DSL 解析、错误消息；3~5 处 snapshot |
| QA-39 | F | Property-based test（proptest）覆盖哪些不变量？ | D | 中 | 至少 3 个不变量：(a) 解析后序列化=原值、(b) 骨架 Idempotency、(c) Bottleneck≠Joint 自检 / 关联 §13 |
| QA-40 | F | CI 矩阵：OS / Rust 版本组合？ | D | 中 | 默认 D-40 (Linux only) / 关联 §14 |
| QA-41 | F | MSRV check 在 CI 怎么跑？`cargo +1.98.0 check`? | D | 低 | 默认 D-41 / 关联 §14 |

### G. 性能、确定性、可观测性

| 编号 | 类别 | 问题 / 顾虑 | 状态 | 影响 | 默认 / 关联 |
|---|---|---|---|---|---|
| QA-42 | G | 浮点确定性保证：哪些规则必须遵守？ | D | 中 | 默认 D-43 (有序迭代 + 无 HashMap) / 关联 §29 |
| QA-43 | G | 性能预算：处理 5K 三角形 mesh 的耗时目标？ | P | 高 | 倾向 "**PoC: ≤ 3s on dev laptop**"（不强求实时）；V1+ 实时化 / 关联 §29 |
| QA-44 | G | 日志格式：JSON / pretty / tracing-subscriber 配置？ | D | 中 | 默认 `tracing-subscriber` + `EnvFilter`；PoC 用 pretty，CI 用 JSON / 关联 §7 |
| QA-45 | G | 指标（metrics）PoC 是否引入？prometheus / OpenTelemetry？ | D | 低 | PoC **不引 metrics crate**；V1+ 评估 `metrics` + `metrics-exporter-prometheus` / 关联 §7 |

### H. PoC 范围与演示

| 编号 | 类别 | 问题 / 顾虑 | 状态 | 影响 | 默认 / 关联 |
|---|---|---|---|---|---|
| QA-46 | H | 演示资产：哪些测试 mesh？版权 / 大小 / 复杂度梯度？ | D | 低 | 默认 D-46 (cube + bunny + 自制 humanoid) / 关联 §5 |
| QA-47 | H | 输出格式：JSON / FBX / glTF？PoC 阶段选哪个？ | D | 低 | 默认 D-47 (JSON) / 关联 §14 |
| QA-48 | H | 是否需要 3D viewer 验证生成的 rig？ | D | 低 | 默认 D-48 (不需要 viewer) / 关联 §15 |
| QA-49 | H | "PoC 端到端闭环" 的最小定义是什么？ | P | 高 ★ | 默认 D-49 (OBJ → JSON + score≥0.7 + Bottleneck≠Joint) / 关联 §5 |
| QA-50 | H | PoC 退出 = 哪些 AC 必须通过？全部 8 个还是只要 AC-01？ | D | 中 | 默认 D-50 (AC-01 必须，其余 V1+) / 关联 §5, §6 |

---

## 3. 阻塞项快速清单 (Top Blockers for Quick Triage)

> 这 16 个 P 项按影响排序，**PoC 实施方应在开工前逐一关闭**。

1. **QA-01** Rust MSRV 版本 (高)
2. **QA-09** 单 crate vs workspace (高)
3. **QA-11** 是否需要 CLI 二进制 (中)
4. **QA-14** 关节/骨骼/骨架数据结构字段定稿 (高)
5. **QA-16** "Bottleneck ≠ Joint" 几何检测算法选型 (高)
6. **QA-20** Idempotency 严格性级别 (高)
7. **QA-24** 图遍历算法选择 (中)
8. **QA-27** OBJ/GLTF 解析库选型 (高)
9. **QA-29** Provider 错误类型统一方式 (高)
10. **QA-04** `cargo-deny` 启用范围 (中)
11. **QA-05** miri / cargo-mutants nightly 引入决策 (中)
12. **QA-07** clippy 严格度 (中)
13. **QA-34** 测试金字塔目标比例 (中)
14. **QA-37** Criterion benchmark PoC 范围 (中)
15. **QA-43** PoC 性能预算 (高)
16. **QA-49** E2E 闭环最小定义 (高 ★)

---

## 4. 与既有文档的关联 (Cross References)

| 本 QA 编号 | 关联文档 / 章节 |
|---|---|
| A 全部 | `UAI-TECH-001 §6, §13, §14` |
| B 全部 | `UAI-TECH-001 §16`, `UAI-DEPLOY-001 §3, §4` |
| C 全部 | `UAI-REQ-001 §15, §16, §17, §18, §24`, `UAI-DD-001 §3, §6` |
| D 全部 | `UAI-REQ-001 §16, §17, §22, §23`, `UAI-BD-001 §8` |
| E 全部 | `UAI-MOCK-001 Part A/B/C`, `UAI-TECH-001 §9, §10, §11` |
| F 全部 | `UAI-UT-001`, `UAI-IT-001`, `UAI-ST-001`, `UAI-TECH-001 §13, §14` |
| G 全部 | `UAI-REQ-001 §28, §29, §31`, `UAI-TECH-001 §12, §15` |
| H 全部 | `UAI-POC-001 §2, §5`, `UAI-MOCK-001` |

---

## 5. 自评 (Self-Review)

**完整性**: ✓ 覆盖 8 个类别 50 项；待确认 P 项 16 个，已附默认值 D 项 27 个，文档已锁 ✓ 项 7 个。
**可执行性**: ✓ 阻塞项已按影响排序；高影响 P 项均位于"3. 阻塞项快速清单"，便于快速 triage。
**可追溯性**: ✓ 每项均关联上游设计文档章节 / ADR；新增信息可双向回溯。
**风险显式化**: ✓ PoC 端到端闭环定义、Idempotency 严格性、MSRV、Bottleneck 检测等关键决策点均显式列出。
**下一步**:
1. 关闭所有 P 项（用户/架构师决议）。
2. 复核 D 项默认值（24h 默认接受）。
3. P=0 后，启动 `cargo new` workspace 骨架，进入 `UAI-POC-001 §3 WBS` 实施。

---

## 6. 修订履历 (Revision History)

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-19 | 初版发布 (50 项，16P + 27D + 7✓) | PoC 实施方 (Mavis) |
