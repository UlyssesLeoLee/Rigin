# Universal Articulation Intelligence — 编码规范 (Coding Standards)

> **文档 ID**: `UAI-CODE-001` &nbsp;|&nbsp; **版本**: v0.1 (Draft)
> **作成日**: 2026-08-20

**适用 IPA 过程**: 開発プロセス (Phase 54 编码) 横切
**IPA 章节范围**: 4.6 開発プロセス §3 実装方針

**本文档目的**: 集中定义 UAI 项目的 Rust 编码规范，强制一致性、安全性、可读性、可维护性。覆盖风格、命名、安全、文档、测试、性能、并发等方面。

**适用读者**: Rust Core 工程师、Code Reviewer、CI 维护者

---

## 0. 文档管理信息

### 0.1 改订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 本版 | 初版发布 | Mavis |

### 0.2 承認

| 角色 | 状态 | 日期 |
|---|---|---|
| 技术负责人 | 草案 | — |
| 架构师 | 草案 | — |

### 0.3 参照文档

- **上游**: `UAI-TECH-001 §6, §7, §13`, ADR-001/005/006
- **同阶**: `UAI-DICT-001` (数据类型), `UAI-ERR-001` (错误码), `UAI-CICD-001` (CI 门禁)
- **下游**: (PoC 代码), `UAI-UT-001` 测试代码风格

### 0.4 用語集位置

本文档专有术语见 §3；跨文档通用术语见 `UAI-REQ-001 §5 用語定義`。

### 0.5 适用范围

**适用**: UAI 项目 PoC + V1+ 全部 Rust 代码 (含 lib, bin, test, examples, benches)
**不适用**: build.rs, 第三方代码, vendor/

---

## 1. 目的

为 UAI 项目的全部 Rust 代码提供:

1. **代码风格 (Style)**: rustfmt + clippy 配置
2. **命名规范 (Naming)**: 标识符命名约定
3. **模块组织 (Organization)**: crate / module / file 结构
4. **错误处理 (Error Handling)**: 强制使用 thiserror/anyhow (ADR-005)
5. **安全 (Safety)**: 无 unsafe / 无 panic / 内存安全
6. **文档 (Documentation)**: rustdoc 规范
7. **测试 (Testing)**: 单元测试 / 集成测试规范
8. **性能 (Performance)**: 浮点确定性 / 零拷贝 / 并行
9. **并发 (Concurrency)**: 同步优先 (ADR-006)

## 2. 对象范围

- 9 大规范类别
- 每类规范的"必须 (MUST)" / "应该 (SHOULD)" / "禁止 (MUST NOT)" 三级
- CI 自动化检查清单

## 3. 用語定義

| 术语 | 含义 |
|---|---|
| **MUST** | 强制要求，违反者拒绝合并 |
| **SHOULD** | 强烈建议，违反需说明 |
| **MAY** | 可选 |
| **MUST NOT** | 禁止 |
| **SHOULD NOT** | 不建议 |
| **Clippy** | Rust 官方 linter |
| **rustfmt** | Rust 官方格式化工具 |
| **rustdoc** | Rust 官方文档生成 |

## 4. 前提条件·制約条件

- **A-CODE-01**: 本规范与 `UAI-TECH-001` ADR-001/005/006 保持一致。
- **A-CODE-02**: 全部规则在 CI 中自动检查 (clippy / rustfmt / custom lint)。
- **C-CODE-01**: 违反 MUST 规则的 PR 禁止合并。
- **C-CODE-02**: 违反 SHOULD 规则需 PR 描述中说明理由。

---

## 5. 规范详情

### 5.1 代码风格 (Style)

#### MUST

- **使用 rustfmt 默认配置** + `max_width = 100` (单行最大长度)
- **使用 `#![warn(missing_docs)]` 在 lib root** 强制公共 API 有文档
- **使用 `#![deny(rust_2018_idioms)]`** 强制 idiomatic Rust
- **使用 `cargo clippy --all-targets --all-features -- -D warnings`** 在 lib

#### SHOULD

- **使用 `cargo fmt --check`** 在 CI 中检查
- **使用 `cargo clippy --all-targets -- -D warnings`** 含 test 代码

#### MUST NOT

- 手动格式化 (绕过 rustfmt)
- 使用 `#[allow(...)]` 不加理由

### 5.2 命名规范 (Naming)

#### 类型

- **CamelCase** (Rust 默认)
- 抽象类型用名词: `Skeleton`, `Joint`
- 行为类型用名词: `MockLlmProvider`
- 错误类型以 `Error` 结尾: `UaiError`, `LlmError`

#### 函数 / 方法

- **snake_case** (Rust 默认)
- 动词 / 动词短语: `parse_mesh()`, `infer_joints()`
- 布尔函数: `is_*`, `has_*`, `should_*`
- 转换函数: `to_*`, `into_*`, `as_*` (按 Rust idiom)

#### 常量

