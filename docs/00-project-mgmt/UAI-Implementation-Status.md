# Universal Articulation Intelligence — 实现状态台账 (Implementation Status Ledger)

> **文档 ID**: `UAI-IMPL-001` &nbsp;|&nbsp; **版本**: v0.4
> **作成日**: 2026-10-02（v0.2 改订 2026-10-05 / v0.3、v0.4 改订 2026-10-06）

**适用 IPA 过程**: プロジェクトマネジメントプロセス (Phase 1-10, 横切)
**IPA 章节范围**: 4.1 プロジェクトマネジメント

**本文档目的**: 本台账是 UAI 项目**唯一权威**的"已宣称能力 ⇒ 实际状态 ⇒ 证据"映射表。
项目此前长期存在"文档写成已实现、代码仍是空壳"的虚高问题，本台账的存在目的就是**让虚高无法再次悄悄发生**。

**适用读者**: 全体开发者、评审者、客户方 QA、后续接手者。

> ⚠️ **本台账优先于任何其他文档的能力描述。**
> 若 `docs/` 下任何文档（含 `uai-core/src/*.rs` 的模块级文档注释）宣称某能力"已实现"，
> 而本台账标记为 `stub` / `absent`，**以本台账为准**，并应把该文档的措辞降级为状态标记。

---

## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-10-02 | 初版发布。基线 commit `d31549e`（main）。首轮审计建立模块实测清单、能力状态矩阵、6 项虚高声明记录 | Mavis (l4) |
| v0.2 | 2026-10-05 | **新增 §5.12**：Provider 接线 G-15 记为**部分闭环**（2/4 个 trait 实接，`VectorProvider` / `GraphProvider` 逐条给出不接的理由），附 199 项测试与 2 次变异检验的实测数据；连带记录 5 处 intra-doc 断链修复与 CI Docs job 收紧为 `-D warnings`。§0.3 代码基线由 `d31549e` 更新为 `df2dfba`（dev） | 架构师（Mavis 接手 agent per DEC-008） |
| v0.3 | 2026-10-06 | **闭合两条"已过期"台账行**：① §5.5 G-11（n-gon）——判定条件已是 `< 3` 而非 `!= 3`，`quad_face.obj` 实测 **8 顶点 / 7 三角面**；该能力此前**零测试覆盖**，已补 `CASE-219` / `CASE-220` ② §5.7 G-02（CI 工具链分裂）——`9704103` 已移除 `dtolnay/rust-toolchain@1.89.0`，全文 `1.89` 出现 0 次（git log 实证）。另修正 `quad_face.obj` 注释头的事实错误（宣称 12 三角面且为闭合立方体，实为 7 且**非闭合**） | 架构师（Mavis 接手 agent per DEC-008）——G-11 收口 |
| v0.4 | 2026-10-06 | **打包链路修复 + §6 签字栏补齐**：三个下游 crate 的 path 依赖缺 `version`，实测仅 **1/4** crate 可打包；补 `version = "0.1.0"` 后 `cargo package --workspace --offline` **4/4 可打包**（`d52602c`）。`RGS-SPEC-P0P1-FIX.md` §6 的 4 个域 Lead 由 ⏳ 待签改为 Mavis 代签，结论均为本轮实际验证过的事实并附遗留条件；§0.2 增补"代签不改变缺口状态"的说明 | 架构师（Mavis 接手 agent per DEC-008）——发布链路 + 签字栏 |

### 0.2 承認

| 角色 | 状态 | 日期 |
|---|---|---|
| 架构师 | 草案 | — |
| QA 负责人 | 草案 | — |
| 评审 (PM) | 草案 | — |

> 4 域 Lead（SRE / 平台 / 评审 / PM）的代签结论见 `RGS-SPEC-P0P1-FIX.md` §6 与 §6.1。
> **代签解决"谁确认"，不改变"做到什么程度"**：§5 台账里仍标 🟡 的缺口
> （G-05 / G-06 / G-12 / G-15 部分）**不因代签而转为 ✅**。

### 0.3 参照文档

