# 单体测试设计书

> **文档 ID**: `UAI-UT-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)  
> **文档状态**: 测试设计阶段（Unit Test Design）— 定义模块级单元测试的目标、范围、策略、用例与覆盖门禁  
> **作成日**: 2026-08-19

**适用 IPA 过程**: 单体测试过程 (単体テストプロセス)  
**IPA 章节范围**: 単体テスト 4.7  
**成果物类型**: 单体测试设计书 (単体テスト设计书)

**本文档目的**: 为各模块及 V1+ 扩展层定义单体测试设计基线: 测试目标、用例设计、覆盖目标、Mock 策略、度量门禁。

**适用读者**: Rust Core 工程师、QA、架构师、CI 平台维护者

---


## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更内容 | 作成者 |
|---|---|---|---|
| v0.1 | 本版 | 初版发布 | AI Research / Architecture (assisted) |

### 0.2 承認体系 (承認欄)

| 角色 | 姓名 | 承認状态 | 日期 |
|---|---|---|---|
| 文档负责 (UAI 担当) | （待指定） | 未承認 | — |
| 技术负责人 | （待指定） | 未承認 | — |
| 项目负责人 | （待指定） | 未承認 | — |
| 业务方代表 | （待指定） | 未承認 | — |

> **注**: 本文档为 Draft 状态, 进入下一阶段前需由承認体系中的相应角色完成正式承認。承認完成后, 本文档视为基线 (ベースライン) 确立。

### 0.3 参照文档一覧 (参照文書一覧)

| 文档 ID | 文档名 | 关系 |
|---|---|---|
| `UAI-REQ-001` | 《Universal Articulation Intelligence 需求定义书》v0.3 | 上游依据 |
| `UAI-BD-001` | 《Universal Articulation Intelligence 基本设计书》v0.3 | 上游依据（系统构成/模块划分/§14 测试方针） |
| `UAI-DD-001` | 《Universal Articulation Intelligence 详细设计书》v0.3 | 上游依据（模块内部/数据结构/接口契约/错误码/DCC §11.5） |
| `UAI-POC-001` | 《UAI PoC 最小闭环开发计划书》v0.1 | 下游关联（§5 退出准则 EXIT-007 单元测试独立性） |
| `UAI-MOCK-001` | 《UAI Mock 测试项目设计书》v0.1 | 下游关联（Mock Provider 行为契约） |

### 0.4 用語集位置 (用語集)

本文档使用 UAI 项目通用术语, 详见 `UAI-REQ-001 §5 用语定义`。

### 0.5 适用范围与读者

**适用范围**: 为各模块及 V1+ 扩展层定义单体测试设计基线: 测试目标、用例设计、覆盖目标、Mock 策略、度量门禁。

**适用读者**: Rust Core 工程师、QA、架构师、CI 平台维护者

---

## 1. 目的

为 UAI Rust Core 各模块（UAI-DD-MOD-001~013）及 V1+ 扩展层（DCC 集成层、API Gateway 网络层、新输入类型适配层等）定义单元测试设计基线：测试目标、测试对象、用例设计、覆盖目标、Mock 策略、度量门禁。本文档不描述具体测试代码实现，只定义"测什么、怎么测、合格标准"。

本文档依据日本 IPA 共通フレーム2013 (SLCP-JCF2013) 之「单体测试过程」编制, 不描述具体测试代码实现, 只定义"测什么、怎么测、合格标准"。

---

## 2. 对象范围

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

## 3. 用语定义

> 本节定义本文档专有术语; 跨文档通用术语 (Structural Evidence / Bottleneck / Region / Universal Rig Graph 等) 见 `UAI-REQ-001 §5 用语定义`。

| 术语 | 定义 |
|---|---|
| 单体测试 (单体テスト) | 针对单个函数/结构体的隔离测试, 通常为同一 crate 内 #[test] 函数, 不跨模块边界调用真实实现 (外部依赖须 Mock)。 |
| Mock / Stub / Spy | 测试替身 (Test Double) 的三种角色: Mock 验证行为, Stub 提供固定返回值, Spy 记录调用历史。 |
| Property-based Testing | 基于属性的测试, 自动生成随机输入并验证不变量, 用于算法/数据结构 (如 Region Adjacency 树形不变量) 验证。 |
| Snapshot Testing | 对确定性算法输出做快照比对, 适用于 DSL 编译、Bottleneck 评分等纯函数 (浮点须 deterministic mode)。 |
| Mutation Testing | 通过注入代码变异验证测试用例检出能力, mutation score = 被检出变异 / 总变异数。 |
| Line / Branch / Path Coverage | 覆盖率三个层级: 行覆盖 (语句执行比例) / 分支覆盖 (if-else 两支均被覆盖) / 路径覆盖 (所有控制流路径)。 |
| 测试夹具 (Fixture) | 测试数据与初始状态的统称, 含 mesh 文件、Evidence 预置、in-memory store 等。 |

---

## 4. 前提条件·制约条件

### 4.1 前提条件 (前提条件)

> 系统能够实施本文档定义内容所必须满足的前置条件。

- 上游设计文档 (UAI-REQ-001 v0.3 / UAI-BD-001 v0.3 / UAI-DD-001 v0.3) 已承認, 模块边界与接口契约稳定。
- Mock Provider 项目 (UAI-MOCK-001) 已实现并提供 §8.5 接口契约的 Mock 实现。
- 测试资产 (FIX-001~005, 见 UAI-MOCK-001 Part B.4) 已构造并托管。
- Rust 工具链 (stable) + cargo-tarpaulin/cargo-mutants/proptest 等测试工具已就绪 (能力方向, 具体 crate 选型见 §8)。

### 4.2 制约条件 (制約条件)

> 本文档需在以下制约条件下成立; 违反制约条件可能导致设计失效或需重新审视。

- 本阶段 (PoC) 不引入 GPU 依赖; 几何/拓扑特征计算走 CPU 路径, 性能断言按 CPU 路径设定。
- Python 仅在 Mock LLM (MOD-007) 边界使用, 不得承载任何核心领域逻辑 (UAI-NFR-GEN-001~003)。
- 覆盖率门禁按 ipa_standards.SECTION_STRUCTURES 中定义的 0.85/0.75 目标, 不可下调。
- 覆盖率工具的 measurement scope 仅限 core domain 层 (lib.rs 起的 domain 子模块), 不含 bin/cli/example。

### 4.3 假设 (Assumptions)

> 当前阶段假定成立的外部条件, 若后续被推翻, 需重新审视本文档结论。

- A-UT-01: 浮点计算可通过 deterministic mode (如 RUSTFLAGS='-C target-feature=+avx2' 锁定, 或数值化输入对比) 实现跨平台字节级一致。
- A-UT-02: Property-based 测试生成器在合理时间预算 (PoC 阶段单次不超过 10000 cases) 内可达到足够覆盖。

---

## 5. 测试策略

### 2.1 总体测试方法

白盒测试为主，以模块为粒度组织；Mock 替代外部 Provider 与跨模块依赖，保证测试在无外部服务条件下确定性与可重复执行。

### 2.2 测试技术与适用场景

| 技术 | 适用场景 |
|---|---|
| **等价类划分** | 按 UAI-FR-* 需求 ID 划分功能等价类，每个等价类至少 1 个代表用例。 |
| **边界值分析** | 对数值型输入（厚度/曲率/伸长度等）在 [0, 1] / 阈值附近构造边界值。 |
| **错误猜测** | 针对已知风险（R-01 LLM 不可靠、R-02 Bottleneck 误判等）设计对抗性用例。 |
| **状态转移测试** | 针对 ProcessingRun 状态机（Accepted→Running→Completed/PartiallyCompleted/Failed）与 ValidationReport 状态构造覆盖。 |
| **契约测试** | 对 Provider 抽象接口（LLM/Physics/Vector/Graph/DCC）构造符合 §8.5 / §11.5 接口契约的 Mock 实现，确保调用方契约兼容性。 |
| **属性测试（Property-based）** | 对结构不变量（如 Region Adjacency Graph 无环、Skeleton Hierarchy 严格树形）使用随机生成+不变量断言。 |
| **黄金主测试（Golden Master）** | 对 DSL 编译、Bottleneck 评分等确定性算法使用固定输入+固定期望输出比对。 |

### 2.3 Mock 策略

| 维度 | 方针 |
|---|---|
| **philosophy** | Mock 外部 Provider（LLM/Physics/Vector/Graph/DCC），不 Mock 核心领域逻辑（UAI-NFR-GEN-001 Rust 侧逻辑必须真实运行）。 |
| **tools** | Mock 工具能力方向: 函数级桩（trait mock）、行为预设（scenario-based mock）、调用记录（spy）。具体 crate 选型留待实装（候选：mockall、wiremock、custom scenario registry，参考 UAI-MOCK-001 的实现模式）。 |
| **fixture** | 测试资产（FIX-001~005）由 UAI-MOCK-001 提供；新输入类型（Point Cloud / 3DGS / Video）的 fixture 须按相同元数据规范构造。 |
| **determinism** | 所有时间相关测试使用注入时钟（clock injection），不依赖 wall clock。 |

### 2.4 覆盖目标

| 指标 | 目标值 | 备注 |
|---|---|---|
| **statement** | 0.85 | — |
| **branch** | 0.75 | — |
| **path** | 对所有关键算法（Bottleneck 评分/拆分终止/多假设排序/Pattern 抽象）覆盖主要路径，复杂分支不少于 60% | — |
| **mutation** | 对核心模块（MOD-001/003/004/008/009/010）执行 mutation testing，mutation score ≥ 0.70 | — |
| **note** | V1+ 扩展模块（DCC/新输入/新输出）的覆盖率目标初期为 0.70（语句）/ 0.60（分支），成熟后提升至核心模块标准。 | — |

### 2.5 命名约定

测试函数命名: `ut_<module>_<component>_<scenario>_<expected>`，例如 `ut_ingest_integrity_validator_non_manifold_mesh_returns_reject`。

### 2.6 测试隔离

每个测试用例须为独立 crate 内 #[test] / #[tokio::test] 函数，禁止用例间共享可变状态；使用 fresh fixture per case（#[fixture] 每次新建）。

### 2.7 异步处理

所有 async 函数测试使用 #[tokio::test] 或等价机制；不依赖真实时间（tokio::time::pause / advance）。


---

## 6. 测试对象与覆盖目标

### 6.1 测试对象 (テスト対象)

测试对象为 UAI Rust Core 各模块 (UAI-DD-MOD-001~013) 的内部组件/函数, 以及 V1+ 扩展层。
具体模块清单见 §10 (模块单元测试) 与 §11 (V1+ 扩展)。

### 6.2 覆盖目标 (完了基准之一)

| 指标 | 目标值 | 备注 |
|---|---|---|
| **statement** | 0.85 | — |
| **branch** | 0.75 | — |
| **path** | 对所有关键算法（Bottleneck 评分/拆分终止/多假设排序/Pattern 抽象）覆盖主要路径，复杂分支不少于 60% | — |
| **mutation** | 对核心模块（MOD-001/003/004/008/009/010）执行 mutation testing，mutation score ≥ 0.70 | — |
| **note** | V1+ 扩展模块（DCC/新输入/新输出）的覆盖率目标初期为 0.70（语句）/ 0.60（分支），成熟后提升至核心模块标准。 | — |

### 6.3 在测试金字塔中的位置

| 维度 | 单元测试 (本文档) | 集成测试 (UAI-IT-001) | 系统测试 (UAI-ST-001) |
|---|---|---|---|
| 测试对象 | 模块内部函数/结构体 | 模块间接口 + 数据流 | 端到端 CLI/API 链路 |
| Mock 范围 | 外部 Provider + 跨模块依赖 | 跨模块真实调用, Mock 仅外部 | 全部真实 (含真实 Provider 可选) |
| 覆盖率目标 | 语句 0.85 / 分支 0.75 (核心) | 接口契约 100% 覆盖 | 验收标准 AC-01~08 全覆盖 |
| 执行速度 | < 5 min (fast mode) | < 30 min | 小时级 |
| 失败定位 | 函数级 | 模块/接口级 | 场景/链路级 |

---

## 7. 测试技法

| 技术 | 适用场景 |
|---|---|
| **等价类划分** | 按 UAI-FR-* 需求 ID 划分功能等价类，每个等价类至少 1 个代表用例。 |
| **边界值分析** | 对数值型输入（厚度/曲率/伸长度等）在 [0, 1] / 阈值附近构造边界值。 |
| **错误猜测** | 针对已知风险（R-01 LLM 不可靠、R-02 Bottleneck 误判等）设计对抗性用例。 |
| **状态转移测试** | 针对 ProcessingRun 状态机（Accepted→Running→Completed/PartiallyCompleted/Failed）与 ValidationReport 状态构造覆盖。 |
| **契约测试** | 对 Provider 抽象接口（LLM/Physics/Vector/Graph/DCC）构造符合 §8.5 / §11.5 接口契约的 Mock 实现，确保调用方契约兼容性。 |
| **属性测试（Property-based）** | 对结构不变量（如 Region Adjacency Graph 无环、Skeleton Hierarchy 严格树形）使用随机生成+不变量断言。 |
| **黄金主测试（Golden Master）** | 对 DSL 编译、Bottleneck 评分等确定性算法使用固定输入+固定期望输出比对。 |

---

## 8. 测试环境

### 测试设施架构

建立 `tests/test_doubles/` 目录，统一托管所有 Mock 实现；Mock 与产品代码同 crate 编译以便类型检查，但通过 cfg(test) 隔离避免进入发布物。

### 各组件

| 设施 | 描述 |
|---|---|
| **fixture_management** | 测试资产（mesh / 序列 / 视频 / 3DGS）以二进制形式提交至 tests/fixtures/，配合 fixtures.toml 元数据描述文件（含预期分类/反例标记/定性期望方向）。 |
| **assertion_libraries** | 基础断言: 内置 assert!/assert_eq!; 浮点容差: approx crate 或自定义 ulps 容差; JSON Schema 校验: jsonschema crate; 图同构: 自定义或 petgraph 辅助。 |
| **property_testing** | 使用 proptest / quickcheck 风格框架; DSL 解析、Region Adjacency 构造、Pattern 抽象等场景生成随机输入并验证不变量。 |
| **snapshot_testing** | 对确定性算法（DSL 编译输出、Bottleneck 评分）的输出使用 insta 或等价 snapshot 测试，snapshot 文件与代码同仓 review。 |
| **coverage_tool** | cargo-tarpaulin 或 cargo-llvm-cov; 在 CI 中生成 coverage.html 与 lcov.info; 覆盖率门禁以 core 模块（lib.rs 起的 domain 层）为目标范围，不含 bin/cli 与 example。 |
| **test_execution_modes** | fast (默认): 排除 marked_slow 的用例，CI 必跑，< 5 min; full: 包含所有用例，含 mutation testing，本地/CI nightly; property: 仅属性测试，独立 run profile |
| **mock_provider_reuse** | 复用 UAI-MOCK-001 定义的 Mock Provider，但本层级关注 Mock 自身的单元测试（即"测 Mock 行为是否符合契约"，而非通过 Mock 测产品）。 |


---

## 9. 测试数据

| 类别 | 来源 | 存储 |
|---|---|---|
| 标准测试资产 (FIX-001~005) | UAI-MOCK-001 Part B.4 | `tests/fixtures/` (LFS 或 git) |
| 边界用例资产 | 手工构造 | `tests/fixtures/edge_cases/` |
| 反例资产 (Bottleneck≠Joint) | 手工构造 + 标注 | `tests/fixtures/counterexamples/` |
| V1+ 输入类型资产 | 第三方公开数据集 + 手工构造 | `tests/fixtures/v1/<type>/` |
| Golden 输入 (编译算法) | 手工构造 | `tests/fixtures/golden_inputs/` |

**fixtures.toml 规范** (每个资产元数据):
```toml
[FIX-001]
category = "humanoid"
is_counterexample = false
expected_qualitative = "high_confidence_skeleton"
size = "medium"
source = "synthetic"
license = "internal"
```

---

## 10. 测试用例 (模块单体)

本节针对 UAI-DD-001 §2 定义的 13 个核心模块逐一定义单元测试设计。每个模块独立一节, 含测试目标、组件覆盖、用例清单。

**总用例数**: 130 条 (13 模块 × 平均 10 条), 编号 UAI-UT-CASE-001~130。

### MOD-001 (UAI-DD-MOD-001) — Ingestion & Validation

**职责**: 校验输入资产格式与完整性，转换为内部统一网格表示

**内部组件**: `FormatDetector`, `MeshParser (Static Mesh 专用)`, `IntegrityValidator`, `IngestResultEmitter`

**关联追踪**: UAI-FR-DEC-001, UAI-FR-DATA-001, UAI-NFR-SEC-001, UAI-ERR-001

**测试目标**:
- FormatDetector: 正确识别并路由支持的资产格式
- MeshParser: 完整解析为内部统一表示，保留所有必要字段
- IntegrityValidator: 准确检出非流形/退化/孤立/超限缺陷
- IngestResultEmitter: 正确产出 ProcessingRun 初始状态

**测试用例**:

#### UAI-UT-CASE-001: OBJ 格式正常输入解析

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | FormatDetector, MeshParser, IntegrityValidator |
| **前置条件** | 测试资产: obj/v1/clean_quad_sphere.obj; Manifest: StaticMesh |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 调用完整 Ingestion 流程 |
| **期望输出** | Ok(InternalMesh { mesh_id, vertices[>=100], faces[>=200], schema_version=1 }), ProcessingRun.status=Accepted, warnings=[] |
| **Mock 策略** | 无 (Ingestion 无外部依赖) |
| **覆盖需求** | UAI-FR-DEC-001, UAI-NFR-SEC-001, UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-002: GLB 二进制格式解析

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | FormatDetector, MeshParser |
| **前置条件** | 测试资产: glb/v1/dragon.glb |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 二进制 glTF 解析 |
| **期望输出** | Ok(InternalMesh) 含 normals/uvs 字段; warnings 可能含 uv 缺失但通过 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-001, UAI-FR-DATA-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-003: FormatDetector 拒绝不支持格式

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | FormatDetector |
| **前置条件** | 测试资产: png 图像文件误传入 |
| **输入** | ingest(png_file, StaticMesh) |
| **操作** | 格式识别 |
| **期望输出** | Err(IngestError::UnsupportedFormat("png")) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-001, UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-004: 非流形边比例超阈值拒绝

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | IntegrityValidator |
| **前置条件** | 测试资产: edge_cases/non_manifold_high_ratio.obj (非流形边比例 > T_manifold=0.05) |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 完整性校验 |
| **期望输出** | Err(IngestError::IntegrityViolation{stage: 'manifold', ratio: 0.12, threshold: 0.05}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001, UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-005: 退化三角形存在但通过警告

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | IntegrityValidator |
| **前置条件** | 测试资产: edge_cases/degenerate_triangles_minor.obj (< 5 退化面) |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 完整性校验 |
| **期望输出** | Ok(InternalMesh) 但 warnings 含 ['degenerate_triangle_count=4'] |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-006: 孤立顶点存在但通过警告

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | IntegrityValidator |
| **前置条件** | 测试资产: edge_cases/isolated_vertices.obj |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 完整性校验 |
| **期望输出** | Ok(InternalMesh) 但 warnings 含 ['isolated_vertex_count=N'] |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-007: 超大小限制拒绝

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | IntegrityValidator |
| **前置条件** | 测试资产: 顶点/面数 > 1.0e8 (超 NFR 配置上限) |
| **输入** | ingest(asset_file, StaticMesh) |
| **操作** | 大小校验 |
| **期望输出** | Err(IngestError::SizeLimitExceeded{count: N, limit: 1.0e8}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001, UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-008: 空文件输入处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | MeshParser |
| **前置条件** | 测试资产: empty.obj (0 顶点 0 面) |
| **输入** | ingest(empty_file, StaticMesh) |
| **操作** | 解析 |
| **期望输出** | Err(IngestError::EmptyAsset) 或 IntegrityViolation, 不应 panic |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-009: 资产类型标签不匹配

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | FormatDetector, IngestResultEmitter |
| **前置条件** | 测试资产为 Point Cloud 但 tag=StaticMesh (V1 输入类型) |
| **输入** | ingest(pc_file, StaticMesh) |
| **操作** | 类型一致性校验 |
| **期望输出** | Err(IngestError::TypeMismatch{expected: 'StaticMesh', actual_inferred: 'PointCloud'}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-001 |

#### UAI-UT-CASE-010: IngestResultEmitter 写入 ProcessingRun

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | IngestResultEmitter |
| **前置条件** | 已 mock 的 InMemoryProcessingRunStore |
| **输入** | Accepted 路径: 有效输入 |
| **操作** | emit(ProcessingRun{run_id, asset_ref, status: Accepted, stage_timeline: [{stage=0, start_at, end_at, status: Success}]}) |
| **期望输出** | store 中可查询该 run_id; stage_timeline 阶段 0 标记为 Success |
| **Mock 策略** | ProcessingRunStore trait (in-memory impl) |
| **覆盖需求** | UAI-NFR-OBS-002 |
| **关联追踪** | UAI-DD-MOD-001, UAI-DD-DATA-§3.7 |


---

### MOD-002 (UAI-DD-MOD-002) — Geometry Feature Engine

**职责**: 并行计算网格表面曲率/厚度/体积/伸长度/对称性/空间关系/测地距离/中轴结构

**内部组件**: `CurvatureEstimator`, `ThicknessVolumeEstimator`, `ElongationSymmetryAnalyzer`, `SpatialRelationBuilder`, `MedialStructureExtractor`, `GeometryEvidenceAggregator`

**关联追踪**: UAI-FR-GEO-001~006

**测试目标**:
- 各 Estimator 在典型网格上产出稳定数值
- 并行化路径产生与串行一致的结果（顺序无关）
- 对退化/病态输入不 panic，记录 evidence_incomplete
- GeometryEvidence 聚合字段完整且 schema_version 正确

**测试用例**:

#### UAI-UT-CASE-011: 球面曲率估计稳定

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CurvatureEstimator |
| **前置条件** | FIX-001 (已知曲率的人形网格) 或 unit_sphere 单元测试资产 |
| **输入** | extract_geometry(mesh, regions) |
| **操作** | 对球状 region 计算曲率 |
| **期望输出** | curvature_stats.mean ≈ 1/r (容差 ±0.05); std/max 字段非 NaN |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-001 |
| **关联追踪** | UAI-DD-MOD-002, UAI-DD-DATA-§3.2 |

#### UAI-UT-CASE-012: 管状结构伸长度高

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ElongationSymmetryAnalyzer |
| **前置条件** | edge_cases/cylinder_long.obj (明显细长结构) |
| **输入** | extract_geometry(mesh, regions[long_cylinder]) |
| **操作** | 伸长度计算 |
| **期望输出** | elongation > 0.7 (高伸长度) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-003 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-013: 球体伸长度低

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ElongationSymmetryAnalyzer |
| **前置条件** | unit_sphere.obj |
| **输入** | extract_geometry(mesh, regions[sphere]) |
| **操作** | 伸长度计算 |
| **期望输出** | elongation < 0.3 (低伸长度) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-003 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-014: 厚度估计非负且有界

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | ThicknessVolumeEstimator |
| **前置条件** | 10 个随机 mesh fixture |
| **输入** | extract_geometry 对所有 region |
| **操作** | 属性测试: 100 个随机采样点 |
| **期望输出** | thickness >= 0; thickness <= mesh.bounding_box.diagonal |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-002 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-015: 镜像对称部件对称性分数高

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ElongationSymmetryAnalyzer |
| **前置条件** | edge_cases/symmetric_arms.obj (左右对称结构) |
| **输入** | extract_geometry(mesh, regions) |
| **操作** | 对称性检测 |
| **期望输出** | symmetry_score > 0.8; 标识 SYMMETRIC_WITH 关系 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-004 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-016: 空间关系 + 测地距离计算

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | SpatialRelationBuilder |
| **前置条件** | edge_cases/two_disconnected_components.obj |
| **输入** | extract_geometry(mesh, regions) |
| **操作** | 构建 region 邻接 + 测地距离 |
| **期望输出** | geodesic_adjacency 反映真实邻接; 跨组件 region 距离 = +inf 或 sentinel |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-005 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-017: 中轴提取对管状结构有效

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MedialStructureExtractor |
| **前置条件** | edge_cases/cylinder_long.obj |
| **输入** | extract_geometry(mesh, regions[cylinder]) |
| **操作** | 中轴线提取 |
| **期望输出** | medial_summary 含 axis 起点/终点 + 半径; 与 cylinder 几何中心吻合 (容差 ±5%) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GEO-006 |
| **关联追踪** | UAI-DD-MOD-002 |

#### UAI-UT-CASE-018: 并行执行与串行结果一致

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 Estimator |
| **前置条件** | FIX-001 |
| **输入** | 两次调用: 并行 (rayon) vs 串行 (单线程) |
| **操作** | compare two outputs |
| **期望输出** | Map<RegionId, GeometryEvidence> 在忽略 field 顺序与浮点末位误差后等价 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-PERF-003 |
| **关联追踪** | UAI-DD-MOD-002, UAI-DD-NFR-001 |

#### UAI-UT-CASE-019: 单 region 失败不阻断其他

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | 任意 Estimator (注入 panic 模拟) |
| **前置条件** | FIX-001 + 在内部 Estimator 注入 Err |
| **输入** | extract_geometry 对 multi-region mesh |
| **操作** | 故障注入 |
| **期望输出** | 失败 region: evidence_incomplete=true; 成功 region 正常; 不 panic, 返回 Partial Result |
| **Mock 策略** | 无 (内部故障注入) |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | UAI-DD-MOD-002, UAI-DD-SEQ-§5.2 |

#### UAI-UT-CASE-020: GeometryEvidence schema_version 一致

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | GeometryEvidenceAggregator |
| **前置条件** | 任意输入 |
| **输入** | extract_geometry 任意 mesh |
| **操作** | 检查输出 schema_version |
| **期望输出** | 所有 evidence.schema_version 相同且等于当前 lib 常量 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DATA-003 |
| **关联追踪** | UAI-DD-MOD-002, UAI-DD-DATA-§3.2 |


---

### MOD-003 (UAI-DD-MOD-003) — Topology Feature Engine

**职责**: 计算连通性/组件/边界/缝合线/分支/环路/瓶颈评分/区域邻接

**内部组件**: `ConnectivityAnalyzer`, `BoundarySeamDetector`, `BranchLoopDetector`, `BottleneckScorer`, `RegionAdjacencyBuilder`

**关联追踪**: UAI-FR-TOP-001~006, UAI-BD-FUNC-002, UAI-DD-ALG-001

**测试目标**:
- BottleneckScorer 只产出连续分数, 不做布尔 Joint 判定 (强制 UAI-FR-TOP-006)
- Bottleneck 分数对已知强瓶颈案例产出高值, 但绝不直接标记 joint
- Region Adjacency Graph 满足无环/连通性等不变量

**测试用例**:

#### UAI-UT-CASE-021: BottleneckScorer 哑铃形高分数

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BottleneckScorer |
| **前置条件** | FIX-004 (哑铃形单一刚体 — 已知高 Bottleneck 非关节) |
| **输入** | extract_topology(mesh, regions) |
| **操作** | 瓶颈评分 |
| **期望输出** | bottleneck_score ∈ [0.7, 1.0]; 严禁 is_joint=true (该字段不存在) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-004, UAI-FR-TOP-006 (强约束) |
| **关联追踪** | UAI-DD-MOD-003, UAI-DD-ALG-001 |

#### UAI-UT-CASE-022: BottleneckScorer 圆柱形低分数

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BottleneckScorer |
| **前置条件** | edge_cases/cylinder_unifrom_thickness.obj (无明显收缩) |
| **输入** | extract_topology |
| **操作** | 瓶颈评分 |
| **期望输出** | bottleneck_score < 0.3 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-004 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-023: BottleneckScorer 仅产出证据分数 (类型检查)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | BottleneckScorer |
| **前置条件** | 任意输入 |
| **输入** | 检查 TopologyEvidence 字段定义 |
| **操作** | 编译期类型检查 + 运行时反射 |
| **期望输出** | TopologyEvidence 不含 is_joint / joint_type 字段; 仅含 bottleneck_score (Float32 0-1) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-006 (强制架构级约束) |
| **关联追踪** | UAI-DD-MOD-003, UAI-BD-FUNC-002 |

#### UAI-UT-CASE-024: 连体网格多组件正确分割

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ConnectivityAnalyzer |
| **前置条件** | edge_cases/two_disconnected_components.obj |
| **输入** | extract_topology |
| **操作** | 组件分析 |
| **期望输出** | connectivity_component_id 划分正确, 2 个 region 在不同 component |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-001 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-025: 分支环路检测 (树状结构)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BranchLoopDetector |
| **前置条件** | edge_cases/y_branch.obj (Y 形分叉) |
| **输入** | extract_topology |
| **操作** | 分支/环路分析 |
| **期望输出** | branch_count=1 (主分叉); loop_count=0 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-003 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-026: 环路检测 (闭合环结构)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BranchLoopDetector |
| **前置条件** | edge_cases/closed_loop.obj |
| **输入** | extract_topology |
| **操作** | 环路分析 |
| **期望输出** | loop_count >= 1 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-003 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-027: Region Adjacency Graph 无环不变量

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | RegionAdjacencyBuilder |
| **前置条件** | 20 个随机 region 划分 fixture |
| **输入** | 对每组输入构建邻接图 |
| **操作** | 属性测试 |
| **期望输出** | 邻接图无环 (PART_OF 边除外); 节点度满足基本约束 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-005 |
| **关联追踪** | UAI-DD-MOD-003, UAI-DD-REL-001 |

#### UAI-UT-CASE-028: BoundarySeamDetector 标识边界

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BoundarySeamDetector |
| **前置条件** | edge_cases/open_mesh.obj (有边界) |
| **输入** | extract_topology |
| **操作** | 边界检测 |
| **期望输出** | boundary_flag=true (至少一个 region) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-002 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-029: boundary 检测在闭合网格为 false

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | BoundarySeamDetector |
| **前置条件** | edge_cases/closed_sphere.obj (无边界) |
| **输入** | extract_topology |
| **操作** | 边界检测 |
| **期望输出** | boundary_flag=false for all regions |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-TOP-002 |
| **关联追踪** | UAI-DD-MOD-003 |

#### UAI-UT-CASE-030: 分支度异常 region 标记 incomplete

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | BranchLoopDetector |
| **前置条件** | edge_cases/branch_detection_fail.obj (故意构造异常拓扑) |
| **输入** | extract_topology |
| **操作** | 强制算法返回 Err |
| **期望输出** | 该 region evidence_incomplete=true; 邻接图其他部分正常 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | UAI-DD-MOD-003 |


---

### MOD-004 (UAI-DD-MOD-004) — Structural Decomposition Engine

**职责**: 执行层级化递归拆分, 应用 Structural Grammar 规则集, 判断拆分终止

**内部组件**: `GrammarRuleEngine`, `DecompositionController`, `PartGraphBuilder`

**关联追踪**: UAI-FR-DEC-001~004, UAI-FR-GRAM-001~003, UAI-DD-ALG-002

**测试目标**:
- GrammarRuleEngine 各规则判定逻辑可独立测试
- DecompositionController 终止判断与 §7.2 算法一致
- PartGraphBuilder 产出的层级树严格父子 (无环, 完整覆盖)
- 规则触发可追溯 (UAI-FR-GRAM-002)

**测试用例**:

#### UAI-UT-CASE-031: Bottleneck Rule 对高瓶颈 region 触发拆分

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | GrammarRuleEngine (Bottleneck Rule) |
| **前置条件** | FIX-004 (哑铃); region.bottleneck_score=0.85 |
| **输入** | rule.evaluate(region, evidence) |
| **操作** | 规则评估 |
| **期望输出** | RuleVerdict { trigger: true, confidence > 0.5, explanation 含 'bottleneck_score=0.85' } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-032: Motion Independence Rule 在无 motion 数据时不触发

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | GrammarRuleEngine (Motion Independence Rule) |
| **前置条件** | evidence.motion_summary = None |
| **输入** | rule.evaluate |
| **操作** | 规则评估 |
| **期望输出** | RuleVerdict { trigger: false, confidence: 0.0, explanation: 'no motion evidence' } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-033: Symmetry Rule 在对称 region 触发

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | GrammarRuleEngine (Symmetry Rule) |
| **前置条件** | edge_cases/symmetric_arms.obj; evidence.symmetry_score=0.9 |
| **输入** | rule.evaluate |
| **操作** | 规则评估 |
| **期望输出** | RuleVerdict { trigger: true, confidence > 0.7, explanation 含 symmetry_score } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-034: DecompositionController 终止判断

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DecompositionController |
| **前置条件** | 证据上下文无任何规则触发 (全 empty verdicts) |
| **输入** | should_decompose_further(region, evidence, grammar_rules) |
| **操作** | 调用 §7.2 算法 |
| **期望输出** | return Terminate |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-002 |
| **关联追踪** | UAI-DD-MOD-004, UAI-DD-ALG-002 |

#### UAI-UT-CASE-035: 多规则加权求和 (高权重触发)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DecompositionController |
| **前置条件** | 3 条规则: conf=[0.4, 0.3, 0.5], weight=[1, 2, 1]; weighted=0.4+0.6+0.5=1.5 |
| **输入** | should_decompose_further |
| **操作** | 调用加权算法 |
| **期望输出** | weighted_confidence (归一化后) > THRESHOLD_CONTINUE → ContinueDecompose |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-001 |
| **关联追踪** | UAI-DD-MOD-004, UAI-DD-ALG-002 |

#### UAI-UT-CASE-036: PartGraphBuilder 输出严格层级树

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | PartGraphBuilder |
| **前置条件** | 20 个随机 region + 规则 verdict 序列 |
| **输入** | build(graph_input) |
| **操作** | 属性测试: 检查结构性不变量 |
| **期望输出** | (1) 树形 (无环, 除 PART_OF 边); (2) 根唯一 (asset 节点); (3) 每节点有触发规则引用 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-001, UAI-FR-GRAM-002 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-037: 未知类别 region 仍产出拆分建议

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | 全部 |
| **前置条件** | FIX-003 (未知/虚构类别, 训练库外) |
| **输入** | 完整 Decomposition 流程 |
| **操作** | end-to-end in single module |
| **期望输出** | 产出非空 PartGraph; 不抛 'unknown category' 异常 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-004, UAI-FR-DEC-003 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-038: 空输入 (无 region) 安全返回

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | DecompositionController, PartGraphBuilder |
| **前置条件** | empty regions set |
| **输入** | decompose(empty) |
| **操作** | 调用 |
| **期望输出** | Ok(PartGraph { nodes: [] }) 不 panic |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-039: 规则评估可追溯 (UAI-FR-GRAM-002)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PartGraphBuilder |
| **前置条件** | 任意输入 |
| **输入** | build 输出 |
| **操作** | 检查 PartGraph 节点字段 |
| **期望输出** | 每个节点含 triggering_rules: List<RuleReference> 字段 (非空) 指向 RuleVerdict |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-002 |
| **关联追踪** | UAI-DD-MOD-004 |

#### UAI-UT-CASE-040: THRESHOLD_CONTINUE 配置可注入

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DecompositionController |
| **前置条件** | thresholds.continue_decompose = 0.7 (自定义) |
| **输入** | should_decompose_further with custom threshold |
| **操作** | 变更阈值观察行为 |
| **期望输出** | weighted_confidence=0.65 → Terminate; 0.75 → Continue; 边界 0.7 严格比较 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DEC-002, UAI-DD-ALG-002 |
| **关联追踪** | UAI-DD-MOD-004 |


---

### MOD-005 (UAI-DD-MOD-005) — Retrieval Coordinator

**职责**: 协调 Vector 检索与 Graph 匹配, 产出候选相似结构与模式

**内部组件**: `VectorQueryClient`, `GraphMatcher`, `PatternCandidateRanker`

**关联追踪**: UAI-FR-VEC-001~004, UAI-FR-GRAPH-001~003, UAI-DD-IF-005

**测试目标**:
- VectorQueryClient 调用符合 §8.5 接口契约
- GraphMatcher 对 Vector 结果执行子图同构近似
- PatternCandidateRanker 综合向量相似度 + 图匹配度排序
- Provider 切换不需修改 MOD-005 代码 (UAI-NFR-EXT-001)

**测试用例**:

#### UAI-UT-CASE-041: VectorQueryClient 符合接口契约

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | VectorQueryClient |
| **前置条件** | Mock Vector Store 注入 |
| **输入** | query(vector=fixture_vec, top_k=5) |
| **操作** | 调用 |
| **期望输出** | 调用 Mock 的 query 方法且传参一致; 返回 List<{ref, score}>; score ∈ [0,1] |
| **Mock 策略** | VectorStore trait (mock) |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-DD-IF-005 |
| **关联追踪** | UAI-DD-MOD-005, UAI-DD-IF-005 |

#### UAI-UT-CASE-042: GraphMatcher 部分匹配产出匹配度

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | GraphMatcher |
| **前置条件** | query_subgraph 与候选 5 个 instance graph (3 个完全匹配, 2 个部分) |
| **输入** | match_pattern(query_subgraph) |
| **操作** | 近似子图匹配 |
| **期望输出** | 5 个结果; 完全匹配 score=1.0; 部分匹配 score ∈ (0, 1); 无匹配时为空 List |
| **Mock 策略** | GraphStore trait (mock) |
| **覆盖需求** | UAI-FR-GRAPH-002 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-043: 空候选结果处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | VectorQueryClient, GraphMatcher, PatternCandidateRanker |
| **前置条件** | Mock Vector Store 返回空 List |
| **输入** | retrieve(vector, k=10) |
| **操作** | 完整流程 |
| **期望输出** | Ok(List::new()) 不 panic; ranker 跳过空输入 |
| **Mock 策略** | VectorStore 返回 [] |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-044: Provider 切换 (Vector Local → Remote)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | VectorQueryClient |
| **前置条件** | 同一接口 Local impl (in-mem) vs Remote impl (HTTP mock) |
| **输入** | 同一调用, 不同实现注入 |
| **操作** | 两轮调用 |
| **期望输出** | 返回结构一致; 调用方代码无修改 |
| **Mock 策略** | 两种 VectorStore impl |
| **覆盖需求** | UAI-NFR-EXT-001 |
| **关联追踪** | UAI-DD-MOD-005, UAI-DEPLOY-CONF-001 |

#### UAI-UT-CASE-045: PatternCandidateRanker 排序稳定性

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | PatternCandidateRanker |
| **前置条件** | 30 组 (vector_sim, graph_match) 随机样本 |
| **输入** | rank(candidates) |
| **操作** | 属性测试 |
| **期望输出** | rank 结果按 final_score = α·sim + β·match_score 严格降序; α+β=1.0 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-VEC-003 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-046: top_k=0 边界

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | VectorQueryClient |
| **前置条件** | top_k=0 |
| **输入** | query(vec, k=0) |
| **操作** | 调用 |
| **期望输出** | Ok([]) 或 Err(SpecViolation), 取决于 §8.5 契约定义 (建议 Ok([])) |
| **Mock 策略** | VectorStore mock |
| **覆盖需求** | UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-047: Vector + Graph 联动顺序

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 |
| **前置条件** | Spy Vector Store + Spy Graph Store |
| **输入** | retrieve(vec, k=5) |
| **操作** | 调用顺序断言 |
| **期望输出** | Vector 必先调用, Graph 调用次数 ≤ Vector 返回数; 不可并行 (依赖) |
| **Mock 策略** | Spy 实现 |
| **覆盖需求** | UAI-FR-VEC-003 (Vector→Graph 顺序) |
| **关联追踪** | UAI-DD-MOD-005, UAI-BD-FLOW-001 |

#### UAI-UT-CASE-048: 图匹配超时不阻塞

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | GraphMatcher |
| **前置条件** | Mock Graph Store 模拟 5s 延迟 |
| **输入** | match_pattern 设置 timeout=100ms |
| **操作** | 超时处理 |
| **期望输出** | 返回 Err(Timeout) 或部分结果 (取决于 §8.5 契约) 不挂起 |
| **Mock 策略** | GraphStore mock 延迟 |
| **覆盖需求** | UAI-ERR-003 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-049: 候选输出含 source_instance_ref

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PatternCandidateRanker |
| **前置条件** | 任意输入 |
| **输入** | retrieve |
| **操作** | 检查输出字段 |
| **期望输出** | 每个 SimilarPatternCandidate 含 pattern_ref/vector_similarity/graph_match_score/source_instance_id |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-VEC-002, UAI-FR-GRAPH-002 |
| **关联追踪** | UAI-DD-MOD-005 |

#### UAI-UT-CASE-050: K 大于候选数处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | VectorQueryClient |
| **前置条件** | Mock Vector 内部仅 3 个候选, k=10 |
| **输入** | query(vec, k=10) |
| **操作** | 调用 |
| **期望输出** | Ok(长度=3); 不报错 (允许 K>实际候选数, 按 UAI-MOCK-001 Part C.3 约定) |
| **Mock 策略** | VectorStore 固定 3 候选 |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | UAI-DD-MOD-005, UAI-MOCK-§C.3 |


---

### MOD-006 (UAI-DD-MOD-006) — Structural DSL Layer

**职责**: DSL 语法/语义校验, 承载 LLM 输出 (不执行编译)

**内部组件**: `DslGrammarSpec`, `DslSerializer`, `DslValidator`

**关联追踪**: UAI-FR-DSL-001~004, UAI-BD-DSL-001~004, UAI-DD-DSL-005~006

**测试目标**:
- DslValidator 区分语法错误与语义错误 (不同错误码)
- 语法错误用例: 不完整结构/缺失引号/非法关键字
- 语义错误用例: JOINT 出现在无 SEGMENT 的位置
- Validator 不做编译, 仅校验 (UAI-DD-MOD-006 范围)

**测试用例**:

#### UAI-UT-CASE-051: DSL 正常解析示例

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | DslSerializer, DslValidator |
| **前置条件** | fixture: dsl/valid_simple.dsl |
| **输入** | DslValidator::validate(text) |
| **操作** | 完整校验 |
| **期望输出** | Ok(Ast); source_rule_refs 字段填充 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DSL-001~002, UAI-BD-DSL-001~002 |
| **关联追踪** | UAI-DD-MOD-006, UAI-DD-DSL-005 |

#### UAI-UT-CASE-052: DSL 语法错误: 缺失大括号

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslValidator |
| **前置条件** | fixture: dsl/syntax_missing_brace.dsl |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(DslError::Syntax{line, col, expected: '}'}) (错误码 UAI-ERRC-2002 子类型 syntax) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DSL-006 (语法错误) |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-053: DSL 语法错误: 非法关键字

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslValidator |
| **前置条件** | fixture: dsl/syntax_invalid_keyword.dsl |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(Syntax{expected: 'PART|JOINT|SEGMENT|STRUCTURE'}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DSL-006 |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-054: DSL 语义错误: JOINT 孤悬

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslValidator |
| **前置条件** | fixture: dsl/semantic_orphan_joint.dsl (顶层 JOINT 无 PART 容器) |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(DslError::Semantic{kind: OrphanJoint, ...}) (与语法错误区分) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DSL-006 (语义错误) |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-055: DSL 语义错误: PART 缺 ROLE

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslValidator |
| **前置条件** | fixture: dsl/semantic_part_no_role.dsl |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(Semantic{kind: MissingPartRole}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-BD-DSL-002 (PART role 必填) |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-056: DSL 序列化往返一致

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | DslSerializer |
| **前置条件** | 50 个随机生成 Ast |
| **输入** | serialize → parse → compare |
| **操作** | 属性测试 |
| **期望输出** | Ast 等价 (忽略 source_rule_refs 字段); 无信息丢失 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-BD-DSL-004 |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-057: DSL 接受所有 joint_type 枚举

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | DslValidator |
| **前置条件** | 5 个 dsl fixture: rotational, hinge, ball, slider, fixed |
| **输入** | validate 每个 |
| **操作** | 校验 |
| **期望输出** | 全部 Ok |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-BD-DSL-003 |
| **关联追踪** | UAI-DD-MOD-006, UAI-BD-DSL-003 |

#### UAI-UT-CASE-058: DSL 校验不执行编译 (边界)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DslValidator |
| **前置条件** | 语法/语义有效但 referenced part 不存在的 dsl |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Ok(Ast); reference 解析留待 Compiler, Validator 不报错 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DSL-003 (Validator 职责边界) |
| **关联追踪** | UAI-DD-MOD-006, UAI-DD-MOD-008 |

#### UAI-UT-CASE-059: 空 DSL 输入处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | DslValidator |
| **前置条件** | input = "" |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(Syntax{expected: 'STRUCTURE'}) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-006 |

#### UAI-UT-CASE-060: DSL source_rule_refs 必填 (UAI-DD-DSL-005)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DslSerializer |
| **前置条件** | Ast with missing source_rule_refs |
| **输入** | serialize |
| **操作** | 序列化 |
| **期望输出** | Err(ValidationFailure{field: source_rule_refs}); 序列化时强制检查 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DSL-005, UAI-FR-GRAM-002 (端到端可解释) |
| **关联追踪** | UAI-DD-MOD-006, UAI-DD-DSL-005 |


---

### MOD-007 (UAI-DD-MOD-007) — LLM Reasoning Adapter

**职责**: 封装 LLM Provider 调用, 输入 Structural Evidence, 输出 DSL 假设 + 置信度

**内部组件**: `EvidenceSummarizer`, `PromptComposer`, `LlmProviderClient`, `DslResponseParser`, `HypothesisRanker (初步)`

**关联追踪**: UAI-FR-AI-001~006, UAI-NFR-EXT-001, UAI-DD-IF-005, UAI-DD-SEQ-§5.2

**测试目标**:
- EvidenceSummarizer 压缩原始证据为 LLM 友好摘要 (UAI-FR-AI-001)
- PromptComposer 使用固定字段模板, 便于版本化与回归
- DslResponseParser 解析失败触发降级路径 (UAI-DD-MOD-007-FALLBACK)
- Provider 抽象: 切换 mock/real LLM 不修改业务代码

**测试用例**:

#### UAI-UT-CASE-061: EvidenceSummarizer 不含原始几何

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | EvidenceSummarizer |
| **前置条件** | GeometryEvidence 含 curvature_stats/thickness 等 30+ 字段 |
| **输入** | summarize(evidence) |
| **操作** | 压缩 |
| **期望输出** | 输出含统计摘要字符串, 不含 vertex/face 数组; token 数 < N (建议 < 2000) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-001 (严禁原始几何) |
| **关联追踪** | UAI-DD-MOD-007, UAI-FR-AI-001 |

#### UAI-UT-CASE-062: PromptComposer 模板固定字段

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PromptComposer |
| **前置条件** | 证据摘要 + SimilarPattern |
| **输入** | compose |
| **操作** | 组装 |
| **期望输出** | prompt 字符串含固定 key: system_role / evidence_summary / similar_patterns / output_schema_spec; 版本号 v{date} |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-001 (结构化输入) |
| **关联追踪** | UAI-DD-MOD-007 |

#### UAI-UT-CASE-063: LlmProviderClient 符合 §8.5 契约

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | LlmProviderClient |
| **前置条件** | Mock LLM 注入 (见 UAI-MOCK-001 Part C.1) |
| **输入** | invoke(evidence_summary, timeout_ms=5000) |
| **操作** | 调用 |
| **期望输出** | 调用 Mock 的 invoke; 传参一致; 返回 Result<List<DslCandidate>, LlmError> |
| **Mock 策略** | LlmProvider trait mock |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-DD-IF-005 |
| **关联追踪** | UAI-DD-MOD-007, UAI-DD-IF-005 |

#### UAI-UT-CASE-064: DslResponseParser 正常解析

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | DslResponseParser |
| **前置条件** | LLM 返回 JSON: {hypotheses: [{dsl, confidence, rules}]} |
| **输入** | parse(json) |
| **操作** | 解析 |
| **期望输出** | Ok(List<DslCandidate>) 含主+备选 (≥2) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-003 (多假设) |
| **关联追踪** | UAI-DD-MOD-007 |

#### UAI-UT-CASE-065: DslResponseParser 触发降级 (不可解析)

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | DslResponseParser, UAI-DD-MOD-007-FALLBACK |
| **前置条件** | LLM 返回非 JSON / 截断的字符串 |
| **输入** | parse(invalid_response) |
| **操作** | 解析失败 |
| **期望输出** | 返回 Err(UnparsableDsl); Fallback 路径产出规则驱动假设 (minimum viable dsl) |
| **Mock 策略** | 无 (Fallback 由 GrammarRuleEngine 真实生成) |
| **覆盖需求** | UAI-ERR-002, UAI-DD-SEQ-§5.2 |
| **关联追踪** | UAI-DD-MOD-007, UAI-DD-SEQ-§5.2 |

#### UAI-UT-CASE-066: HypothesisRanker 初步排序 (LLM 自报 conf)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | HypothesisRanker |
| **前置条件** | 3 个 DslCandidate, self_conf=[0.7, 0.9, 0.5] |
| **输入** | rank(candidates) |
| **操作** | 排序 |
| **期望输出** | 输出按 self_conf 降序; rank 字段填充 0, 1, 2 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-004 (可解释输出含 confidence) |
| **关联追踪** | UAI-DD-MOD-007 |

#### UAI-UT-CASE-067: LLM 超时返回 Timeout 错误

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | LlmProviderClient |
| **前置条件** | Mock LLM 阻塞 timeout_ms 后返回 |
| **输入** | invoke(evidence, timeout_ms=200) |
| **操作** | 调用 + 等待 |
| **期望输出** | Err(LlmError::Timeout) 接近 timeout_ms 时刻返回 (容差 ±50ms) |
| **Mock 策略** | LlmProvider mock 阻塞 |
| **覆盖需求** | UAI-ERR-002, UAI-DD-SEQ-§5.2 |
| **关联追踪** | UAI-DD-MOD-007, UAI-DD-IF-005 |

#### UAI-UT-CASE-068: 主备选假设数 >= 2 (UAI-FR-AI-003)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DslResponseParser, HypothesisRanker |
| **前置条件** | LLM 返回单假设 |
| **输入** | parse + rank |
| **操作** | 解析后检查 is_alternative 数量 |
| **期望输出** | 若返回 < 2, 触发补充生成至少 1 个备选; 否则在 ProcessingRun.warning 记录 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-003 |
| **关联追踪** | UAI-DD-MOD-007, UAI-FR-AI-003 |

#### UAI-UT-CASE-069: Provider 切换 (Mock → Local GPT4All)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | LlmProviderClient |
| **前置条件** | 配置切换 LlmProvider 实现 |
| **输入** | 同一 invoke 调用, 不同 impl |
| **操作** | 回归调用方代码 |
| **期望输出** | 调用方无修改; 输出结构一致 |
| **Mock 策略** | 两种 LlmProvider impl |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-DEPLOY-CONF-001 |
| **关联追踪** | UAI-DD-MOD-007 |

#### UAI-UT-CASE-070: PromptComposer 不泄露凭据

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | PromptComposer |
| **前置条件** | 运行环境含 API key env var |
| **输入** | compose |
| **操作** | 检查 prompt 字符串 |
| **期望输出** | prompt 字符串不含 API key / token / 任何凭据 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-002, UAI-DD-NFR-004 |
| **关联追踪** | UAI-DD-MOD-007, UAI-NFR-SEC-002 |


---

### MOD-008 (UAI-DD-MOD-008) — Rig Compiler

**职责**: 确定性编译 DSL → Structural Graph / Articulation Graph / Rig Graph / Skeleton / Constraints / Skinning Regions

**内部组件**: `DslToStructuralGraphCompiler`, `StructuralToArticulationCompiler`, `ArticulationToRigCompiler`, `SkeletonExporter`, `SkinningRegionEstimator`, `ConstraintExporter`

**关联追踪**: UAI-FR-DSL-003~004, UAI-FR-RIG-001~006, UAI-BD-FUNC-006, UAI-BD-FUNC-011

**测试目标**:
- 四段编译链严格确定性 (相同输入相同输出)
- 任一子阶段失败返回结构化 CompileError, 不产出部分 Rig
- SkeletonExporter 产出符合 §A.2 MVP 子集
- SkinningRegionEstimator MVP 简化算法正确性

**测试用例**:

#### UAI-UT-CASE-071: DSL → Structural Graph 编译正确

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | DslToStructuralGraphCompiler |
| **前置条件** | fixture: dsl/valid_arm_with_hinge.dsl |
| **输入** | compile |
| **操作** | 调用第一段 |
| **期望输出** | StructuralGraph { nodes, edges }; 节点数 = PART+SEGMENT 数; 边 = PART_OF + SYMMETRIC_WITH |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DSL-003, UAI-FR-RIG-001 |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-072: Structural → Articulation 关节映射

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | StructuralToArticulationCompiler |
| **前置条件** | StructuralGraph 含 JOINT 类型标注 (rotational/hinge/ball) |
| **输入** | compile |
| **操作** | 关节类型映射 |
| **期望输出** | ArticulationGraph { joints: [{type: Hinge, ...}, {type: Ball, ...}] }; type 一一对应 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001, UAI-BD-DSL-003 |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-073: Articulation → Universal Rig Graph 实例化

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ArticulationToRigCompiler |
| **前置条件** | ArticulationGraph 含 Hinge/Ball/Fixed 三种 |
| **输入** | compile |
| **操作** | 原语实例化 |
| **期望输出** | UniversalRigGraph 含对应原语实例; instance_id 唯一; type 字段正确 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-074: SkeletonExporter 导出 MVP 子集

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | SkeletonExporter |
| **前置条件** | UniversalRigGraph 含 Bone/Hinge/Ball Joint |
| **输入** | export(rig_graph) |
| **操作** | 导出 |
| **期望输出** | Skeleton { bones[], joints[] }; MVP 子集: 至少 Bone/Hinge/Ball 覆盖 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-003, UAI-REQ-§39 |
| **关联追踪** | UAI-DD-MOD-008, UAI-BD-FUNC-011 |

#### UAI-UT-CASE-075: 编译失败不产出部分 Rig (UAI-FR-DSL-003)

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | 全部 Compiler |
| **前置条件** | DslValidator 已通过, 但 ArticulationToRigCompiler 注入失败 (例如 ref 无效) |
| **输入** | compile |
| **操作** | 调用链 |
| **期望输出** | Err(CompileError{stage, reason, dsl_fragment_ref}); 不返回 partial_rig |
| **Mock 策略** | 无 (内部故障注入) |
| **覆盖需求** | UAI-FR-DSL-003 (确定性) |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-076: 编译输出含 source_rule_refs (可追溯)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 Compiler |
| **前置条件** | 任意 dsl with source_rule_refs |
| **输入** | compile |
| **操作** | 完整编译 |
| **期望输出** | RigGraph 每个节点继承 source_rule_refs; 不为空 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAM-002, UAI-BD-DSL-004 |
| **关联追踪** | UAI-DD-MOD-008, UAI-BD-DSL-004 |

#### UAI-UT-CASE-077: SkinningRegionEstimator MVP 简化算法

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | SkinningRegionEstimator |
| **前置条件** | FIX-001 (含 Skeleton 的人类网格) |
| **输入** | estimate(rig_graph, mesh) |
| **操作** | 区域划分 |
| **期望输出** | SkinningRegion[] 每个 region 关联 joint; 覆盖全部 mesh vertices (无 orphan) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-004 (MVP 简化) |
| **关联追踪** | UAI-DD-MOD-008, UAI-FR-RIG-004 |

#### UAI-UT-CASE-078: Skin Weights 归一化

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | SkinningRegionEstimator |
| **前置条件** | FIX-001 |
| **输入** | estimate |
| **操作** | 属性测试: 对所有顶点 |
| **期望输出** | Σ weight (per vertex) ≈ 1.0 (容差 ±0.01); weight ∈ [0, 1] |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-004, UAI-FR-PHY-006 (weight discontinuity) |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-079: ConstraintExporter 产出 Constraint 描述

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ConstraintExporter |
| **前置条件** | RigGraph 含 Hinge 关节 (有 axis + limits) |
| **输入** | export |
| **操作** | 导出 |
| **期望输出** | Constraint { joint_ref, type, axis, lower_limit, upper_limit }; limits 符合 DSL 标注 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-005 |
| **关联追踪** | UAI-DD-MOD-008 |

#### UAI-UT-CASE-080: 黄金主测试: 完整四段编译 (snapshot)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 Compiler |
| **前置条件** | golden_inputs/standard_human_arm.dae (含 DSL 中间表示) |
| **输入** | compile end-to-end |
| **操作** | snapshot 比对 |
| **期望输出** | 输出与 baseline snapshot 一致 (跨平台字节级一致, 浮点使用 deterministic mode) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-DSL-003 (确定性) |
| **关联追踪** | UAI-DD-MOD-008 |


---

### MOD-009 (UAI-DD-MOD-009) — Physics Validation Coordinator

**职责**: 协调物理引擎执行 Motion Probe / 仿真, 汇总 Validation Report

**内部组件**: `MotionProbeGenerator`, `PhysicsEngineClient`, `ValidationMetricsCollector`, `ValidationReportBuilder`

**关联追踪**: UAI-FR-PHY-001~009, UAI-NFR-EXT-001, UAI-DD-IF-005, UAI-DD-DATA-§3.4

**测试目标**:
- MotionProbeGenerator 对每个 Joint 生成标准化探测序列
- Provider 抽象: 切换 Mock/Real Physics 不修改业务代码
- ValidationReport 字段完整, MVP 三项必填 (Penetration/Stretching/Joint Instability)
- 物理引擎不可用时 validation_skipped=true (UAI-DD-SEQ-§5.2)

**测试用例**:

#### UAI-UT-CASE-081: MotionProbeGenerator 每个 Joint 独立探测

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MotionProbeGenerator |
| **前置条件** | RigGraph 含 3 个 Joint |
| **输入** | generate(rig_graph, config) |
| **操作** | 生成探测序列 |
| **期望输出** | MotionProbe 数 >= Joint 数; 每个 Joint 至少 1 个 Probe (轴向旋转 + 位移) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-PHY-001 |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-082: PhysicsEngineClient 符合 §8.5 契约

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PhysicsEngineClient |
| **前置条件** | Mock Physics (见 UAI-MOCK-001 Part C.2) |
| **输入** | simulate(rig, motion_probes, timeout_ms=10000) |
| **操作** | 调用 |
| **期望输出** | 调用 Mock simulate; 返回 Result<ValidationMetrics, PhysicsError> |
| **Mock 策略** | PhysicsEngine trait mock |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-DD-IF-005 |
| **关联追踪** | UAI-DD-MOD-009, UAI-DD-IF-005 |

#### UAI-UT-CASE-083: MVP 三项指标必填

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | Mock Physics 返回完整 ValidationMetrics |
| **输入** | build(metrics) |
| **操作** | 构建 |
| **期望输出** | Report 含 penetration_detected (Bool), stretching_score (Float32), joint_instability_score (Float32); 三项均非 null |
| **Mock 策略** | Mock Physics |
| **覆盖需求** | UAI-FR-PHY-002~004, UAI-REQ-§39 |
| **关联追踪** | UAI-DD-MOD-009, UAI-REQ-§39 |

#### UAI-UT-CASE-084: 物理引擎不可用降级 (validation_skipped)

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | Mock Physics 不可用 (返回连接错误, 非 LlmDegraded) |
| **输入** | simulate |
| **操作** | 调用失败处理 |
| **期望输出** | Report.validation_skipped=true, overall_pass=null (非 false!); degraded_mode_flags 含 PhysicsSkipped |
| **Mock 策略** | PhysicsEngine 不可用 |
| **覆盖需求** | UAI-DD-SEQ-§5.2, UAI-ERR-002 |
| **关联追踪** | UAI-DD-MOD-009, UAI-DD-SEQ-§5.2 |

#### UAI-UT-CASE-085: Penetration 检出触发 UAI-ERRC-3001

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | Mock Physics preset: penetration=true |
| **输入** | build |
| **操作** | 构建 |
| **期望输出** | Report.penetration_detected=true; 关联错误码 UAI-ERRC-3001; overall_pass=false |
| **Mock 策略** | Mock Physics (preset) |
| **覆盖需求** | UAI-FR-PHY-002, UAI-DD-ERRCODE-§9 |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-086: Joint Instability 检出触发 UAI-ERRC-3002

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | preset: joint_instability_score > 0.7 |
| **输入** | build |
| **操作** | 构建 |
| **期望输出** | Report.joint_instability_score > 0.7; 关联错误码 UAI-ERRC-3002 |
| **Mock 策略** | Mock Physics (preset) |
| **覆盖需求** | UAI-FR-PHY-004, UAI-DD-ERRCODE-§9 |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-087: MVP 范围: V1 项 (volume_loss) 可空

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | Mock Physics 不返回 V1 字段 |
| **输入** | build |
| **操作** | 构建 |
| **期望输出** | Report.volume_loss_score = None (V1); 序列化时字段缺失不报错 |
| **Mock 策略** | Mock Physics (MVP 模式) |
| **覆盖需求** | UAI-FR-PHY-003 (MVP 仅三项) |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-088: Provider 切换 (Mock → Real Physics)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PhysicsEngineClient |
| **前置条件** | 配置切换 Physics 实现 |
| **输入** | 同 simulate, 不同 impl |
| **操作** | 调用 |
| **期望输出** | 调用方无修改; 报告结构一致 |
| **Mock 策略** | 两种 PhysicsEngine impl |
| **覆盖需求** | UAI-NFR-EXT-001, UAI-DEPLOY-CONF-001 |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-089: 超时返回 PhysicsError::Timeout

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | PhysicsEngineClient |
| **前置条件** | Mock Physics 阻塞 timeout_ms |
| **输入** | simulate 设置 timeout=100ms |
| **操作** | 调用 + 等待 |
| **期望输出** | Err(PhysicsError::Timeout) 接近 timeout; 不挂起 |
| **Mock 策略** | Mock Physics 阻塞 |
| **覆盖需求** | UAI-ERR-002, UAI-DD-IF-005 |
| **关联追踪** | UAI-DD-MOD-009 |

#### UAI-UT-CASE-090: ValidationReport schema_version 一致

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ValidationReportBuilder |
| **前置条件** | 任意 |
| **输入** | build |
| **操作** | 检查 schema_version |
| **期望输出** | report.schema_version 等于当前 lib 常量; 与其他 Evidence 一致 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DATA-003 |
| **关联追踪** | UAI-DD-MOD-009, UAI-DD-DATA-§3.4 |


---

### MOD-010 (UAI-DD-MOD-010) — Confidence & Explanation Service

**职责**: 汇总证据/假设/验证, 产出结构化置信度 + 解释

**内部组件**: `EvidenceAggregator`, `ConfidenceCalculator`, `ExplanationComposer`

**关联追踪**: UAI-FR-CONF-001~003, UAI-DD-MOD-010-A, UAI-DD-ALG-003

**测试目标**:
- ConfidenceCalculator 按加权公式计算 final_confidence
- 正负证据区分 (UAI-FR-CONF-002)
- 降级模式下 (LlmDegraded/PhysicsSkipped) 相应分量降权, 不虚报高置信度
- 可解释输出含 Alternative + Reason + Validation Result

**测试用例**:

#### UAI-UT-CASE-091: ConfidenceCalculator 加权计算

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | rule_evidence=0.8, retrieval_sim=0.6, llm_conf=0.7, physics_score=0.9 |
| **输入** | calculate(weights=[0.3, 0.2, 0.2, 0.3]) |
| **操作** | 计算 |
| **期望输出** | final = 0.3·0.8 + 0.2·0.6 + 0.2·0.7 + 0.3·0.9 = 0.78 (容差 ±0.01) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001, UAI-DD-MOD-010-A |
| **关联追踪** | UAI-DD-MOD-010, UAI-DD-ALG-003 |

#### UAI-UT-CASE-092: LlmDegraded 降权 (非置零)

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | llm_self_confidence = null (degraded) |
| **输入** | calculate |
| **操作** | 降权逻辑 |
| **期望输出** | llm 分量权重降低 (建议 0.5x); 其他分量归一化; final 仍为有效值 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-SEQ-§5.2 (LlmDegraded 不虚报) |
| **关联追踪** | UAI-DD-MOD-010, UAI-DD-SEQ-§5.2 |

#### UAI-UT-CASE-093: PhysicsSkipped 降权

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | validation_skipped=true |
| **输入** | calculate |
| **操作** | 降权 |
| **期望输出** | physics 分量降权 (建议 0.5x); final ∈ [0, 1] |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-SEQ-§5.2 (PhysicsSkipped 不虚报) |
| **关联追踪** | UAI-DD-MOD-010, UAI-DD-SEQ-§5.2 |

#### UAI-UT-CASE-094: 正负证据区分 (UAI-FR-CONF-002)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | EvidenceAggregator |
| **前置条件** | 假设 h 含: positive=[rule_evidence, retrieval_match], negative=[no_motion_data, low_symmetry] |
| **输入** | aggregate |
| **操作** | 汇总 |
| **期望输出** | Explanation.positive_evidence 与 .negative_evidence 分别填充, 互不混合 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-002 |
| **关联追踪** | UAI-DD-MOD-010 |

#### UAI-UT-CASE-095: ExplanationComposer 结构化输出

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ExplanationComposer |
| **前置条件** | 含多假设 + 验证报告的输入 |
| **输入** | compose |
| **操作** | 生成解释 |
| **期望输出** | Explanation { confidence, positive_evidence, negative_evidence, alternatives_summary, reason, validation_result } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001 (五要素) |
| **关联追踪** | UAI-DD-MOD-010 |

#### UAI-UT-CASE-096: rank_hypotheses 排序稳定

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | ConfidenceCalculator (与 rank 联动) |
| **前置条件** | 10 个假设, random final_conf ∈ [0, 1] |
| **输入** | rank_hypotheses |
| **操作** | 属性测试 |
| **期望输出** | 严格降序; ties 维持原始顺序 (stable sort); rank 字段填充 0..N-1 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001, UAI-DD-ALG-003 |
| **关联追踪** | UAI-DD-MOD-010, UAI-DD-ALG-003 |

#### UAI-UT-CASE-097: 空假设列表安全返回

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | EvidenceAggregator |
| **前置条件** | hypotheses = [] |
| **输入** | aggregate |
| **操作** | 调用 |
| **期望输出** | Ok(EmptyExplanation) 不 panic |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-010 |

#### UAI-UT-CASE-098: 置信度越界保护 [0, 1]

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | 100 组随机输入 (含极端值) |
| **输入** | calculate |
| **操作** | 属性测试 |
| **期望输出** | final_confidence ∈ [0.0, 1.0]; 若 > 1 clamp 至 1; 若 < 0 clamp 至 0 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001 (有效置信度) |
| **关联追踪** | UAI-DD-MOD-010 |

#### UAI-UT-CASE-099: Confidence Calibration 离线评估支持 (UAI-FR-CONF-003)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | calibration_dataset (predicted, actual) 100 对 |
| **输入** | export_calibration_data |
| **操作** | 导出 calibration 数据 |
| **期望输出** | 可计算 ECE / Brier Score; 数据可序列化为 JSON |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-003 |
| **关联追踪** | UAI-DD-MOD-010, UAI-REQ-OI-02 |

#### UAI-UT-CASE-100: 多假设竞争: 高规则证据但低 physics 评分

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ConfidenceCalculator |
| **前置条件** | h1: rule=0.9, physics=0.2; h2: rule=0.5, physics=0.95 |
| **输入** | rank |
| **操作** | 排序 |
| **期望输出** | 当 physics 权重 > rule 权重时, h2 rank 更靠前 (验证权重敏感性) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-CONF-001, UAI-DD-ALG-003 |
| **关联追踪** | UAI-DD-MOD-010 |


---

### MOD-011 (UAI-DD-MOD-011) — Human-in-the-loop Correction Service

**职责**: 接收人工修正, 关联原始判断/修正结果/验证分数, 写入 Experience Graph

**内部组件**: `CorrectionRequestValidator`, `CorrectionSnapshotBuilder`, `CorrectionPersister`

**关联追踪**: UAI-FR-HIL-001~005, UAI-DD-DATA-§3.5

**测试目标**:
- CorrectionRecord 含原始快照 (回溯) + 修正结果 + 物理分数 + 标识
- 修正目标引用校验 (防 orphan record)
- 用户体验字段 (user_id) 脱敏处理
- 记录支持多次修正迭代 (不覆盖历史)

**测试用例**:

#### UAI-UT-CASE-101: 正常修正记录写入

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CorrectionRequestValidator, CorrectionPersister |
| **前置条件** | hypothesis_id 有效 (已存在); corrected_value 合法 |
| **输入** | submit_correction(req) |
| **操作** | 写入 |
| **期望输出** | Ok(correction_id); CorrectionRecord 写入 Experience Graph; 字段完整 |
| **Mock 策略** | ExperienceGraphStore trait |
| **覆盖需求** | UAI-FR-HIL-001 |
| **关联追踪** | UAI-DD-MOD-011, UAI-DD-DATA-§3.5 |

#### UAI-UT-CASE-102: 无效 hypothesis_id 拒绝

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | CorrectionRequestValidator |
| **前置条件** | hypothesis_id 不存在 |
| **输入** | submit_correction |
| **操作** | 校验 |
| **期望输出** | Err(InvalidTarget{hypothesis_id, reason: 'not found'}) |
| **Mock 策略** | ExperienceGraphStore 返回 None |
| **覆盖需求** | UAI-FR-HIL-001, UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-011 |

#### UAI-UT-CASE-103: 原始 AI 判断快照完整

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CorrectionSnapshotBuilder |
| **前置条件** | 已有 hypothesis 含 dsl/structural_graph/rig_graph/confidence |
| **输入** | build_snapshot(hypothesis) |
| **操作** | 快照构建 |
| **期望输出** | snapshot 含全部 hypothesis 字段; 可独立反序列化 (Pattern Mining 离线消费) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-003, UAI-FR-HIL-004 |
| **关联追踪** | UAI-DD-MOD-011, UAI-FR-LEARN-001 |

#### UAI-UT-CASE-104: physics_score_at_correction 准确记录

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CorrectionPersister |
| **前置条件** | 修正时刻的 ValidationReport 已存在 |
| **输入** | submit_correction(req with validation_report_id) |
| **操作** | 关联写入 |
| **期望输出** | CorrectionRecord.physics_score_at_correction = 该 validation_report 的 overall_score |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-003 |
| **关联追踪** | UAI-DD-MOD-011, UAI-FR-HIL-003 |

#### UAI-UT-CASE-105: 修正原因结构化标签 (UAI-FR-HIL-002)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CorrectionPersister |
| **前置条件** | reason_tags = ['joint_position_wrong'] |
| **输入** | submit_correction |
| **操作** | 写入 |
| **期望输出** | Record.reason_tags 包含该标签; reason_text 可选 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-002 |
| **关联追踪** | UAI-DD-MOD-011 |

#### UAI-UT-CASE-106: user_id 脱敏

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | CorrectionPersister |
| **前置条件** | corrected_by = 'user@example.com' (邮箱) |
| **输入** | submit_correction |
| **操作** | 写入 |
| **期望输出** | Record.corrected_by 存储为脱敏值 (e.g. hash or 'user_<short_hash>'); 不存明文邮箱 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-002, UAI-DD-DATA-§3.5 |
| **关联追踪** | UAI-DD-MOD-011, UAI-NFR-SEC-002 |

#### UAI-UT-CASE-107: 多次修正迭代 (不覆盖)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CorrectionPersister |
| **前置条件** | 同一 hypothesis_id 已存在 correction_id=1 |
| **输入** | submit_correction(同 hypothesis_id, 新 corrected_value) |
| **操作** | 再次写入 |
| **期望输出** | 产生新 correction_id=2; 旧 correction_id=1 仍可查询; 不覆盖 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-001, UAI-DD-REL-002 |
| **关联追踪** | UAI-DD-MOD-011, UAI-DD-REL-§4 |

#### UAI-UT-CASE-108: final_accepted 标记

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CorrectionPersister |
| **前置条件** | Artist 提交 final accepted 结果 |
| **输入** | submit_correction with final_accepted=true |
| **操作** | 写入 |
| **期望输出** | Record.final_accepted=true; 可被查询为'最终采纳'结果 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-001 |
| **关联追踪** | UAI-DD-MOD-011 |

#### UAI-UT-CASE-109: 聚焦不确定区域标记 (UAI-FR-HIL-005)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CorrectionRequestValidator (输出低置信度假设列表) |
| **前置条件** | 已有 hypotheses, 多个 final_confidence < 0.5 |
| **输入** | list_low_confidence_hypotheses(threshold=0.5) |
| **操作** | 查询 |
| **期望输出** | 返回低置信度假设列表; 与 UI/CLI 配合供 Artist 优先审查 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-HIL-005 |
| **关联追踪** | UAI-DD-MOD-011, UAI-FR-HIL-005 |

#### UAI-UT-CASE-110: Provider 抽象: ExperienceGraphStore 可替换

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CorrectionPersister |
| **前置条件** | In-memory vs Persistent 两种 impl |
| **输入** | 同 submit_correction, 不同 impl |
| **操作** | 调用 |
| **期望输出** | 调用方无修改; Record 写入两个不同 store 一致 |
| **Mock 策略** | 两种 ExperienceGraphStore impl |
| **覆盖需求** | UAI-NFR-EXT-001 |
| **关联追踪** | UAI-DD-MOD-011 |


---

### MOD-012 (UAI-DD-MOD-012) — Learning Loop / Pattern Mining Worker

**职责**: 离线/异步从 Experience Graph 挖掘 Pattern/Rule, 回写 Pattern Graph

**内部组件**: `ExperienceScanner`, `PatternAbstractor`, `PatternGraphWriter`

**关联追踪**: UAI-FR-LEARN-001~003, UAI-FR-GRAPH-003, UAI-DD-ALG-004

**测试目标**:
- ExperienceScanner 增量扫描基于 schema_version + 时间戳
- PatternAbstractor 聚类 + 规则归纳, support_count >= MIN_SUPPORT
- Pattern 版本管理 (pattern_version 递增)
- 失败案例保留, 不被静默丢弃 (UAI-FR-LEARN-002)

**测试用例**:

#### UAI-UT-CASE-111: ExperienceScanner 增量扫描

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ExperienceScanner |
| **前置条件** | ExperienceGraph 100 条记录, cursor=t |
| **输入** | scan(since=t, schema_version=current) |
| **操作** | 扫描 |
| **期望输出** | 仅返回 t 之后且 schema_version 匹配的记录; 不重复扫描 |
| **Mock 策略** | ExperienceGraphStore mock |
| **覆盖需求** | UAI-FR-LEARN-001, UAI-DATA-003 |
| **关联追踪** | UAI-DD-MOD-012 |

#### UAI-UT-CASE-112: PatternAbstractor 聚类生成 Pattern

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | PatternAbstractor |
| **前置条件** | 20 条相似 experience_records (相同 condition_signature) |
| **输入** | abstract(records, MIN_SUPPORT=10) |
| **操作** | 聚类 |
| **期望输出** | 产生 1 个 Pattern; support_count=20; condition_signature 稳定 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAPH-003, UAI-DD-ALG-004 |
| **关联追踪** | UAI-DD-MOD-012, UAI-DD-ALG-004 |

#### UAI-UT-CASE-113: PatternAbstractor support 不足不生成

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | PatternAbstractor |
| **前置条件** | 5 条相似 (MIN_SUPPORT=10) |
| **输入** | abstract |
| **操作** | 聚类 |
| **期望输出** | 不生成 Pattern; 返回 Ok(无变化) 或 Err(InsufficientSupport); 不写 Pattern Graph |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-ALG-004, UAI-FR-GRAPH-003 |
| **关联追踪** | UAI-DD-MOD-012 |

#### UAI-UT-CASE-114: Pattern 版本递增

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | PatternGraphWriter |
| **前置条件** | 已有 Pattern(pattern_id=X, pattern_version=3) |
| **输入** | update_pattern(new_cluster) |
| **操作** | 更新 |
| **期望输出** | 新 Pattern: pattern_id=X, pattern_version=4; 旧版本仍可查询 (不覆盖) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-LEARN-003, UAI-DATA-003 |
| **关联追踪** | UAI-DD-MOD-012, UAI-FR-LEARN-003 |

#### UAI-UT-CASE-115: 失败案例保留参与挖掘 (UAI-FR-LEARN-002)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ExperienceScanner, PatternAbstractor |
| **前置条件** | ExperienceGraph 含 5 条 failed_validation + 5 条 corrected_by_human |
| **输入** | scan + abstract |
| **操作** | 扫描+挖掘 |
| **期望输出** | 失败/修正案例被纳入聚类; 产生的 Pattern 体现「失败模式」或「修正模式」 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-LEARN-002 |
| **关联追踪** | UAI-DD-MOD-012, UAI-FR-LEARN-002 |

#### UAI-UT-CASE-116: Counterexample 关联

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | PatternAbstractor |
| **前置条件** | Pattern A 含 counterexample 1 条 (相同 signature 但结论相反) |
| **输入** | abstract |
| **操作** | 挖掘 |
| **期望输出** | Pattern A.counterexample_refs 含该条引用 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAPH-003, UAI-DD-DATA-§3.6 |
| **关联追踪** | UAI-DD-MOD-012, UAI-DD-DATA-§3.6 |

#### UAI-UT-CASE-117: Pattern deprecation 不物理删除

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | PatternGraphWriter |
| **前置条件** | Pattern X 已被 update_pattern 替换为 V2 |
| **输入** | deprecate(X) |
| **操作** | 弃用 |
| **期望输出** | Pattern X 状态 = Deprecated (而非物理删除); 历史假设仍可追溯到 X |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-REL-§4, UAI-FR-GRAPH-003 |
| **关联追踪** | UAI-DD-MOD-012, UAI-DD-REL-§4 |

#### UAI-UT-CASE-118: Pattern 抽象的不变量

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | PatternAbstractor |
| **前置条件** | 30 组随机 experience_records (含高斯聚类) |
| **输入** | abstract |
| **操作** | 属性测试 |
| **期望输出** | (1) 支持数 ≥ MIN_SUPPORT; (2) confidence ∈ [0, 1]; (3) evidence_refs 非空; (4) support_count 与 evidence_refs 长度一致 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-GRAPH-003, UAI-DD-DATA-§3.6 |
| **关联追踪** | UAI-DD-MOD-012 |

#### UAI-UT-CASE-119: Worker 异步执行不阻塞主流程

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 (异步执行) |
| **前置条件** | 后台 Worker 进程 |
| **输入** | start_worker() |
| **操作** | 启动 |
| **期望输出** | Worker 独立调度 (e.g. tokio::spawn); 不阻塞 ProcessingRun 主流程; 失败仅记录日志 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-PERF-002, UAI-BD-FUNC-010 |
| **关联追踪** | UAI-DD-MOD-012, UAI-BD-FUNC-010 |

#### UAI-UT-CASE-120: 数据保留策略 (UAI-DATA-004)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ExperienceScanner |
| **前置条件** | ExperienceGraph 大量历史记录 |
| **输入** | scan with retention_policy |
| **操作** | 扫描 + 归档 |
| **期望输出** | 不主动清理失败案例; 仅在显式 archive 调用下归档 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DATA-004 |
| **关联追踪** | UAI-DD-MOD-012, UAI-DATA-004 |


---

### MOD-013 (UAI-DD-MOD-013) — API Gateway / CLI

**职责**: 对外暴露资产提交/结果查询/修正提交接口; CLI 为 MVP 主要交互形态

**内部组件**: `RequestRouter`, `RequestSchemaValidator`, `ResponseSerializer`, `CliCommandDispatcher`

**关联追踪**: UAI-API-001~004, UAI-DD-IF-001~004, UAI-BD-IF-005, UAI-NFR-OBS-002

**测试目标**:
- RequestSchemaValidator 字段级校验 (对应 §8.1-8.3)
- ResponseSerializer 三段式封装 (status/data/error)
- CLI 子命令映射正确 (submit/status/result/correct/batch-submit/export)
- 请求路由到内部模块 1:1 (无业务逻辑)

**测试用例**:

#### UAI-UT-CASE-121: CLI submit 子命令映射

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CliCommandDispatcher |
| **前置条件** | uai submit test.obj --type static_mesh |
| **输入** | CLI parse + dispatch |
| **操作** | 调用 UAI-DD-IF-001 |
| **期望输出** | 请求字段: asset_content_ref, asset_type=StaticMesh; 响应 run_id, status=Accepted |
| **Mock 策略** | 无 (CLI 调内部模块) |
| **覆盖需求** | UAI-API-001, UAI-DD-IF-001 |
| **关联追踪** | UAI-DD-MOD-013, UAI-DD-IF-001 |

#### UAI-UT-CASE-122: CLI status / result 子命令

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CliCommandDispatcher |
| **前置条件** | uai status <run_id> / uai result <run_id> |
| **输入** | CLI parse + dispatch |
| **操作** | 调用 UAI-DD-IF-002 |
| **期望输出** | 请求: run_id; 响应: status, structural_part_graph, hypotheses 摘要, validation_reports, confidence_data, degraded_mode_flags |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-002, UAI-DD-IF-002 |
| **关联追踪** | UAI-DD-MOD-013 |

#### UAI-UT-CASE-123: CLI correct 子命令

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | CliCommandDispatcher |
| **前置条件** | uai correct <hypothesis_id> --value <...> |
| **输入** | CLI parse + dispatch |
| **操作** | 调用 UAI-DD-IF-003 |
| **期望输出** | 请求: hypothesis_id, corrected_value; 响应: correction_id, accepted |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-003, UAI-DD-IF-003 |
| **关联追踪** | UAI-DD-MOD-013 |

#### UAI-UT-CASE-124: CLI batch-submit 异步队列

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CliCommandDispatcher |
| **前置条件** | uai batch-submit <dir> 含 10 个 .obj |
| **输入** | CLI parse + 异步循环 |
| **操作** | 10 次 UAI-DD-IF-001 |
| **期望输出** | 10 个 run_id; 不阻塞; 顺序或并行由实现决定 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-PERF-002, UAI-API-004 |
| **关联追踪** | UAI-DD-MOD-013, UAI-NFR-PERF-002 |

#### UAI-UT-CASE-125: CLI export 子命令

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CliCommandDispatcher |
| **前置条件** | uai export <run_id> --format skeleton |
| **输入** | CLI parse + 调用 UAI-BD-FUNC-011 导出 |
| **操作** | 导出 |
| **期望输出** | 本地文件: skeleton.fbx (或指定格式); 包含 Universal Rig 子集 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-003, UAI-BD-FUNC-011 |
| **关联追踪** | UAI-DD-MOD-013, UAI-DD-IF-004 |

#### UAI-UT-CASE-126: RequestSchemaValidator 字段级校验

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | RequestSchemaValidator |
| **前置条件** | 提交请求缺 asset_type 字段 |
| **输入** | validate |
| **操作** | 校验 |
| **期望输出** | Err(ValidationError{field: 'asset_type', reason: 'required'}); 不进入内部模块 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-001, UAI-ERR-001, UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-013, UAI-DD-IF-001 |

#### UAI-UT-CASE-127: ResponseSerializer 三段式封装

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | ResponseSerializer |
| **前置条件** | 内部模块返回 Result<T, E> |
| **输入** | serialize |
| **操作** | 封装 |
| **期望输出** | Ok 时: {status: Success, data, error: null}; Err 时: {status: Error, data: null, error: {code, message, stage}} |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-IF-§8.0, UAI-ERR-001 |
| **关联追踪** | UAI-DD-MOD-013, UAI-DD-IF-§8.0 |

#### UAI-UT-CASE-128: RequestRouter 1:1 路由到内部模块

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | RequestRouter |
| **前置条件** | 请求 ID = UAI-API-001 (submit) |
| **输入** | route |
| **操作** | 路由 |
| **期望输出** | 路由到 UAI-BD-FUNC-001 (Ingestion); 路由映射表静态可验证 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-001~005, UAI-BD-IF-001~004 |
| **关联追踪** | UAI-DD-MOD-013, UAI-BD-IF-§7 |

#### UAI-UT-CASE-129: CLI 错误友好提示 (UAI-NFR-OBS-001)

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CliCommandDispatcher, ResponseSerializer |
| **前置条件** | 提交不存在的文件 |
| **输入** | uai submit nonexistent.obj |
| **操作** | 调用 |
| **期望输出** | stderr 友好错误: 'Error: file not found: nonexistent.obj'; 非 panic / stack trace |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-OBS-001, UAI-ERR-003 |
| **关联追踪** | UAI-DD-MOD-013 |

#### UAI-UT-CASE-130: V1+: API Gateway 网络层 (HTTP/gRPC)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | RequestRouter (V1+ 网络层扩展) |
| **前置条件** | V1+ 实现: HTTP server (e.g. axum) |
| **输入** | POST /v1/assets (JSON) |
| **操作** | HTTP 请求 |
| **期望输出** | 字段映射与 CLI 一致; 状态码对应 status (200 Success, 400 Rejected, 500 Error) |
| **Mock 策略** | HTTP test client |
| **覆盖需求** | UAI-API-001~005 (V1+ 网络化) |
| **关联追踪** | UAI-DD-MOD-013, UAI-BD-NFR-005 |


---

## 11. 测试用例 (V1+ 扩展)

V1+ 范围扩展点 (DCC 集成层、新输入类型、新输出原语、API 网络层) 的单元测试设计, 编号 UAI-UT-CASE-131~170。

### UAI-DD-DCC-001~004 — DCC 通用集成层 (UAI-DD-DCC-*)

**职责**: 双通道适配主流 3D 软件: 原生脚本通道 (优先) + RPA 通道 (兜底)

**内部组件**: `DccSession`, `NativeBindingRegistry`, `UiAutomationProfileRegistry`, `USOPCompiler (DCC 端)`, `RpaChannel`, `NativeScriptingChannel`

**关联追踪**: UAI-API-005 (DCC 集成预留), UAI-DD-§11.5, OI-06

**测试目标**:
- USOP 抽象层与 Provider 接口一致
- 能力探测优先 Native, 失败时回退 RPA
- RPA 默认禁用, 须显式启用
- 失败/超时计入既有 degraded_mode_flags (DccRpaFallbackUsed/DccRpaOperationFailed)

**测试用例**:

#### UAI-UT-CASE-131: USOP 编译为各 DCC 原生脚本

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | NativeBindingRegistry |
| **前置条件** | DCC registry 含 Maya/Blender/Houdini 绑定 |
| **输入** | compile_usop(usop, target_dcc='Maya') |
| **操作** | 调用 |
| **期望输出** | 返回 Maya MEL/Python 脚本字符串; 不同 DCC 输出不同但语义等价 |
| **Mock 策略** | Mock DCC session |
| **覆盖需求** | UAI-DD-DCC-002, UAI-DD-DCC-001 |
| **关联追踪** | UAI-DD-§11.5.2, UAI-DD-DCC-001 |

#### UAI-UT-CASE-132: 能力探测: Native 优先

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | select_channel |
| **前置条件** | Maya 在 Native registry 中 |
| **输入** | select_channel('Maya', 'CreateJoint') |
| **操作** | 调用 |
| **期望输出** | 返回 NativeScriptingChannel; 不调用 RPA |
| **Mock 策略** | Spy on RPA |
| **覆盖需求** | UAI-DD-DCC-000 (Native 优先) |
| **关联追踪** | UAI-DD-§11.5.3, UAI-DD-DCC-002 |

#### UAI-UT-CASE-133: 能力探测: Native 缺失回退 RPA

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | select_channel |
| **前置条件** | 某老旧 DCC 不在 Native registry, 但在 RPA profile registry |
| **输入** | select_channel('LegacyDCC', 'CreateJoint') |
| **操作** | 调用 |
| **期望输出** | 返回 RpaChannel; 标记 DccRpaFallbackUsed |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-000, UAI-DD-DCC-002 |
| **关联追踪** | UAI-DD-§11.5.3 |

#### UAI-UT-CASE-134: RPA 默认禁用

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | select_channel |
| **前置条件** | RPA channel 未在 config 中启用 |
| **输入** | select_channel (尝试 RPA 路径) |
| **操作** | 调用 |
| **期望输出** | 返回 Unsupported(reason: 'rpa_disabled') 或 Err; 不静默激活 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-004 (默认禁用) |
| **关联追踪** | UAI-DD-§11.5.5, UAI-DD-DCC-004 |

#### UAI-UT-CASE-135: RPA UiAccessibilityLocator 优先于图像匹配

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | UiAccessibilityLocator |
| **前置条件** | DCC 软件有可访问性 API |
| **输入** | locate(control_id='Joint_Button') |
| **操作** | 调用 |
| **期望输出** | 优先返回 Accessibility tree 找到的节点; 不调用 ImageFallbackLocator |
| **Mock 策略** | Spy on ImageFallbackLocator |
| **覆盖需求** | UAI-DD-DCC-003 (Accessibility 优先) |
| **关联追踪** | UAI-DD-§11.5.4, UAI-DD-DCC-003 |

#### UAI-UT-CASE-136: RPA StateVerifier 闭环验证

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | StateVerifier |
| **前置条件** | 执行 CreateJoint 后 |
| **输入** | verify_state(expected: joint_created) |
| **操作** | 调用 |
| **期望输出** | 读取场景大纲/属性面板; 匹配到 joint 即 Ok; 否则 Err |
| **Mock 策略** | Mock DCC session state |
| **覆盖需求** | UAI-DD-DCC-003 (闭环验证) |
| **关联追踪** | UAI-DD-§11.5.4 |

#### UAI-UT-CASE-137: SessionRecorder 记录操作序列

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | SessionRecorder |
| **前置条件** | RPA 执行 N 步操作 |
| **输入** | execute_and_record |
| **操作** | 执行 + 记录 |
| **期望输出** | recording 数组含 N 步操作 + 每步验证结果; 可重放 (供失败分析) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-003, UAI-NFR-OBS-002 |
| **关联追踪** | UAI-DD-§11.5.4, UAI-NFR-OBS-002 |

#### UAI-UT-CASE-138: 预演/可回滚检查点

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | RPA 沙箱 (V1+ 设计方向) |
| **前置条件** | 目标 DCC 支持场景快照 |
| **输入** | execute_with_checkpoint |
| **操作** | 执行 |
| **期望输出** | 先 snapshot; 失败时 rollback 到 snapshot; 成功时 commit |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-004 (可回滚) |
| **关联追踪** | UAI-DD-§11.5.5, UAI-DD-DCC-004 |

#### UAI-UT-CASE-139: DCC 错误码 (UAI-ERRC-5001~5003)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 全部 |
| **前置条件** | 各错误场景 |
| **输入** | 各错误触发 |
| **操作** | 调用 |
| **期望输出** | 5001 原生绑定缺失; 5002 RPA 定位失败; 5003 RPA 状态校验不通过 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-DD-DCC-§11.5.6, UAI-ERRC-§9 |
| **关联追踪** | UAI-DD-§11.5.6 |

#### UAI-UT-CASE-140: DCC Provider 独立进程隔离

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | DCC Runtime |
| **前置条件** | DCC Provider 进程与 Rust Core 进程分离 |
| **输入** | IPC 通信 |
| **操作** | 跨进程调用 |
| **期望输出** | 通信仅通过序列化数据; 不共享 Rust Core 内存; 进程崩溃不污染 Core |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-RUST-003, UAI-DD-DCC-004 |
| **关联追踪** | UAI-DD-§11.5.5, UAI-NFR-RUST-003 |


---

### V1-INPUT — 新输入类型适配层 (Point Cloud / 3DGS / Video / Mocap, UAI-REQ-附录A.1)

**职责**: 扩展 Ingestion 接受非 Mesh 输入, 通过统一抽象转为内部表示

**内部组件**: `PointCloudAdapter`, `ThreeDGSAdapter`, `VideoAdapter`, `MocapAdapter`, `InputTypeRouter`

**关联追踪**: UAI-REQ-§13, 附录A.1, UAI-ERRC-1001 (格式不支持)

**测试目标**:
- 每种输入类型的 Adapter 独立单元测试
- Adapter 输出为统一 InternalMesh 或新 InternalPointCloud / InternalSequence
- 输入类型与 Adapter 路由 1:1
- V1+ 范围覆盖率目标: 0.70/0.60 (初期)

**测试用例**:

#### UAI-UT-CASE-141: PointCloudAdapter 输出统一表示

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | PointCloudAdapter |
| **前置条件** | fixture: pointcloud/v1/clean_plant.ply |
| **输入** | ingest(file, PointCloud) |
| **操作** | 解析 + 表面重建 |
| **期望输出** | Ok(InternalPointCloud { points[], normals[], density }) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-§13, UAI-REQ-附录A.1 |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-142: VideoAdapter 提取 Motion Evidence

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | VideoAdapter |
| **前置条件** | fixture: video/v1/walking_figure.mp4 |
| **输入** | ingest(file, Video) |
| **操作** | 逐帧 + 特征点追踪 |
| **期望输出** | Ok(InternalSequence { frames[], motion_vectors[] }) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-附录A.1, UAI-FR-DEC-007 |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-143: 3DGSAdapter 高斯球解析

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ThreeDGSAdapter |
| **前置条件** | fixture: 3dgs/v1/scene.ply |
| **输入** | ingest(file, ThreeDGS) |
| **操作** | 解析高斯参数 |
| **期望输出** | Ok(InternalGaussianSet { gaussians[] }) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-附录A.1 (Research) |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-144: MocapAdapter BVH/FBX 解析

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MocapAdapter |
| **前置条件** | fixture: mocap/v1/walk.bvh |
| **输入** | ingest(file, Mocap) |
| **操作** | 骨骼层级 + 帧数据 |
| **期望输出** | Ok(InternalMocap { skeleton_hierarchy, frames[] }) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-附录A.1 (Research→V1) |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-145: InputTypeRouter 路由分发

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | InputTypeRouter |
| **前置条件** | type=PointCloud, file=ply |
| **输入** | route(file, type) |
| **操作** | 路由 |
| **期望输出** | 调用 PointCloudAdapter; 不调用 MeshParser |
| **Mock 策略** | Spy on adapters |
| **覆盖需求** | UAI-REQ-附录A.1 (V1+ 多类型) |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-146: 未知输入类型拒绝

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | InputTypeRouter |
| **前置条件** | type=Hologram (虚构) |
| **输入** | route |
| **操作** | 调用 |
| **期望输出** | Err(UnsupportedInputType) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERRC-1001 |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-147: Adapter 失败不污染其他 Adapter

| 项目 | 内容 |
|---|---|
| **类别** | error |
| **关联组件** | InputTypeRouter |
| **前置条件** | PointCloudAdapter 注入失败 |
| **输入** | route(PC file, PointCloud) |
| **操作** | 调用 |
| **期望输出** | Err; 不影响其他 Adapter 的注册/路由表 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-ERR-002 |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-148: VideoAdapter Motion 证据压缩

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | VideoAdapter, EvidenceSummarizer |
| **前置条件** | 30s 视频 → 900 帧 |
| **输入** | ingest + extract_motion_evidence |
| **操作** | 完整 |
| **期望输出** | motion_evidence 长度 < 100 (摘要后); 原始帧不暴露给 LLM |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-AI-001 (严禁原始数据) |
| **关联追踪** | UAI-REQ-附录A.1, UAI-FR-AI-001 |

#### UAI-UT-CASE-149: Dynamic 3DGS 时序维度

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ThreeDGSAdapter |
| **前置条件** | fixture: 3dgs_dynamic/v1/anim.ply (含时间维) |
| **输入** | ingest(file, DynamicThreeDGS) |
| **操作** | 解析 |
| **期望输出** | Ok(InternalDynamicGaussianSet { gaussians_per_frame[] }) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-REQ-附录A.1 (Research) |
| **关联追踪** | UAI-REQ-附录A.1 |

#### UAI-UT-CASE-150: 新输入类型覆盖 Ingestion 完整性校验

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | 各 Adapter |
| **前置条件** | fixture: 损坏的 PC/Video/3DGS |
| **输入** | ingest |
| **操作** | 校验 |
| **期望输出** | 每个 Adapter 调用 IntegrityValidator; Err(IngestError::IntegrityViolation) |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-001 |
| **关联追踪** | UAI-DD-MOD-001, UAI-NFR-SEC-001 |


---

### V1-OUTPUT — 新输出原语编译器 (Muscle / Tendon / Cable / Soft Structure, UAI-REQ-附录A.2)

**职责**: 扩展 Rig Compiler 产出 Soft 原语, 不止 Bone/Rigid/Hinge/Ball Joint

**内部组件**: `MuscleExporter`, `TendonExporter`, `CableExporter`, `SoftStructureExporter`, `ProceduralDeformationCompiler`

**关联追踪**: UAI-REQ-§23, 附录A.2, UAI-FR-RIG-001~006

**测试目标**:
- Soft 原语导出字段完整且符合 Universal Rig Graph 表示
- 导出与已有 Bone/Hinge 等原语并存
- 可逆性: Universal Rig Graph → 导出 → Universal Rig Graph 语义等价

**测试用例**:

#### UAI-UT-CASE-151: MuscleExporter 产出 Muscle 原语

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | MuscleExporter |
| **前置条件** | DSL 含 muscle declaration |
| **输入** | export(rig_graph) |
| **操作** | 导出 |
| **期望输出** | Muscle { origin, insertion, max_force, activation_curve } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001, UAI-REQ-附录A.2 |
| **关联追踪** | UAI-REQ-§23, UAI-REQ-附录A.2 |

#### UAI-UT-CASE-152: TendonExporter 路线规划

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | TendonExporter |
| **前置条件** | DSL 含 tendon 路径 |
| **输入** | export |
| **操作** | 导出 |
| **期望输出** | Tendon { path[], anchor_points, friction_coefficient } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-REQ-§23 |

#### UAI-UT-CASE-153: CableExporter 多关节柔性

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | CableExporter |
| **前置条件** | DSL 含 cable 跨越多 joint |
| **输入** | export |
| **操作** | 导出 |
| **期望输出** | Cable { segments[], stiffness_per_segment, slack } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-REQ-§23 |

#### UAI-UT-CASE-154: SoftStructureExporter 弹性体参数

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | SoftStructureExporter |
| **前置条件** | DSL 含 soft_body region |
| **输入** | export |
| **操作** | 导出 |
| **期望输出** | SoftStructure { stiffness_matrix, damping, mass_distribution } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-REQ-§23 |

#### UAI-UT-CASE-155: ProceduralDeformationCompiler 规则驱动形变

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | ProceduralDeformationCompiler |
| **前置条件** | DSL 含 procedural_deform { trigger, fn } |
| **输入** | compile |
| **操作** | 编译 |
| **期望输出** | ProceduralDeform { trigger_condition, deform_function_ref } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-REQ-§23 |

#### UAI-UT-CASE-156: RetargetMapping 跨骨架映射

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | RetargetMappingExporter (V1+ 新增) |
| **前置条件** | 源骨架 + 目标骨架, 已知 joint name mapping |
| **输入** | export_retarget(src, tgt) |
| **操作** | 导出 |
| **期望输出** | RetargetMap { joint_pairs[], rest_pose_delta[] } |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-006 (V1/Research) |
| **关联追踪** | UAI-REQ-§23, UAI-FR-RIG-006 |

#### UAI-UT-CASE-157: Soft 原语与 Rigid 原语并存

| 项目 | 内容 |
|---|---|
| **类别** | happy-path |
| **关联组件** | 全部 Exporter |
| **前置条件** | UniversalRigGraph 同时含 Bone 与 Muscle |
| **输入** | export |
| **操作** | 导出 |
| **期望输出** | 导出结果含两类原语; 互不覆盖; 总数 = Bone 数 + Muscle 数 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001 |
| **关联追踪** | UAI-FR-RIG-001 |

#### UAI-UT-CASE-158: 导出 → Universal Rig 往返一致

| 项目 | 内容 |
|---|---|
| **类别** | property |
| **关联组件** | 全部 Exporter + Rig Compiler |
| **前置条件** | 50 个随机 rig graph |
| **输入** | export → parse_back |
| **操作** | 属性测试 |
| **期望输出** | 语义等价 (节点数/边数/类型一致); 字段顺序无关 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-FR-RIG-001, UAI-DATA-003 |
| **关联追踪** | UAI-FR-RIG-001 |

#### UAI-UT-CASE-159: 导出格式 (FBX) 中性序列化

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | SkeletonExporter (V1+ 扩展) |
| **前置条件** | FBX SDK 注入 (mock) |
| **输入** | export_skeleton(rig, format=FBX) |
| **操作** | 导出 |
| **期望输出** | FBX 文件含 Skeleton + Skinning; 可被 Maya/Blender 读取 |
| **Mock 策略** | FBX SDK mock |
| **覆盖需求** | UAI-FR-RIG-003 (V1 完整) |
| **关联追踪** | UAI-REQ-附录A.2 |

#### UAI-UT-CASE-160: DCC 导出闭环 (RIG-001 + DCC)

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | DCC Runtime + Exporter |
| **前置条件** | 目标 DCC=Blender; 启用 Native 通道 |
| **输入** | export_via_dcc(rig, dcc='Blender') |
| **操作** | 调用 |
| **期望输出** | USOP 序列经 Native channel 到达 Blender; 验证后导出; 含 Rigid + Soft |
| **Mock 策略** | Mock DCC session |
| **覆盖需求** | UAI-FR-RIG-001 + UAI-DD-DCC-001 |
| **关联追踪** | UAI-DD-§11.5 + UAI-FR-RIG-001 |


---

### V1-API — API Gateway 网络层 (UAI-NFR-EXT-001 + UAI-API-001~005 网络化)

**职责**: 对外提供 HTTP/gRPC 接口, 实现 MOD-013 的网络化形态 (CLI 与 API 并存)

**内部组件**: `HttpServer (axum/actix)`, `GrpcServer (可选)`, `ApiAuth`, `RateLimiter`, `OpenApiSpec`

**关联追踪**: UAI-NFR-EXT-001, UAI-API-001~005, UAI-NFR-SEC-001~003

**测试目标**:
- 请求字段映射与 CLI 一致 (UAI-DD-IF-001~004 复用)
- 状态码与 status 字段对应
- 认证/授权/限流策略独立测试
- OpenAPI 规范自动生成与人工维护对齐

**测试用例**:

#### UAI-UT-CASE-161: POST /v1/assets 字段映射

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | HttpServer |
| **前置条件** | HTTP request with multipart upload |
| **输入** | POST /v1/assets |
| **操作** | 路由 + 解析 |
| **期望输出** | 字段映射到 UAI-DD-IF-001 RequestSchemaValidator; 返回 200 + run_id |
| **Mock 策略** | HTTP test client (axum::TestServer) |
| **覆盖需求** | UAI-API-001 |
| **关联追踪** | UAI-DD-MOD-013 (V1+), UAI-API-001 |

#### UAI-UT-CASE-162: GET /v1/runs/:id 状态码语义

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | HttpServer |
| **前置条件** | run_id 存在/不存在/已完成 |
| **输入** | GET /v1/runs/{id} |
| **操作** | 调用 |
| **期望输出** | Accepted: 202; Completed: 200; Failed: 200 (with body); NotFound: 404 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-002, UAI-NFR-OBS-001 |
| **关联追踪** | UAI-API-002 |

#### UAI-UT-CASE-163: POST /v1/corrections 修正提交

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | HttpServer |
| **前置条件** | 有效 correction req |
| **输入** | POST /v1/corrections |
| **操作** | 调用 |
| **期望输出** | 200 + correction_id; 401 if unauthenticated |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-API-003, UAI-NFR-SEC-002 |
| **关联追踪** | UAI-API-003 |

#### UAI-UT-CASE-164: 认证 (JWT) 中间件

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | ApiAuth |
| **前置条件** | 无 token / 过期 token / 有效 token |
| **输入** | GET /v1/runs/{id} |
| **操作** | 调用 |
| **期望输出** | 无: 401; 过期: 401; 有效: 200 |
| **Mock 策略** | Mock Auth provider |
| **覆盖需求** | UAI-NFR-SEC-002 |
| **关联追踪** | UAI-NFR-SEC-002 |

#### UAI-UT-CASE-165: 限流 (Rate Limit)

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | RateLimiter |
| **前置条件** | 100 req/s, 持续 5s |
| **输入** | GET /v1/runs/{id} |
| **操作** | 调用 |
| **期望输出** | 前 ~100 通过, 之后 429 Too Many Requests |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-002 (运维安全) |
| **关联追踪** | UAI-NFR-SEC-002 |

#### UAI-UT-CASE-166: OpenAPI 规范与实现对齐

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | OpenApiSpec |
| **前置条件** | openapi.yaml in repo |
| **输入** | auto-validate against running server |
| **操作** | 测试 |
| **期望输出** | 所有 endpoints 严格匹配 spec; 字段类型一致; 错误响应 schema 匹配 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-OBS-001 (可观测) |
| **关联追踪** | UAI-NFR-OBS-001 |

#### UAI-UT-CASE-167: gRPC 通道 (V1+ 可选) 与 HTTP 字段一致

| 项目 | 内容 |
|---|---|
| **类别** | contract |
| **关联组件** | GrpcServer |
| **前置条件** | Proto 定义与 openapi 对齐 |
| **输入** | gRPC SubmitAsset |
| **操作** | 调用 |
| **期望输出** | 返回字段与 HTTP 路径相同 (语义一致) |
| **Mock 策略** | tonic test client |
| **覆盖需求** | UAI-NFR-EXT-001 (协议无关) |
| **关联追踪** | UAI-NFR-EXT-001 |

#### UAI-UT-CASE-168: 大文件上传分块处理

| 项目 | 内容 |
|---|---|
| **类别** | edge |
| **关联组件** | HttpServer |
| **前置条件** | asset > 100MB |
| **输入** | multipart upload |
| **操作** | 调用 |
| **期望输出** | 流式处理; 不一次性加载内存; 失败时部分写入回滚 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-PERF-001, UAI-NFR-SEC-001 |
| **关联追踪** | UAI-NFR-PERF-001 |

#### UAI-UT-CASE-169: TLS/HTTPS 强制

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | HttpServer |
| **前置条件** | HTTP-only 配置 |
| **输入** | http://server/... |
| **操作** | 调用 |
| **期望输出** | 生产模式: 重定向到 HTTPS 或拒绝; 测试模式: 允许 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-002 |
| **关联追踪** | UAI-NFR-SEC-002 |

#### UAI-UT-CASE-170: CORS 策略 (浏览器客户端)

| 项目 | 内容 |
|---|---|
| **类别** | security |
| **关联组件** | HttpServer |
| **前置条件** | Origin: 允许/拒绝列表 |
| **输入** | OPTIONS 预检 + 实际请求 |
| **操作** | 调用 |
| **期望输出** | 允许: 200 + CORS 头; 拒绝: 403 |
| **Mock 策略** | 无 |
| **覆盖需求** | UAI-NFR-SEC-002 (外部接口安全) |
| **关联追踪** | UAI-NFR-SEC-002 |


---

## 12. 完了基准 (Acceptance Criteria)

### 7.1 CI 必过门禁 (Required)

- 编译通过 (cargo build --all-targets)
- 静态分析 (cargo clippy -- -D warnings)
- format 检查 (cargo fmt --check)
- unit tests fast (cargo test --lib --bins)
- coverage 报告生成 (cargo-tarpaulin)
- 覆盖率门禁: core 模块语句 ≥ 0.85, 分支 ≥ 0.75（V1+ 扩展模块 ≥ 0.70/0.60）

### 7.2 CI Nightly (强烈建议)

- full unit tests (含 marked_slow)
- mutation testing (cargo-mutants) on core modules
- property tests (proptest default cases 10000)
- doc tests (cargo test --doc)

### 7.3 发布前门禁 (Pre-release)

- 覆盖率人工 review 漏测区域
- 测试用例与需求追踪矩阵对齐 (无 orphan case / 无 un-traced requirement)
- 新增/修改代码的测试 review 强制门禁

### 7.4 度量采集

| 指标 | 用途 |
|---|---|
| `line_coverage / branch_coverage / region_coverage / mutation_score` | 持续观察, 趋势分析 |
| `test_count (按模块/按类别)` | 持续观察, 趋势分析 |
| `test_execution_time (mean / p95 / p99)` | 持续观察, 趋势分析 |
| `test_flakiness_rate (重跑成功率)` | 持续观察, 趋势分析 |


---

## 13. CI/CD 集成

| 触发点 | 执行的测试 | 失败处理 |
|---|---|---|
| PR 推送 | fast unit tests + coverage 报告 | 阻止 merge |
| 合并到 main | full unit tests (含 slow) | 邮件告警 |
| 每日 02:00 | mutation testing on core + property tests 10000 cases | 周报汇总 |
| 发布 tag | full + mutation + doc tests + benchmark | 阻止发布 |

CI 配置示例 (`.github/workflows/unit.yml`):
```yaml
on: [push, pull_request]
jobs:
  unit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: rustup default stable
      - run: cargo build --all-targets
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test --lib --bins --features=test-fast
      - run: cargo tarpaulin --out lcov --output-dir coverage
      - uses: codecov/codecov-action@v3