- **SCREAMING_SNAKE_CASE**
- 编译期常量: `pub const D_VEC_DIM: usize = 128;`
- 错误码: `pub const E_INVALID_FORMAT: &str = "UAI-E-1001";`

#### 模块

- **snake_case** (Rust 默认)
- 单词: `mesh`, `topology`
- 多词: `joint_inference`, `evidence_store`

#### Crate

- **kebab-case** (Cargo 默认)
- `uai-core`, `uai-cli`, `uai-mock-providers`

### 5.3 模块组织 (Organization)

#### Crate 划分 (PoC)

```
uai/                              # workspace root
├── Cargo.toml                    # workspace manifest
├── uai-core/                     # 核心域逻辑 (lib)
│   ├── src/
│   │   ├── lib.rs                # 公开 API
│   │   ├── mesh.rs               # 几何模块
│   │   ├── topology.rs           # 拓扑模块
│   │   ├── joint.rs              # 关节模块
│   │   ├── skeleton.rs           # 骨架模块
│   │   ├── evidence.rs           # 证据模块
│   │   ├── error.rs              # UaiError
│   │   ├── providers/            # Provider trait 定义
│   │   │   ├── mod.rs
│   │   │   ├── llm.rs
│   │   │   ├── physics.rs
│   │   │   ├── vector.rs
│   │   │   └── graph.rs
│   │   └── pipeline.rs           # 主流程编排
│   └── tests/                    # 集成测试
├── uai-mock-providers/           # Mock Provider 实现 (lib)
│   └── src/
│       ├── lib.rs
│       ├── llm.rs                # MockLlmProvider
│       ├── physics.rs            # MockPhysicsProvider
│       ├── vector.rs             # InMemoryVectorProvider
│       ├── graph.rs              # PetgraphGraphProvider
│       └── fixtures/             # YAML 脚本
├── uai-cli/                      # CLI 入口 (bin)
│   └── src/
│       ├── main.rs
│       ├── args.rs               # clap 定义
│       └── commands/
└── uai-tests/                    # 跨 crate 集成测试 (test-only)
    └── tests/
```

#### MUST

- 每个模块 (mod) 单一职责
- lib root 用 `pub use` 重导出关键类型 (降低使用摩擦)
- 私有 helper 用 `pub(crate)` 而非 `pub`

### 5.4 错误处理 (Error Handling)

#### MUST

- **库 (lib) 用 `thiserror` derive `UaiError` 枚举** (ADR-005)
- **应用 (bin) 用 `anyhow::Result`** (ADR-005)
- **禁止 `unwrap()` / `expect()` 在 lib** (允许在 test / bin)
- **禁止 `panic!()` 在 lib**
- 错误信息须包含错误码 (格式 `[UAI-E-XXXX]`)
- 错误转换用 `From` 实现 (见 `UAI-ERR-001 §7.4`)

#### SHOULD

- 错误添加 `.context()` (anyhow) 提供操作上下文
- 关键错误用 `tracing::error!` 记录

#### 示例

```rust
// 好: lib 错误
#[derive(Debug, thiserror::Error)]
pub enum UaiError {
    #[error("[UAI-E-1001] Invalid mesh format: {format}")]
    InvalidMeshFormat { format: String },
}

pub fn parse_mesh(input: &MeshInput) -> Result<Mesh, UaiError> {
    if input.source.is_empty() {
        return Err(UaiError::InvalidMeshFormat { 
            format: "empty source".into() 
        });
    }
    // ...
}

// 好: bin 错误
fn main() -> anyhow::Result<()> {
    let mesh = parse_mesh(&input).context("parsing mesh")?;
    // ...
    Ok(())
}
```

### 5.5 安全 (Safety)

#### MUST NOT

- **禁止 `unsafe` 代码** (整个项目, 含依赖)
  - 例外: 第三方 crate 内部 `unsafe` 允许 (nalgebra, petgraph 内部用)
- **禁止 `std::ptr`, `std::mem::transmute` 等原生指针**
- **禁止硬编码密码 / 密钥 / token**
- **禁止在日志中打印敏感数据**

#### SHOULD

- 所有公开 API 标注 `# Errors` 文档段 (rustdoc)
- 所有公开 API 标注 `# Panics` 段 (若不会 panic, 标 "This function never panics.")

### 5.6 文档 (Documentation)

#### MUST

- **每个 `pub` 项必须有 `///` 文档注释**
- **每个 module 顶部有 `//!` 文档**
- **每个示例代码用 ` ```rust ` + ` ``` ` 标注且能编译**
- **crate root 有完整的 crate-level 文档 (在 `lib.rs` 顶部 `//!`)**

#### rustdoc 模板