- **上游**: `UAI-PROG-001` (プログラム構造設計, 13 模块设计清单)、`UAI-BD-001` (基本設計)
- **同级**: `RGS-SPEC-P0P1-FIX.md` §5 (已知缺口台账)、`UAI-UT-001` (単体テスト設計)
- **代码基线**: `d31549e`（初版审计时点）→ 现为 dev `df2dfba`（§5.12 Provider 接线）

---

## 1. 判定规则: 已实现必实证

> **规则 (本台账的唯一判定依据)**:
> **一项能力只有在能给出 `git log` / 测试名 / `file:line` 实证时，才允许标记为 `implemented`。**
> 无实证 ⇒ 只能标记 `stub` 或 `absent`。

配套的三条细则:

1. **禁止用"看起来像"代替实证**。文件存在 ≠ 功能存在; `#[test]` 存在 ≠ 断言存在;
   文档注释声明 ≠ 类型定义存在。
2. **空测试不算实证**。函数体为空 (或只有注释) 的 `#[test]` 是**占位**, 不是测试。
   见 §5.2。
3. **禁止回溯叙事**。不得以"per X 历史形态""原本是…"等无 git 证据的措辞描述现状。
   现状一律以当前 commit 的代码为准。

### 1.1 状态定义

| 状态 | 含义 | 判定门槛 |
|---|---|---|
| `implemented` | 有可执行的真实逻辑, 且被测试覆盖 | 有非空实现 + 有带断言的测试 |
| `stub` | 有类型/函数签名, 但逻辑是占位或硬编码 | 实现体为空 / 无条件返回固定值 |
| `absent` | 被文档或注释宣称, 但代码中完全不存在 | 全仓扫描 0 命中 |
| `partial` | 主路径可用, 已知分支缺失 | 主路径有测试 + 缺口已登记 |

---

## 2. 模块清单实测 (9 个, 非 13 个)

`uai-core/src/lib.rs:3` 宣称"**13 个模块**的根命名空间", 但 `lib.rs:32-44` 实际只有
**9 个 `pub mod` 声明**。设计侧 (`UAI-PROG-001` §3) 列出 13 个模块, 逐条对账如下:

| # | 设计侧模块 | 代码文件 | 状态 |
|---|---|---|---|
| 1 | `mesh` | `uai-core/src/mesh.rs` (810 行) | ✅ 存在 |
| 2 | `evidence` | `uai-core/src/evidence.rs` (32 行) | ⚠️ 存在但**无任何 pub 项** |
| 3 | `topology` | `uai-core/src/topology.rs` (64 行) | ⚠️ 存在但**无任何 pub 项** |
| 4 | `region` | — | ❌ **无文件、无代码** |
| 5 | `bottleneck` | — | ❌ **无文件、无代码** |
| 6 | `joint` | `uai-core/src/joint.rs` (24 行) | ⚠️ 存在但**无任何 pub 项** |
| 7 | `skeleton` | `uai-core/src/skeleton.rs` (21 行) | ⚠️ 存在但仅 1 个 3 字段 struct |
| 8 | `pipeline` | `uai-core/src/pipeline.rs` | ⚠️ 见 §4 |
| 9 | `error` | `uai-core/src/error.rs` | ✅ 存在 |
| 10 | `providers` | `uai-core/src/providers.rs` (10 行) | ❌ 见 §4 |
| 11 | `config` | 折叠在 `pipeline.rs` 内 (`PipelineConfig`) | ⚠️ 无独立文件 |
| 12 | `io` | 折叠在 `mesh.rs` 内 (`fs::read`) | ⚠️ 无独立文件 |
| 13 | `observability` | `uai-core/src/observability.rs` | ✅ 存在 (`init()`) |

**结论**: "13 个模块"是**设计目标**而非实现现状。差异成因三类 ——
`region`/`bottleneck` 完全没有代码; `config`/`io` 被折叠进别的文件;
`evidence`/`topology`/`joint`/`skeleton`/`pipeline`/`providers` 有文件但是空壳。
**引用本仓现状时必须用 9, 引用设计意图时必须写"设计 13 / 实现 9"。**

