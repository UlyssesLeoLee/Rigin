# Universal Articulation Intelligence — 错误码目录 (Error Code Catalog)

> **文档 ID**: `UAI-ERR-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

**适用 IPA 过程**: ソフトウェア詳細設計 (Phase 50 错误处理设计)
**IPA 章节范围**: 4.5 ソフトウェア詳細設計 §9 エラー処理設計

**本文档目的**: 集中定义 UAI 系统的全部错误码 (格式 `UAI-E-XXXX`)，提供错误码表 + 严重度 + 恢复策略 + 关联模块，作为 ADR-005 (错误模型) 的具体落地。

**适用读者**: Rust Core 工程师、QA、运维、API 用户

---

## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 本版 | 从 UAI-DD-001 §9 + UAI-MOCK-001 Part C 整合 | Mavis |

### 0.2 承認

| 角色 | 状态 | 日期 |
|---|---|---|
| 架构师 | 草案 | — |
| 技术负责人 | 草案 | — |

### 0.3 参照文档

- **上游**: `UAI-DD-001 §9` 错误码体系, ADR-005 错误模型
- **同阶**: `UAI-DICT-001 §12.3` ErrorContext, `UAI-RISK-001 R-DD-03`
- **下游**: (PoC 代码 `UaiError` enum), `UAI-UT-001` 错误处理用例

### 0.4 用語集位置

本文档专有术语见 §3；跨文档通用术语见 `UAI-REQ-001 §5 用語定義`。

### 0.5 适用范围

**适用**: UAI PoC + V1+ 全部 13 核心模块 + DCC 集成层 + Provider 层
**不适用**: 第三方库错误 (用 `From` 转换)

---

## 1. 目的

为 UAI 系统提供:

1. **错误码命名规范**: `UAI-E-XXXX` (4 位数字, 0-padded)
2. **错误分类**: 6 大类 (Parse / Topology / Provider / IO / Config / Internal)
3. **严重度**: Error / Warning / Info
4. **恢复策略**: 用户 / 实施方 / 系统的对应动作
5. **可扩展性**: 新错误码按规范追加

## 2. 对象范围

- 6 大类错误 + 30+ 错误码 (PoC 阶段定义)
- 错误码到模块的归属
- 错误传播 / 转换规则
- 错误码使用规范

## 3. 用語定義

| 术语 | 含义 |
|---|---|
| **Error Code** | 唯一错误标识符，格式 `UAI-E-XXXX` |
| **Severity** | 错误严重度: Error (不可恢复) / Warning (可恢复) / Info (提示) |
| **Recovery** | 错误发生后的恢复策略 |
| **Category** | 错误分类: 6 大类之一 |
| **UaiError** | Rust 顶层错误枚举 (见 `UAI-DICT-001 §13`) |

## 4. 前提条件·制約条件

- **A-ERR-01**: 错误码编号一旦分配，永不回收。
- **C-ERR-01**: 新错误码须先在本文档登记，再在代码中使用。
- **C-ERR-02**: 错误信息须包含错误码 + 简明描述 + 关联 ErrorContext。
- **C-ERR-03**: 顶层错误统一为 `UaiError` 枚举，禁用 `String` 错误。

---

## 5. 错误码分类

| 类别 | 编码段 | 说明 |
|---|---|---|
| **Parse** | `UAI-E-1xxx` | 输入解析 (OBJ/GLTF/JSON) |
| **Topology** | `UAI-E-2xxx` | 拓扑 / 几何分析 |
| **Provider** | `UAI-E-3xxx` | Provider 调用 / 切换 |
| **IO** | `UAI-E-4xxx` | 文件 / 网络 IO |
| **Config** | `UAI-E-5xxx` | 配置 / 参数 |
| **DSL** | `UAI-E-6xxx` | Structural DSL 解析 / 语义校验 / 编译 |
| **Learning** | `UAI-E-7xxx` | 人工修正录入 / 规律挖掘 |
| **Internal** | `UAI-E-9xxx` | 内部断言 / panic 兜底 |

---

## 6. 错误码详细列表

### 6.1 Parse (1xxx)

| 错误码 | 名称 | 严重度 | 描述 | 恢复策略 |
|---|---|---|---|---|
| `UAI-E-1001` | `InvalidMeshFormat` | Error | Mesh 文件格式不识别 | 终止处理, 提示用户转换格式 |
| `UAI-E-1002` | `EmptyMesh` | Error | 顶点 / 三角面为空 | 终止处理, 提示检查输入 |
| `UAI-E-1003` | `DegenerateTriangle` | Warning | 三角面退化 (零面积) | 跳过该三角面, 记录计数 |
| `UAI-E-1004` | `DuplicateVertex` | Warning | 顶点重复 | 合并去重 |
| `UAI-E-1005` | `InvalidNormal` | Warning | 法向为零向量 | 使用邻接面法向 |
| `UAI-E-1010` | `UnsupportedFormat` | Error | 不支持的格式 (PoC 仅 OBJ) | 提示支持范围 |
| `UAI-E-1020` | `JsonParseError` | Error | JSON 解析失败 | 终止处理, 显示行号 |
| `UAI-E-1021` | `JsonSchemaError` | Error | JSON schema 不匹配 | 终止处理, 显示字段 |

### 6.2 Topology (2xxx)

| 错误码 | 名称 | 严重度 | 描述 | 恢复策略 |
|---|---|---|---|---|
| `UAI-E-2001` | `EmptyGraph` | Error | 拓扑图为空 | 终止处理 |
| `UAI-E-2002` | `DisconnectedComponent` | Warning | 多个连通分量 | 选取最大分量 |
| `UAI-E-2003` | `NonManifoldEdge` | Warning | 非流形边 | 标记, 继续处理 |
| `UAI-E-2010` | `BottleneckDetectionFailed` | Error | Bottleneck 检测无结果 | 终止处理, 提示检查几何 |
| `UAI-E-2011` | `NoRegionDetected` | Warning | 未检测到任何区域 | 退化为单一刚体 |
| `UAI-E-2012` | `InconsistentHierarchy` | Error | 区域层级冲突 | 终止处理 |
| `UAI-E-2020` | `JointInferenceFailed` | Error | 关节推理无结果 | 终止处理, 提示检查输入 |
| `UAI-E-2021` | `JointHierarchyCycle` | Error | 关节层级形成环 | 终止处理, 数据损坏 |
| `UAI-E-2022` | `InvalidJointAxis` | Error | 关节轴非单位向量 | 归一化或终止 |
| `UAI-E-2023` | `JointLimitViolation` | Warning | 关节角度超限 | 截断到限制范围 |
| `UAI-E-2030` | `SkeletonGenerationFailed` | Error | 骨架生成失败 | 终止处理 |

### 6.3 Provider (3xxx)

| 错误码 | 名称 | 严重度 | 描述 | 恢复策略 |
|---|---|---|---|---|
| `UAI-E-3001` | `ProviderNotFound` | Error | Provider 不存在 | 终止处理, 列出可用 Provider |
| `UAI-E-3002` | `ProviderInitFailed` | Error | Provider 初始化失败 | 终止处理 |
| `UAI-E-3010` | `LlmTimeout` | Warning | LLM 推理超时 | 重试 1 次, 失败则降级 |
| `UAI-E-3011` | `LlmRateLimit` | Warning | LLM 速率限制 | 指数退避重试 |
| `UAI-E-3012` | `LlmResponseInvalid` | Error | LLM 响应格式错误 | 重试或降级到启发式 |
| `UAI-E-3020` | `PhysicsSimulationFailed` | Warning | 物理仿真失败 | 跳过物理验证, 仅输出骨架 |
| `UAI-E-3021` | `PhysicsNaN` | Error | 物理仿真产生 NaN | 终止处理 |
| `UAI-E-3030` | `VectorIndexCorrupt` | Error | 向量索引损坏 | 重建索引 |
| `UAI-E-3031` | `VectorDimensionMismatch` | Error | 向量维度不匹配 | 终止处理 |
| `UAI-E-3040` | `GraphCyclic` | Error | 图检测到环 | 终止处理 |
| `UAI-E-3041` | `GraphQueryTimeout` | Warning | 图查询超时 | 重试或简化查询 |

### 6.4 IO (4xxx)

| 错误码 | 名称 | 严重度 | 描述 | 恢复策略 |
|---|---|---|---|---|
| `UAI-E-4001` | `FileNotFound` | Error | 文件不存在 | 终止处理, 提示路径 |
| `UAI-E-4002` | `PermissionDenied` | Error | 文件无权限 | 终止处理, 提示检查权限 |
| `UAI-E-4003` | `FileReadError` | Error | 文件读取失败 | 终止处理 |
| `UAI-E-4004` | `FileWriteError` | Error | 文件写入失败 | 终止处理 |
| `UAI-E-4010` | `NetworkError` | Warning | 网络请求失败 (V1+ Provider) | 重试 3 次, 降级到 Mock |

### 6.5 Config (5xxx)

| 错误码 | 名称 | 严重度 | 描述 | 恢复策略 |
|---|---|---|---|---|
| `UAI-E-5001` | `MissingConfig` | Error | 必需配置缺失 | 终止处理, 提示必需字段 |
| `UAI-E-5002` | `InvalidConfigValue` | Error | 配置值非法 | 终止处理, 显示字段 |
| `UAI-E-5003` | `ConfigFileNotFound` | Warning | 配置文件不存在 | 使用默认值, 记录 |
| `UAI-E-5010` | `UnsupportedProvider` | Error | Provider 配置不支持 | 终止处理, 列出支持列表 |
| `UAI-E-5020` | `SeedMissing` | Warning | 随机种子未设置 | 使用默认 `0xDEADBEEF` |
| `UAI-E-5021` | `ConfigParseError` | Error | 配置文件解析失败 (YAML 语法错误或**未知字段**) | 终止处理, 显示字段名 |
### 6.6 DSL (6xxx)

> 本段为 2026-12-03 对抗审查第 7 轮**新增**（原目录缺 DSL / 编译类错误码，
> 导致 `UAI-DD-DSL-006` 要求的「语法错误与语义错误须有不同错误码」无处落地）。

| 错误码 | 名称 | 严重度 | 描述 | 恢复策略 |
|---|---|---|---|---|
| `UAI-E-6001` | `DslSyntaxError` | Error | DSL **语法**错误（未知关键字 / 缺 `}` / 非法 role 值 / 非法标识符） | 终止该候选假设的编译, 降级或换下一候选 |
| `UAI-E-6002` | `DslSemanticError` | Error | DSL **语义**错误（PART 无 SEGMENT / JOINT 无相邻 SEGMENT / 名称重复） | 同上 |
| `UAI-E-6010` | `RigCompileFailed` | Error | **Rig 编译子阶段**失败（`UAI-DD-MOD-008` 四段式：引用无效 / 缺 `source_rule_refs` 等），携带 `stage` 与 `dsl_fragment_ref` | 终止本次编译, 不产出部分 Rig; 换下一候选或回退规则驱动 |

> **语义边界**：`6001` = 结构不合法；`6002` = 结构合法但违反约束。二者**必须**可区分
> （`UAI-DD-DSL-006`）。
> `6010` 与前两者**再区分一层**：DSL **文本合法**（已通过 `6001` / `6002`），
> 失败发生在**编译子阶段**（`UAI-DD-MOD-008` §2.8 的 `CompileError{stage, reason, dsl_fragment_ref}`）。
> 三码互不相同，调用方据此区分「文本不合法」与「编译阶段失败」。

### 6.7 Learning (7xxx)

> 本段为 2026-12-03 对抗审查第 7 轮**新增**（人工修正与规律挖掘原无错误码落点）。

| 错误码 | 名称 | 严重度 | 描述 | 恢复策略 |
|---|---|---|---|---|
| `UAI-E-7001` | `InvalidCorrection` | Error | 人工修正记录非法（快照 / 修正值 / 目标为空、physics score 越界或非有限、已接受但无原因标签） | 拒绝该条修正, 不写入 Experience Graph |
| `UAI-E-7002` | `PatternVersionConflict` | Error | 模式版本冲突（乐观锁失败） | 重新读取模式后重试 |

### 6.8 Internal (9xxx)

| 错误码 | 名称 | 严重度 | 描述 | 恢复策略 |
|---|---|---|---|---|
| `UAI-E-9001` | `InvariantViolation` | Error | 不变量违反 | panic + report bug |
| `UAI-E-9002` | `Unreachable` | Error | 不应到达的代码 | panic + report bug |
| `UAI-E-9003` | `NumericalInstability` | Warning | 数值不稳定 (SVD/求逆) | 降级 / 重试 / 跳过 |
| `UAI-E-9004` | `MemoryAllocation` | Error | 内存分配失败 | 终止处理 |
| `UAI-E-9999` | `Unknown` | Error | 未知错误 | panic + report bug |

### 6.9 実装状態（登记 ≠ 实装）

> **本节是本目录的关键防误读条款**。
> 上表是**全集**（含 V1+ 才落地的码）；`uai-core/src/error.rs` 的 `UaiError`
> 只包含**代码中真实存在**的变体。二者差集必须显式登记，
> 不得把「目录已登记」读作「代码已实装」。
>
> 核查命令（2026-12-03 实测）:
> `Select-String -Path uai-core/src/error.rs -Pattern '"UAI-E-\d+"'`
>
> 复核命令（2026-12-16 实测，按 `code()` 分支机械计数，避免 `\{` 形态漏计）:
> `[regex]::Matches(([System.IO.File]::ReadAllText('uai-core/src/error.rs')), '=>\s*"UAI-E-(\d{4})"').Count` → **27**（互异码同为 27）
>
> **三行互斥，合计 = 目录全集 51 码**（2026-12-16 实测复核；第 13 轮新增 `6010` 后全集由 50 增至 51）：
> `uai-core/src/error.rs` 的 `code()` 分支 **27** 条 ⇔ 27 个错误码（1:1）；
> 基础设施层 **0** 码（第 11 轮 B-22 已全部汇入 `UaiError`）；其余 **24** 码仅登记未实装。
> `5001` / `5021` 只出现在「已实装」行，**不得**在「未实装」行或「基础设施层」行重复登记。

| 状态 | 错误码 | 说明 |
|---|---|---|
| **已实装**（27） | `1001` `1002` `1003` `1004` `1021` `2030` `2010` `2012` `2020` `3001` `3010` `3011` `3012` `3020` `3021` `3031` `4001` `4003` `5001` `5021` `6001` `6002` `6010` `7001` `7002` `9001` `9003` | `uai-core/src/error.rs` 有对应变体 + `code()` + `category()` + UT |
| **目录已登记，代码未实装（V1+）**（24） | `1005` `1010` `1020` `2001` `2002` `2003` `2011` `2021` `2022` `2023` `3002` `3030` `3040` `3041` `4002` `4004` `4010` `5002` `5003` `5010` `5020` `9002` `9004` `9999` | 目录保留登记；触发它们的代码路径尚未落地 |
| **基础设施层实现**（0） | — | 原 `5001` / `5021`（`uai-mock-providers` 的 `MockConfigError`）已于第 11 轮 B-22 经 `From<MockConfigError> for UaiError` 汇入 `UaiError`，本行归零 |

> **原「未汇入 `UaiError` 的已知缺口」已闭环**（B-22）：`MockConfigError` 现经
> `From<MockConfigError> for UaiError` 汇入统一错误通道，参与 `ErrorCategory::Config` 分类
> （`UAI-Coding-Standards` §5.4「错误转换用 `From` 实现」）。
> 该 `From` 落在 `uai-mock-providers` 而非 `uai-core`：`MockConfigError` 是该 crate 的本地类型，
> 孤儿规则不允许在 `uai-core` 为它实现外部 trait；语义归属不变（配置错误仍由基础设施层产生）。

---

## 7. 错误码使用规范

### 7.1 Rust 中使用

```rust
// thiserror + this 目录
#[derive(Debug, thiserror::Error)]
pub enum UaiError {
    #[error("[UAI-E-1001] Invalid mesh format: {format}")]
    InvalidMeshFormat { format: String },
    
    #[error("[UAI-E-2010] Bottleneck detection failed: {details}")]
    BottleneckDetectionFailed { details: String },
    
    // ...
}
```

### 7.2 错误信息格式

```
[UAI-E-XXXX] <简明描述>: <附加上下文>
```

示例:
```
[UAI-E-1001] Invalid mesh format: unknown extension '.foo' (supported: .obj, .gltf)
[UAI-E-2010] Bottleneck detection failed: no vertices with degree >= 4 in mesh
[UAI-E-3010] LLM timeout: 30s exceeded (attempt 1/2)
```

### 7.3 错误传播

```rust
// 库 (lib) 内
fn parse_mesh(input: &MeshInput) -> Result<Mesh, UaiError> {
    let raw = std::fs::read(&input.source.path())?;  // IO 错误自动转换
    let mesh = match input.format {
        MeshFormat::OBJ => parse_obj(&raw)?,  // 返回 UaiError
        // ...
    };
    Ok(mesh)
}

// 应用 (bin) 顶层
fn main() -> anyhow::Result<()> {
    let result = run_pipeline(args).map_err(|e| {
        eprintln!("Pipeline failed:");
        eprintln!("  {}", e);
        e
    })?;
    Ok(())
}
```

### 7.4 错误转换 (From)

```rust
impl From<std::io::Error> for UaiError {
    fn from(e: std::io::Error) -> Self {
        match e.kind() {
            std::io::ErrorKind::NotFound => UaiError::FileNotFound { ... },
            std::io::ErrorKind::PermissionDenied => UaiError::PermissionDenied { ... },
            _ => UaiError::FileReadError { source: e.to_string() },
        }
    }
}

impl From<serde_json::Error> for UaiError {
    fn from(e: serde_json::Error) -> Self {
        UaiError::JsonParseError { line: e.line(), column: e.column(), message: e.to_string() }
    }
}
```

> 基础设施层错误同样用 `From` 汇入（第 11 轮 B-22 实装，落在 `uai-mock-providers`，
> 受孤儿规则约束）：
>
> ```rust
> // uai-mock-providers/src/lib.rs
> impl From<MockConfigError> for UaiError {
>     fn from(e: MockConfigError) -> Self {
>         match e {
>             MockConfigError::ConfigParse { reason } => Self::ConfigParseError { reason },
>             MockConfigError::MissingConfig { scenario_id } => Self::MissingConfig { scenario_id },
>         }
>     }
> }
> ```

---

## 8. 错误码到模块的映射

| 模块 | 主要错误码 |
|---|---|
| `uai-input` | UAI-E-1xxx (Parse) |
| `uai-geometry` | UAI-E-2003 (NonManifold) |
| `uai-topology` | UAI-E-2001~2003, 2010~2012, 2030 |
| `uai-joint` | UAI-E-2020~2023 |
| `uai-skeleton` | UAI-E-2021 (Cycle) |
| `uai-evidence` | UAI-E-3030~3031 |
| `uai-providers-llm` | UAI-E-3010~3012 |
| `uai-providers-physics` | UAI-E-3020~3021 |
| `uai-providers-vector` | UAI-E-3030~3031 |
| `uai-providers-graph` | UAI-E-3040~3041 |
| `uai-cli` | UAI-E-4xxx (IO), 5xxx (Config) |
| 全部 | UAI-E-9xxx (Internal) |

---

## 9. 错误码扩展流程

1. **识别新错误**: 实施时发现未覆盖的错误
2. **选择类别与编号**: 6 大类之一, 未使用编号
3. **登记到本文档**: 在对应类别下追加行
4. **在代码中实现**: 添加到 `UaiError` enum
5. **在 UT 中测试**: 至少 1 个用例覆盖该错误

## 10. 自评

**完整性**: ✓ 30+ 错误码覆盖 8 大类（2026-12-03 新增 DSL 6xxx / Learning 7xxx）
**可扩展性**: ✓ 编号段预留 (1xxx / 2xxx / 3xxx / 4xxx / 5xxx / 6xxx / 7xxx / 9xxx)
**可操作性**: ✓ 每个错误码有严重度 + 恢复策略
**实装状态 (2026-12-16 第 13 轮 MOD-008)**: `UaiError` enum 位于 `uai-core/src/error.rs`，
当前实装 **27 个变体**（对应 27 个错误码，1:1；详见 §6.9 実装状態）。
本轮新增 `UAI-E-6010 RigCompileFailed`（`UAI-DD-MOD-008` 四段式编译子阶段失败，
携带 `stage` / `reason` / `dsl_fragment_ref`），经
`From<crate::rig_compiler::CompileError> for UaiError` 汇入统一错误通道，
与 `6001` / `6002`（DSL 文本不合法）**严格区分**。
上一轮（第 11 轮 B-22）新增 `UAI-E-5001 MissingConfig` 与 `UAI-E-5021 ConfigParseError` 两变体，
并由「基础设施层实现」转为**已实装**（经 `From<MockConfigError> for UaiError` 汇入统一错误通道）。
`ErrorCategory::Config` 自此不再是死枚举值。
上一轮（第 9 轮 B-23）新增 `UAI-E-1021 JsonSchemaError`（请求字段级校验失败，`UAI-DD-MOD-013` / CASE-126），
由「目录已登记未实装」转为已实装。
v0.2 / v0.3 记录的「实装 9 个变体」**已过期**，且当时未登记
「目录已登记 ≠ 代码已实装」这一关键区别 —— §6.9 为此设立。
其余错误码按 §9 流程在实现时逐个补入。

## 11. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版：30+ 错误码覆盖 6 大类 | Mavis |
| v0.2 | 2026-10-24 | `UAI-E-2030 SkeletonGenerationFailed` 由「目录已登记 / 代码缺失」补齐为**已实装**（`uai-core/src/error.rs`）；§10 增记当前实装变体清单 | Mavis |
| v0.3 | 2026-10-24 | 3xxx Provider 段（3010/3011/3012/3020/3021）与 5xxx `UAI-E-5021 ConfigParseError` **在代码中实装**（`uai-core/src/error.rs` + `uai-mock-providers`）；此前「UAI-E-1020 JsonParseError」被误用于 YAML 解析，已改用 5021 | Mavis |
| v0.4 | 2026-12-03 | 对抗审查第 7 轮：① 新增 §6.6 DSL (6xxx: `6001` 语法 / `6002` 语义) 与 §6.7 Learning (7xxx: `7001` / `7002`) 两段 —— 原目录**没有 DSL / 编译 / 学习类错误码落点**，导致 `UAI-DD-DSL-006` 的「语法错误与语义错误须有不同错误码」无法落地；② 新增 §6.9「実装状態」表，显式登记**目录已登记 ≠ 代码已实装**（23 实装 / 25 目录已登记未实装 / 2 基础设施层实现，合计 = 目录全集 50 码，三行互斥）；③ 分类表 6 大类 → 8 大类；④ §10 实装数由「9 个变体」更正为 23 | Mavis |
| v0.5 | 2026-12-03 | 复核修正：§6.9「目录已登记未实装」行原把 `5001` 与「基础设施层实现」行**重复登记**（导致该行 26 码、三行合计 51 ≠ 全集 50）；已移除 `5001` ⇒ 该行 25 码，三行合计 50。§10 实装数由「24 个变体」更正为 **23**（实测 `error.rs` 的 `code()` 分支 23 条，`PhysicsNaN` 是单元变体、易被 `\{` 形态的正则漏计） | Mavis |
| v0.6 | 2026-12-11 | 第 9 轮 B-23：`UAI-E-1021 JsonSchemaError`（请求字段级校验失败）随 `UAI-DD-MOD-013` `RequestSchemaValidator` 实装，由「目录已登记未实装」转为**已实装**。§6.9 由 23 实装 / 25 未实装 / 2 基础设施层 ⇒ **24 / 24 / 2**，三行合计仍 = 全集 50（互斥不变）；§10 实装数 23 → 24。复核改用按 `code()` 分支的机械计数正则（实测 24 分支 / 24 互异码） | Mavis |
| v0.7 | 2026-12-12 | 第 11 轮 B-22：`UAI-E-5001 MissingConfig` 与 `UAI-E-5021 ConfigParseError` 增为 `UaiError` 变体，并经 `From<MockConfigError> for UaiError`（落在 `uai-mock-providers`，孤儿规则）汇入统一错误通道；`ErrorCategory::Config` 由死枚举值转为有变体。§6.9 由 24 实装 / 24 未实装 / 2 基础设施层 ⇒ **26 / 24 / 0**，三行合计仍 = 全集 50（互斥不变）；「未汇入 `UaiError` 的已知缺口」段落随缺口闭环删除；§7.4 补基础设施层 `From` 示例；§10 实装数 24 → 26。机械计数实测 26 分支 / 26 互异码。**注**：v0.3 行称 5021 已在 `uai-core/src/error.rs` 实装，与 v0.6 §6.9 实测（此前仅存在于 `uai-mock-providers` 的 `MockConfigError`）不符，以本行为准 | Mavis |
| v0.8 | 2026-12-16 | 第 13 轮 MOD-008：新增 `UAI-E-6010 RigCompileFailed`（Rig 编译子阶段失败，携带 `stage` / `reason` / `dsl_fragment_ref`），经 `From<crate::rig_compiler::CompileError> for UaiError` 汇入统一错误通道；§6.6 增行并写明与 `6001` / `6002` 的三层语义边界。§6.9 由 26 / 24 / 0 ⇒ **27 / 24 / 0**，**目录全集由 50 码增至 51 码**（新增即登记，未实装行不变，三行互斥）；§10 实装数 26 → 27。机械计数实测 27 分支 / 27 互异码 | Mavis |