```rust
/// <一句话功能描述>
///
/// <更详细说明, 多行>
///
/// # Arguments
///
/// * `arg1` - <描述>
/// * `arg2` - <描述>
///
/// # Returns
///
/// <返回值的描述>
///
/// # Errors
///
/// <可能的错误 + 错误码>
///
/// # Panics
///
/// <panic 条件, 或 "This function never panics.">
///
/// # Examples
///
/// ```
/// use uai_core::parse_mesh;
///
/// let result = parse_mesh(&input);
/// assert!(result.is_ok());
/// ```
pub fn parse_mesh(input: &MeshInput) -> Result<Mesh, UaiError> {
    // ...
}
```

### 5.7 测试 (Testing)

#### MUST

- **新代码必须有对应 UT** (覆盖率 ≥ 80% line, 65% branch)
- **公共 API 至少 1 个 happy path + 1 个 error path**
- **测试函数命名**: `test_<func>_<scenario>` 或 `test_<scenario>`
- **使用 `rstest` 做参数化测试**

#### SHOULD

- **关键算法用 `proptest` 做属性测试**
- **关键输出用 `insta` 做 snapshot 测试**
- **测试文件命名**: `tests/<module>_test.rs` 或 `#[cfg(test)] mod tests`

#### 示例

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    
    #[test]
    fn test_parse_mesh_valid_obj() {
        let input = MeshInput::from_file("fixtures/cube.obj").unwrap();
        let mesh = parse_mesh(&input).unwrap();
        assert_eq!(mesh.vertices.len(), 8);
    }
    
    #[test]
    fn test_parse_mesh_invalid_format() {
        let input = MeshInput::from_bytes(b"invalid", MeshFormat::OBJ);
        let err = parse_mesh(&input).unwrap_err();
        assert!(matches!(err, UaiError::InvalidMeshFormat { .. }));
    }
    
    #[rstest]
    #[case("cube.obj", 8, 12)]
    #[case("tetrahedron.obj", 4, 4)]
    fn test_parse_mesh_parametric(#[case] path: &str, #[case] v: usize, #[case] t: usize) {
        let input = MeshInput::from_file(path).unwrap();
        let mesh = parse_mesh(&input).unwrap();
        assert_eq!(mesh.vertices.len(), v);
        assert_eq!(mesh.triangles.len(), t);
    }
}
```

### 5.8 性能 (Performance)

#### MUST

- **热路径函数避免 allocation** (用 `&[T]` 而非 `Vec<T>`)
- **大结构体传引用**: `&Skeleton` 而非 `Skeleton`
- **使用 `Cow<[T]>` 处理可能借用 / 可能拥有的数据**
- **浮点运算用 f32 (非 f64), 除非精度要求**

#### SHOULD

- **CPU bound 循环用 `rayon::par_iter`** (PoC 阶段按需引入)
- **关键算法用 `criterion` benchmark**
- **避免 `String` 拼接热路径, 用 `write!` / `format!` 一次性**

#### MUST NOT (PoC 阶段)

- 不引 `unsafe` 优化
- 不引 SIMD intrinsics (V1+ 评估)
- 不引 GPU 加速

### 5.9 并发 (Concurrency)

#### MUST (PoC)

- **优先同步代码** (ADR-006)
- **CPU bound 并行用 rayon**
- **共享状态用 `Arc<Mutex<T>>` 或消息传递**
- **避免全局可变状态**

#### SHOULD

- 关键共享状态用 `Arc<RwLock<T>>` (读多写少)
- 长时间任务拆为子任务, 允许中断

#### MUST NOT (PoC)

- 不引 `tokio` runtime (V1+ 评估)
- 不在同步上下文用 `.await`

---

## 6. CI 自动化检查清单

| 检查项 | 工具 | 严格度 | 失败处理 |
|---|---|---|---|
| 格式检查 | `cargo fmt --check` | MUST | 阻止 PR 合并 |
| Clippy lint | `cargo clippy -- -D warnings` | MUST | 阻止 PR 合并 |
| 文档缺失 | `#![warn(missing_docs)]` | MUST | 阻止 PR 合并 |
| 单元测试 | `cargo test --lib` | MUST | 阻止 PR 合并 |
| 集成测试 | `cargo test --tests` | MUST | 阻止 PR 合并 |
| 覆盖率 | `cargo tarpaulin` | SHOULD | 警告 (低于目标) |
| 变异测试 | `cargo mutants` | SHOULD | 警告 |
| 安全审计 | `cargo audit` | MUST | 阻止 (有 RUSTSEC 警告) |
| 依赖 license | `cargo deny` | MUST | 阻止 (license 不允许) |
| MSRV check | `cargo +1.82.0 check` | MUST | 阻止 |

## 7. 自评

**完整性**: ✓ 9 大规范类别 + 30+ 具体规则
**可执行性**: ✓ CI 自动化检查清单 (10 项)
**可追溯性**: ✓ 与 ADR-001/005/006 + DICT/ERR/CICD 关联
**下一步**: PoC 启动前在仓库根添加 `rustfmt.toml` + `.clippy.toml` 配置; CI 配置见 `UAI-CICD-001`

## 8. 修订履历

| 版本 | 日期 | 变更 | 作成者 |
|---|---|---|---|
| v0.1 | 2026-08-20 | 初版发布 | Mavis |