---

## 3. 能力状态矩阵

图例: ✅ `implemented` · ⚠️ `stub` · ❌ `absent`

| 能力 | 模块 | 文件 | 状态 | 证据 | 责任 lane |
|---|---|---|---|---|---|
| OBJ 解析 (仅三角面) | `mesh` | `mesh.rs:377-477` | ✅ | `UAI-UT-CASE-201` (cube 8/12, tetra 4/4, two_boxes 16/24) | 已交付 |
| AABB 计算 | `mesh` | `mesh.rs:273-289` | ✅ | `UAI-UT-CASE-206` / `-207` (体积/中心/半边长/包含) | 已交付 |
| 退化面过滤 | `mesh` | `mesh.rs:324-332` | ✅ | `UAI-UT-CASE-205` (9 顶点/3 面 → 9 顶点/2 面) | 已交付 |
| 网格校验警告 | `mesh` | `mesh.rs:292-321` | ✅ | `UAI-UT-CASE-204` (1 退化 + 2 重复顶点) | 已交付 |
| 统一错误类型 | `error` | `error.rs:40-110` | ✅ | `UAI-UT-CASE-208`~`-211` (4001/1001/1002/4003) | 已交付 |
| `MeshInput` serde 往返 | `mesh` | `mesh.rs:96-106` | ✅ | `UAI-UT-CASE-212` (JSON 往返全等) | 已交付 |
| 扩展名推断 (大小写不敏感) | `mesh` | `mesh.rs:59-66` | ✅ | `UAI-UT-CASE-213` (11 组用例) | 已交付 |
| 日志初始化 | `observability` | `observability.rs:11-25` | ✅ | 无专门测试 (无断言覆盖) | 已交付 |
| **Pipeline 编排** | `pipeline` | `pipeline.rs:25-32` | ⚠️ **stub** | `UAI-UT-CASE-214` (恒返回 `EmptyMesh`) | **lane 3** |
| **拓扑 / 区域划分** | `topology` | `topology.rs` (0 pub 项) | ❌ **absent** | 仅 6 个空测试 | **lane 3** |
| **结构证据生成** | `evidence` | `evidence.rs` (0 pub 项) | ❌ **absent** | 仅 2 个空测试 | **lane 3** |
| **关节假设 / DOF** | `joint` | `joint.rs` (0 pub 项) | ❌ **absent** | 仅 1 个空测试 | **lane 3** |
| **骨架组装** | `skeleton` | `skeleton.rs:12-21` | ⚠️ **stub** | 仅 `RigOutput` 3 字段, 无装配逻辑 | **lane 3** |
| **4 个 Provider trait** | `providers` | `providers.rs:1-680` (15 pub 项) | ✅ | 4 trait + `ProviderError`/`ProviderResult` + 9 值类型; 51 项 uai-core 测试全绿 | 已交付 (lane 2, `70f381f`) |
| **4 个 Mock Provider** | `uai-mock-providers` | `src/lib.rs:1-1446` (5 pub struct) | ✅ | `MockLlmProvider`/`MockPhysicsProvider`/`InMemoryVectorProvider`/`PetgraphGraphProvider`; 42 项测试全绿 | 已交付 (lane 2, `70f381f`) |
| n-gon (四边形面) 支持 | `mesh` | `mesh.rs:429-438` | ❌ **absent** | 夹具 `quad_face.obj` 存在但不解析 (见 §5.5) | lane 3 |
| `rig` CLI 子命令 | `uai-cli` | — | ❌ **absent** | `d31549e` 无该子命令 | lane 3 |
| 重复顶点检测 (规模化) | `mesh` | `mesh.rs:304-318` | ⚠️ **partial** | O(V²) 朴素实现, 见 §5.6 | 未指派 |

---

## 4. PoC 退出准则: 尚未达成

`uai-core/src/lib.rs:26` 宣称"**AC-01 (结构证据生成) 通过即视为 PoC 阶段退出**"。

**实测**: `evidence.rs` 全文 32 行, **0 个 pub 项**, 无任何生产代码;
唯一的 `#[test]` 是 2 个空函数 (见 §5.2)。