```

---

## 14. 需求追踪矩阵

### 10.1 按需求追踪

将 UT-CASE 与需求/基本设计/详细设计追踪, 用于覆盖率审计与孤儿用例检测。

| 需求 ID | 覆盖用例 |
|---|---|
| `UAI-FR-GEO-001~006` | UAI-UT-CASE-011~020 |
| `UAI-FR-TOP-001~006` | UAI-UT-CASE-021~030 (含 UAI-FR-TOP-006 强约束) |
| `UAI-FR-DEC-001~004` | UAI-UT-CASE-031~040 |
| `UAI-FR-GRAM-001~003` | UAI-UT-CASE-031, 033, 035, 036, 039 |
| `UAI-FR-DSL-001~004` | UAI-UT-CASE-051~060 |
| `UAI-FR-GRAPH-001~005` | UAI-UT-CASE-041~050, 111~120 |
| `UAI-FR-VEC-001~004` | UAI-UT-CASE-041, 045~050 |
| `UAI-FR-AI-001~006` | UAI-UT-CASE-061~070 |
| `UAI-FR-PHY-001~009` | UAI-UT-CASE-081~090 |
| `UAI-FR-RIG-001~006` | UAI-UT-CASE-071~080, 151~160 |
| `UAI-FR-CONF-001~003` | UAI-UT-CASE-091~100 |
| `UAI-FR-HIL-001~005` | UAI-UT-CASE-101~110 |
| `UAI-FR-LEARN-001~003` | UAI-UT-CASE-111~120 |
| `UAI-NFR-EXT-001` | UAI-UT-CASE-044, 069, 088, 110, 167 |
| `UAI-NFR-PERF-003` | UAI-UT-CASE-018 |
| `UAI-NFR-SEC-001` | UAI-UT-CASE-001, 003, 008, 150 |
| `UAI-NFR-SEC-002` | UAI-UT-CASE-070, 106, 164, 165, 169, 170 |
| `UAI-NFR-OBS-001~003` | UAI-UT-CASE-129, 166 |
| `UAI-NFR-RUST-003` | UAI-UT-CASE-140 |
| `UAI-DATA-001~004` | UAI-UT-CASE-002, 020, 111, 114, 117, 120, 158 |
| `UAI-API-001~005` | UAI-UT-CASE-121~130, 161~170 |
| `UAI-ERR-001~003` | UAI-UT-CASE-003, 004, 007, 019, 046, 065, 067, 089, 102, 126, 146, 147 |
| `UAI-DD-DCC-000~004` | UAI-UT-CASE-131~140 |

### 10.2 按模块追踪

| 模块 | 覆盖用例 |
|---|---|
| `UAI-DD-MOD-001` | UAI-UT-CASE-001~010 |
| `UAI-DD-MOD-002` | UAI-UT-CASE-011~020 |
| `UAI-DD-MOD-003` | UAI-UT-CASE-021~030 |
| `UAI-DD-MOD-004` | UAI-UT-CASE-031~040 |
| `UAI-DD-MOD-005` | UAI-UT-CASE-041~050 |
| `UAI-DD-MOD-006` | UAI-UT-CASE-051~060 |
| `UAI-DD-MOD-007` | UAI-UT-CASE-061~070 |
| `UAI-DD-MOD-008` | UAI-UT-CASE-071~080, 151~160 |
| `UAI-DD-MOD-009` | UAI-UT-CASE-081~090 |
| `UAI-DD-MOD-010` | UAI-UT-CASE-091~100 |
| `UAI-DD-MOD-011` | UAI-UT-CASE-101~110 |
| `UAI-DD-MOD-012` | UAI-UT-CASE-111~120 |
| `UAI-DD-MOD-013` | UAI-UT-CASE-121~130, 161~170 |
| `UAI-DD-DCC-001~004` | UAI-UT-CASE-131~140 |
| `V1-INPUT (新输入类型)` | UAI-UT-CASE-141~150 |
| `V1-OUTPUT (新输出原语)` | UAI-UT-CASE-151~160 |
| `V1-API (网络层)` | UAI-UT-CASE-161~170 |

### 10.3 覆盖审计方法

- 每个 PR 须保持 10.1 矩阵行集合不缩减 (即不允许悄悄删除覆盖某需求的用例)
- 每个新需求须有对应 UT-CASE, 由 PR review checklist 检查
- 覆盖率报告应能生成 `requirement_id → covered_cases` 反向索引

---

## 15. 自评 (Self-Review)

| 检查项 | 状态 | 说明 |
|---|---|---|
| 13 个核心模块均覆盖 | ✅ | §10 共 130 用例 |
| V1+ 扩展层均覆盖 (DCC/新输入/新输出/API) | ✅ | §11 共 40 用例 |
| V1+ 范围超出当前设计文档部分已标注 (OI-06 等) | ✅ | 见 DCC/新类型相关追踪 |
| 覆盖率目标可客观度量 | ✅ | cargo-tarpaulin/lcov, 数值化 |
| Mock 策略符合 Provider 抽象 | ✅ | §5.3 + UAI-NFR-EXT-001 |
| 反例用例 (Bottleneck≠Joint) 已覆盖 | ✅ | UAI-UT-CASE-021~023 |
| 用例 ID 唯一且可追踪 | ✅ | 170 条连续编号, 14.1/14.2 双向 |
| 与 PoC 退出准则关联 | ✅ | UAI-POC-EXIT-007 (单测独立性) 由 §5.6/§8 保障 |
| 是否越界进入集成/系统测试设计 | ✅ 未越界 | 本文档仅定义模块内测试, 跨模块/端到端见 IT/ST |
| IPA 共通フレーム2013 章节对齐 | ✅ | §0-§15 顺序对齐单体测试过程 (4.7) 标准结构 |

**遗留缺口与改进项**:
- 170 条用例为设计基线, 实际工程化时按 PoC WBS-1~15 顺序逐步落地
- V1+ 范围 (DCC/新输入类型) 的用例在 PoC 阶段不强制, 但用例设计作为后续路线图
- Mutation testing 阈值 (0.70) 需基于 PoC 实测调整
- THRESHOLD_CONTINUE / MIN_SUPPORT 等参数化测试用例在 PoC 阶段通过基准数据校准

---

*本文档为单体测试设计阶段产出, 依据 IPA 共通フレーム2013 (SLCP-JCF2013) 单体测试过程编制; 具体测试代码实现由 Rust Core 工程师按本文档与 WBS 排期执行。集成测试见 UAI-IT-001, 系统测试见 UAI-ST-001。*