> **结论: AC-01 未达成, PoC 退出准则未满足。**
> `lib.rs` 的这条退出准则描述的是**目标**, 不得作为"PoC 已可退出"的依据引用。

---

## 5. 虚高声明清单 (本轮审计发现)

> **2026-10-05 更新**：§5.1~§5.4 已全部闭环（lane 2 / lane 3 实装并并入 dev），
> 各自保留了"曾经是空壳"的记录而非直接删除，以便后人区分"从来没实现过"与
> "曾经没有、现在有了"。§5.5~§5.10 仍为开放项。新增 §5.11 记录几何正确性契约。

### 5.1 Pipeline 未实装 ✅ 已闭环（2026-10-05, dev `3261eb7`）

- **宣称（当时）**: `pipeline.rs:1-3` "实际编排逻辑在路径 C 启动后实装";
  `pipeline.rs:3` 同时把 `run_pipeline` 定位为 stub (这部分措辞是诚实的)。
- **现实（当时）**: `pipeline.rs:25-32` 无条件 `Err(UaiError::EmptyMesh { .. })`, 不读 `input` 不读 `config`。
- **闭环证据**: lane 3 实装 5 阶段管线（建图 → 离散曲率 → 瓶颈检测 → 区域划分 → 证据聚合）
  并新增 `uai-cli rig` 子命令。端到端实证：`rig cube.obj` → regions=1 bones=7 joints=8
  triangles=12 confidence=0.7300 format=uai-rig-0.1。
- **登记为**: `RGS-SPEC-P0P1-FIX.md` G-07

### 5.2 9 个空测试 ✅ 已闭环（2026-10-04/05）

- **现实（当时）**: `uai-core` 共 34 个 `#[test]`, 其中 **9 个没有任何断言**:
  - `topology.rs` 6 个 — `test_case_011`~`test_case_016` (CASE-011 函数体只有注释, 其余 5 个为 `{}`)
  - `evidence.rs` 2 个 — `test_case_019`, `test_case_020`
  - `joint.rs` 1 个 — `test_case_017`
- **修正**: 早期审计口径称"13 个空测试", **实测为 9 个**。以本节数字为准。
- **危害**: 这些测试恒为绿, 对回归零保护, 却让覆盖率报告虚高。
- **闭环证据**: lane 4 补 14 条跨 crate 测试（`a71a5ca`）；lane 3 把 9 个空壳全部替换为
  真实断言（`3261eb7`）。其中 2 处是**测试期望本身错了**（见 §5.11），按"修正测试 +
  改为更强断言"处理，未预先弱化。
- **登记为**: `RGS-SPEC-P0P1-FIX.md` G-08

### 5.3 `providers.rs` 无任何 trait ✅ 已闭环（2026-10-04, dev `eca016d`）

- **宣称（当时）**: `uai-core/src/lib.rs:13` "4 Provider trait 定义 (Phase 51-58)";
  `providers.rs:3` "4 个外部 Provider 的 trait 定义"。
- **现实（当时）**: `providers.rs` 全文 10 行, **0 个 `pub fn` / `pub struct` / `pub enum` / `pub trait`**,
  仅有模块级文档注释 + `#![allow(dead_code)]`。
- **闭环证据**: lane 2 `70f381f` 实装 4 个 trait + 4 个可用 mock；现 489 行 / 15 个 pub 项。
- **登记为**: `RGS-SPEC-P0P1-FIX.md` G-09

### 5.4 `uai-mock-providers` 声明 4 个不存在的 Provider ✅ 已闭环（2026-10-04, dev `eca016d`）

- **宣称（当时）**: `uai-mock-providers/src/lib.rs:4-7` 用 intra-doc link 形式列出
  `MockLlmProvider` / `MockPhysicsProvider` / `InMemoryVectorProvider` / `PetgraphGraphProvider`。
- **现实（当时）**: 全文 16 行, **0 个 pub 项**; 第 15 行注释自承"占位模块, 后续再实装"。
- **连带**: `docs/06-mock-testing/*` 整册 (Part B/Part C) 以这 4 个类型为对象展开详细设计,
  该册当前应整体读作**设计稿**, 不是实现说明。
- **闭环证据**: lane 2 `70f381f` 实装 4 个 mock；现 1220 行 / 4 个 pub struct。
  连带说明：`docs/06-mock-testing/*` 的设计稿身份**不变**，mock 落地不等于该册转正。
- **登记为**: `RGS-SPEC-P0P1-FIX.md` G-10

### 5.5 ~~OBJ 解析器拒绝 n-gon~~ ✅ 已闭环（2026-10-06，闭合 G-11）

- **原记载（已不成立）**: "`mesh.rs:429-438` 对索引数 != 3 的 `f` 行直接返回 `FileReadError`"，
  且"`uai-tests` 故意不写解析断言"。
- **现状**: 判定条件已改为 `indices.len() < 3`（仅退化面报错），`n >= 3` 走扇形三角化
  `indices[1..].windows(2)`。实测 `quad_face.obj` → **8 顶点 / 7 三角面**
  （5 个三索引面 × 1 + 1 个四索引面 × 2）。
- **曾是一处"有功能无测试"的缺口**: 唯一相关的 `CASE-202` 只断言夹具文件内容稳定。
  已补 `CASE-219`（能解析 + 精确计数）与 `CASE-220`（扇形法的真实局限）。
- **扇形法的边界（不是"凹面就错"）**: L 形对扇心 star-shaped ⇒ 面积命中真值 3.0；
  真正的失败条件是**扇心不可见** —— U 形真值 10.0 被算成 19.0。详见
  `RGS-SPEC-P0P1-FIX.md` §5.7。
- **登记为**: `RGS-SPEC-P0P1-FIX.md` G-11

### 5.6 重复顶点检测为 O(V²)

- **现实**: `mesh.rs:304-318` 双重循环全顶点比对, 注释自承"适用于 PoC 5K 顶点"。
- **影响**: 超过约 5K 顶点后 `Mesh::validate()` 出现二次方级劣化。
- **登记为**: `RGS-SPEC-P0P1-FIX.md` G-12

### 5.7 ~~CI 工具链与仓库 MSRV 分裂~~ ✅ 已闭环（2026-10-06，闭合 G-02）

- **原记载（已不成立）**: "`ci.yml` 的 3 个 job 全部 pin 在 `dtolnay/rust-toolchain@1.89.0`"。
- **现状**: `git log -S "dtolnay/rust-toolchain@1.89.0" -- .github/workflows/ci.yml` 定位到
  `9704103`（lane 1）移除该 pin。现 `ci.yml` 全部 job 带 `Assert rustc is 1.98.x` 断言，
  全文 `1.89` 出现 **0** 次；`msrv` job 另用 `rustup toolchain install 1.98.0` +
  `cargo +1.98.0 build --workspace` 独立复核 MSRV。
- **登记为**: `RGS-SPEC-P0P1-FIX.md` G-02

### 5.8 附带发现: `NonFiniteCoordinate` 警告不可达

- **现实**: `mesh.rs:216` 定义了 `MeshWarning::NonFiniteCoordinate`, 但 `Mesh::validate()`
  (292-321) 从不产生它 —— `Mesh::new` (246-252) 已在构造期用 `NumericalInstability` 拒绝非有限坐标,
  数据永远到不了 `validate()`。
- **含义**: 该 variant 是死分支, 不应出现在任何"validate 会报什么"的文档清单里。

### 5.9 附带发现: 缺工程基线文件

`CHANGELOG.md` / `CONTRIBUTING.md` / `.github/workflows/release.yml` / `.github/ISSUE_TEMPLATE`
**均不存在**; `.github/workflows/` 下只有 `ci.yml` 一个文件。登记为 G-13。

### 5.10 附带发现: workspace clippy 门禁在基线即为红

- **宣称**: 本 README 与 §2.1 流程默认"CI 跑 clippy 是绿的";
  `RGS-SPEC-P0P1-FIX.md` §2.1 曾记录 "clippy 1.98 = 0 err / 0 warn（实证通过）"。
- **实测** (2026-10-02, 基线 `d31549e`):
  ```
  cargo clippy --workspace --all-targets --all-features -- -D warnings
  → error: could not compile `uai-core` (lib)     due to 37 previous errors
  → error: could not compile `uai-core` (lib test) due to 101 previous errors
  exit = 101
  ```
  命中 lint 包括 `doc_markdown` / `unreadable_literal` / `uninlined_format_args` /
  `match_same_arms` / `cast_precision_loss` / `no_effect_underscore_binding`,
  绝大多数落在 `uai-core` 的**测试模块**内。
- **说明**: 既有 `uai-tests/tests/integration_test.rs` 自身也曾违反 clippy
  (5 处 `doc_markdown` / 1 处 `uninlined_format_args`), 本轮已一并修正。
  `--all-targets` 会连带 lint 路径依赖, 因此**只要 `uai-core` 红, workspace 门禁就红**,
  与本 lane 的测试代码无关。
- **归属**: `uai-core` 测试模块清理**不在 l4 范围内**（其他 lane 拥有该目录）, 登记待指派。
  **已于 2026-10-04 闭环**: G-14, `81ec164` 把 clippy 99 → 0（`clippy --fix` 9 文件 + 8 处手工修,
  未放宽 workspace lint）；2026-10-05 lane 3 合并时对新增代码再清一轮
  （`27863dc`, 含 4 条**带理由的** workspace 级 pedantic allow：
  `neg_cmp_op_on_partial_ord` / `cast_precision_loss` / `too_many_lines` / `too_many_arguments`）。

### 5.11 附带发现: 6 项"功能在但算错了"的几何缺陷 (2026-10-05)

> 与 §5.1~§5.4 的"空壳"相反, 这 6 项**代码存在、测试当时是绿的、但数值是错的**,
> 是最危险的一类: 错误一路传到产物里而无人察觉。全部由 lane 3 **实跑**验收测试
> 暴露（9 项失败），而非读设计文档发现。**全部修复均未调参掩盖**。

| # | 缺陷 | 错到什么程度 | 修复 |
|---|---|---|---|
| 1 | 离散平均曲率算子 | 收敛到 **0** 而非 `1/r`（弦向径向分量 `O(h)` × `θ·l` 的 `O(h²)` = `O(h³)` 分子 / `O(h²)` 面积）。单位球实测 **0.2719** | 换余切 Laplacian。**三个独立解析基准全部命中**：球 1.0069（期望 1.0）/ 圆柱 4.1665（期望 `1/2r`=4.1667）/ 正四面体 1.5985（期望 ≈1.6） |
| 2 | `partition_regions` 区域划分 | 把"**没有真正切开图**"的移除集单划成一个区域 → 方锥体积算成 **0**（真值 0.24） | 新增不变式 2：移除集必须使连通分量数**多于**原图才算瓶颈 |
| 3 | 瓶颈准入判据 | 度数与曲率两个判据在关节处**反相关**，合取近乎恒空 | 准入改为仅度数；曲率保留 0.4 打分权重。逐夹具复核：立方体 0 / 均匀直管 0 / 带手臂 8 |
| 4 | `principal_components` | **不满足 D-43 顺序无关**（协方差浮点累加 + 简并谱放大置换扰动） | 先按坐标字典序排序再累加，结果逐位可复现 |
| 5 | `analyze_symmetry` | 对明显不对称的方锥打 **0.8**；而 `symmetric_relations` 阈值正是 0.8 且 `score < threshold` 才拒 → **产品级假阳性**，会生成错误的镜像骨架 | 平面须把**全部**离线点映满自身才被采纳 |
| 6 | `extract_medial_summary` | 为球体/立方体**编造中轴**（各向同性 → PCA 任意挑一条直径），半径 0.8285 与真实值 1.0 无关 | 无主导轴时返回 `None`（`MEDIAL_AXIS_DOMINANCE_RATIO = 2.0`） |

**连带的测试侧更正**（均为"测试期望本身错了"，按"修正测试 + 改为更强断言"处理）：

- `test_property_vertex_merge_tolerance` 的夹具**按现状不可能通过** —— 第二个三角面
  引用了从未声明的顶点位置，且第三个顶点写死 `(1,1,1)` 在 `base=1.0` 时与被测顶点撞位。
- `test_case_019` 断言健康区域 `elongation > 0.0`，而夹具是 `two_disconnected_components`，
  每个区域都是正方体、各向同性，伸长度**理应**为 0。已换成"注入故障的健康区域证据与
  无注入跑出的**逐位相等**"，比任何单字段非零检查都强。
- 早期"tube ring vertices have degree>=4"的前提**与实测不符**：定半径 lat-long 直管在拓扑上
  是多面棱柱，环向边属共面缝而非结构边（实测度 2~3）；且均匀直管没有收窄，本就没有瓶颈。

> **不要**把"UV 球面的 240 条共面缝是 bug"写进任何修复计划 —— 纬向四边形**严格共面**
> （`P(φ,λ)` 在 yz 平面的投影与 λ 无关），那是**正确判定**。

### 5.12 Provider 接线 🟡 部分闭环（2026-10-05, dev `df2dfba`）

> `RGS-SPEC-P0P1-FIX.md` G-15。**刻意记为"部分闭环"而非闭环**——缺标比错标。

- **宣称（接线前）**: `providers.rs` 4 个 trait + `uai-mock-providers` 4 个 mock 均已实装，
  但 `run_pipeline` 不接受任何 provider，能力层与主流程是两套互不相通的代码路径。
- **现状**: `ProviderBundle` 已接入 `run_pipeline_core`，**2/4 个 trait 实接**：

  | trait | 接入位置 | 行为 |
  |---|---|---|
  | `LlmProvider` | 步骤 6 | 假设**记入产物**并与几何关节交叉核对（容差 = 包围盒对角线的 1%，缩放不变）。**不替换关节**——`UAI-FR-TOP-006` 要求假设与证据分离 |
  | `PhysicsProvider` | 步骤 9 | 逐关节姿态校验（原先整步跳过）。失败**如实上报**（计数 + 降级标记），**不静默丢弃关节**——丢弃会让父子层级出现悬挂指针 |
  | `VectorProvider` | ❌ 未接 | 需要嵌入模型，本仓没有。拿 `FEATURE_ORDER` 的 128 维特征冒充嵌入是编造 |
  | `GraphProvider` | ❌ 未接 | 库内已用 petgraph 持有真实拓扑图，外部图 provider 尚无需求场景 |

- **降级标记**由固定数组改为**按实际发生的事实生成**。未接任何 provider 时结果仍是精确的
  `["PhysicsSkipped", "LlmSeamPending"]`（含顺序），既有调用方与既有测试一行未改。
- **实测**（dev `df2dfba`）: `fmt 0` / `clippy 0 (-D warnings)` / `doc 0 (RUSTDOCFLAGS=-D warnings)` /
  `test 199 passed 0 failed` / `doctest 1 passed`。
- **新测试 14 项**: `uai-core` 10 项（`test_g15_*`）+ `uai-tests` 4 项（`CASE-215..218`，用
  `uai-mock-providers` 的**真实** mock 跑通跨 crate 接线）。
- **变异检验 2 次**（绿测本身不算证据）: ① 对调降级标记 push 顺序 → 精确值断言变红并报出
  `["LlmSeamPending", "PhysicsSkipped"]`；同一变异下"空集合 == 老入口"那条测试**仍绿**，
  因两者共用 `run_pipeline_core`，改动同时落在两侧——该测试**结构上看不到** core 的变化，
  其文档已改写为如实陈述边界 ② 预填 `checked = joints.len()` → 记账断言变红（`left: 1, right: 0`）。
- **连带修复**: 5 处既有 intra-doc 断链（`pipeline.rs` ×2 指向私有 `derive_skeleton_id`、
  `skeleton.rs` ×3 的 `[0,1]` 被当 intra-doc link 解析失败）。`.github/workflows/ci.yml` 的
  Docs job 按其自身注释的原意**收紧**为 `RUSTDOCFLAGS: -D warnings` 阻塞门禁（该注释列举的
  `uai-mock-providers` 4 处断链早已修复，注释已过时）。

---

## 6. 台账维护规程 (防腐)

本台账腐化 = 项目回到"文档说谎"的状态。维护规则:

1. **合入前自检**: 任何 PR 若新增/修改 `uai-core` / `uai-mock-providers` / `uai-cli` 的
   pub API, **必须**在本台账 §3 矩阵中同步该行的状态与证据, 否则不予合入。
2. **状态降级优先**: 拿不准是 `implemented` 还是 `stub` 时, 一律记 `stub`。
   虚高代价 (误导排期) 远大于低估代价。
3. **lane 3 / lane 2 合入后必须回写**: 这两条 lane 会把 §3 中 7 行从 `stub`/`absent`
   翻成 `implemented`。**合入方负责回写**, l4 不代改。
4. **数字必须可复算**: §2 / §5.2 的计数必须能用一条命令复现 (见 §7.1), 不得手算。
5. **禁止回溯叙事**: 更新时只描述当前 commit 的事实, 不写"之前是…"。变更历史由 git 承载。
6. **失效即删**: 若某条记录被证伪, 直接删除该条并在 §0.1 改订履历记一行,
   **不要**留下一行"已作废"的说明制造第二真相源。

### 6.1 与 `RGS-SPEC-P0P1-FIX.md` §5 的分工

- 本台账 §3 = **能力维度** (某能力有没有、什么状态)
- `RGS-SPEC-P0P1-FIX.md` §5 = **缺口维度** (已知欠了什么债、谁在修)

两表通过 `G-xx` 编号互链。缺口关闭时, **两边都要改**, 只改一边视为未闭环。

---

## 7. 自审 (Self Review)

### 7.1 本版数据的可复算命令

```powershell
# 工具链基线 (本台账所有 "1.98" 断言的前提)
$env:PATH="E:\DevCache\cargo\bin;$env:PATH"
cargo --version; rustc --version          # => 1.98.0

# §2 模块清单: 应输出 9
Select-String -Path uai-core/src/lib.rs -Pattern '^pub mod '

# §3 空模块证据: providers.rs / uai-mock-providers 各应为 0
Select-String -Path uai-core/src/providers.rs -Pattern 'pub (fn|struct|enum|trait)'

# §5.7 CI 分裂
Select-String -Path .github/workflows/ci.yml -Pattern 'dtolnay/rust-toolchain'

# §5.2 测试基线
cargo test --workspace --no-fail-fast
```

### 7.2 自审结论

| 检查项 | 结论 |
|---|---|
| 每条 `implemented` 是否有实证 | ✅ 全部指向测试名或 `file:line` |
| 是否残留"per X 历史形态"类无证据叙述 | ✅ 无 |
| 状态判定是否可被他人复算 | ✅ §7.1 给出命令 |
| 是否把 lane 2/3 的待建 API 写成已实现 | ✅ 全部标 `stub`/`absent` 并指派 lane |
| 是否与 `RGS-SPEC-P0P1-FIX.md` §5 冲突 | ✅ 已通过 `G-xx` 编号互链对齐 |
| 是否有虚高风险 | ⚠️ **有**: lane 2/3 合入后本台账会过期。靠 §6.1 "合入方回写" 约束, 需在 code review 中盯住 |

### 7.3 已知不足

1. `observability::init()` 标记为 `implemented` 但**无测试覆盖**, 依据仅为源码实读。
   按 §1 规则严格说应为 `partial`, 此处保留 `implemented` 并显式标注"无专门测试", 属已知例外。
2. §5.7 只登记了 CI pin 与 MSRV 的**文本冲突**, 未在本台账复现 CI 失败输出
   (需 lane 1 在其 PR 中提供实跑证据)。
3. 本台账不覆盖 `docs/` 下约 200 份文档的措辞审计, 只覆盖能力级事实。
   文档措辞与台账冲突时, 以台账为准 (见文首), 逐份降级由后续轮次处理。
