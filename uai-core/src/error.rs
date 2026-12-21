//! # 统一错误类型 (`UaiError`)
//!
//! 所有公开 API 失败时返回 `UaiError`。详见 `UAI-ERR-001` (30+ 错误码, 8 大类)。
//!
//! ## 设计原则
//!
//! - **thiserror derive**: 自动实现 `Error` trait (ADR-005)
//! - **错误码格式**: `[UAI-E-XXXX] <简明描述>: <附加上下文>`
//! - **可枚举**: 用户可 `match` 错误变体
//! - **可序列化**: JSON 错误输出便于日志聚合
//!
//! ## 与错误码目录的关系（重要）
//!
//! `UAI-Error-Code-Catalog` 登记的是**全集**（含 V1+ 才落地的码）；
//! 本枚举只包含**代码中真实存在**的变体。
//! 二者差集在目录的「実装状態」列中标为 `未実装`（V1+），
//! **不得**把「目录已登记」读作「代码已实装」。

use std::io;
use thiserror::Error;

/// 错误分类
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCategory {
    /// 输入解析 (1xxx)
    Parse,
    /// 拓扑/几何分析 (2xxx)
    Topology,
    /// Provider 调用 (3xxx)
    Provider,
    /// 文件 / 网络 IO (4xxx)
    Io,
    /// 配置 / 参数 (5xxx)
    Config,
    /// DSL 编译 (6xxx)
    Dsl,
    /// 经验回写 / 规律挖掘 (7xxx)
    Learning,
    /// 内部断言 (9xxx)
    Internal,
}

/// 顶层错误枚举
///
/// 详见 `UAI-ERR-001` 错误码目录。本 enum 是设计核心, 任何错误变体的增删须:
/// 1. 在 `UAI-ERR-001` 登记
/// 2. 同步更新错误显示格式
/// 3. 添加对应 UT (≥ 1 个 happy path + 1 个 error path)
#[derive(Debug, Error)]
#[allow(missing_docs)] // 字段文档在 `#[error("...")]` 文本中已说明
pub enum UaiError {
    // ===== Parse (1xxx) =====
    /// [UAI-E-1001] 无效的 mesh 格式
    #[error("[UAI-E-1001] Invalid mesh format: {format}")]
    InvalidMeshFormat { format: String },

    /// [UAI-E-1002] Mesh 为空
    #[error("[UAI-E-1002] Empty mesh: {reason}")]
    EmptyMesh { reason: String },

    /// [UAI-E-1003] 退化三角面
    #[error("[UAI-E-1003] Degenerate triangle (area={area:.2e})")]
    DegenerateTriangle { area: f64 },

    /// [UAI-E-1004] 重复顶点
    #[error("[UAI-E-1004] Duplicate vertex at {position:?} (count={count})")]
    DuplicateVertex { position: [f64; 3], count: u32 },

    /// [UAI-E-1021] 请求字段级校验失败（`UAI-DD-MOD-013` / CASE-126）
    ///
    /// 与「JSON 解析失败」（`UAI-E-1020`）**严格区分**：解析失败 = 不是合法 JSON；
    /// schema 错误 = 结构合法但**字段缺失或取值非法**。
    ///
    /// 语义边界：本变体表示**请求未通过字段级校验，不进入任何内部模块**
    /// （CASE-126「不进入内部模块」）。`field` 为出错字段名，`reason` 为原因
    /// （如 `"required"` / `"unsupported value"`）。
    ///
    /// 目录 `UAI-Error-Code-Catalog` §6.9 原把本码登记为「未实装（V1+）」，
    /// 第 9 轮随 MOD-013 `RequestSchemaValidator` 实装而转为已实装。
    #[error("[UAI-E-1021] Request schema error: field '{field}': {reason}")]
    JsonSchemaError { field: String, reason: String },

    // ===== Topology (2xxx) =====
    /// [UAI-E-2030] 骨架生成失败
    ///
    /// 目录已登记但此前**代码中缺失**的变体（见 `UAI-Error-Code-Catalog` §2xxx）。
    /// 语义边界：表示"骨架未能产出"，与"输入 mesh 为空"（`EmptyMesh`）**严格区分**。
    #[error("[UAI-E-2030] Skeleton generation failed: {reason}")]
    SkeletonGenerationFailed { reason: String },

    /// [UAI-E-2010] 瓶颈检测无结果
    #[error("[UAI-E-2010] Bottleneck detection failed: {reason}")]
    BottleneckDetectionFailed { reason: String },

    /// [UAI-E-2012] 区域层级冲突
    #[error("[UAI-E-2012] Inconsistent hierarchy: {msg}")]
    InconsistentHierarchy { msg: String },

    /// [UAI-E-2020] 关节推理无结果
    #[error("[UAI-E-2020] Joint inference failed: {reason}")]
    JointInferenceFailed { reason: String },

    /// [UAI-E-3001] Provider 不存在
    #[error("[UAI-E-3001] Provider not found: {name}")]
    ProviderNotFound { name: String },

    /// [UAI-E-3031] 向量维度不匹配
    #[error("[UAI-E-3031] Vector dimension mismatch: expected {expected}, got {actual}")]
    VectorDimensionMismatch { expected: usize, actual: usize },

    /// [UAI-E-4001] 文件不存在
    #[error("[UAI-E-4001] File not found: {path}")]
    FileNotFound { path: String },

    /// [UAI-E-4003] 文件读取失败
    #[error("[UAI-E-4003] File read error: {path}: {source}")]
    FileReadError {
        path: String,
        #[source]
        source: io::Error,
    },

    // ===== Provider (3xxx) =====
    /// [UAI-E-3010] LLM 推理超时
    #[error("[UAI-E-3010] LLM timeout after {ms}ms")]
    LlmTimeout {
        /// 超时的毫秒数
        ms: u64,
    },

    /// [UAI-E-3011] LLM 速率限制
    #[error("[UAI-E-3011] LLM rate limited, retry after {retry_after_ms}ms")]
    LlmRateLimit {
        /// 建议重试等待毫秒数
        retry_after_ms: u64,
    },

    /// [UAI-E-3012] LLM 响应格式错误
    #[error("[UAI-E-3012] Invalid LLM response: {reason}")]
    LlmResponseInvalid {
        /// 附加上下文
        reason: String,
    },

    /// [UAI-E-3020] 物理仿真失败
    #[error("[UAI-E-3020] Physics simulation failed: {reason}")]
    PhysicsSimulationFailed {
        /// 附加上下文
        reason: String,
    },

    /// [UAI-E-3021] 物理仿真产生 NaN
    #[error("[UAI-E-3021] Physics simulation produced NaN")]
    PhysicsNaN,

    // ===== 配置 (5xxx) =====
    /// [UAI-E-5001] 必需配置缺失
    ///
    /// 目录 §6.9 原把本码登记为「基础设施层实现」（`uai-mock-providers` 的
    /// `MockConfigError`），第 11 轮 B-22 随 `From<MockConfigError> for UaiError`
    /// 汇入统一错误通道而转为**已实装**。
    #[error("[UAI-E-5001] Missing config: scenario '{scenario_id}'")]
    MissingConfig {
        /// 缺失配置的场景 ID
        scenario_id: String,
    },

    /// [UAI-E-5021] 配置文件解析失败
    ///
    /// 与 [`UaiError::MissingConfig`] **严格区分**：解析失败 = 配置文本不合法
    /// （YAML 语法错误或未知字段）；缺失 = 文本合法但请求的场景不存在。
    #[error("[UAI-E-5021] Config parse error: {reason}")]
    ConfigParseError {
        /// 附加上下文
        reason: String,
    },

    // ===== Internal (9xxx) =====
    /// [UAI-E-9001] 不变量违反
    #[error("[UAI-E-9001] Invariant violation: {msg}")]
    InvariantViolation { msg: String },

    /// [UAI-E-9003] 数值不稳定
    #[error("[UAI-E-9003] Numerical instability: {context}")]
    NumericalInstability { context: String },

    // ===== DSL 编译 (6xxx) =====
    /// [UAI-E-6001] DSL 语法错误
    ///
    /// 与 [`UaiError::DslSemanticError`] **严格区分**（`UAI-DD-DSL-006`）：
    /// 语法错误 = 结构不合法；语义错误 = 结构合法但违反约束。
    #[error("[UAI-E-6001] DSL syntax error: {reason}")]
    DslSyntaxError { reason: String },

    /// [UAI-E-6002] DSL 语义错误
    #[error("[UAI-E-6002] DSL semantic error: {reason}")]
    DslSemanticError { reason: String },

    /// [UAI-E-6010] Rig 编译失败（`UAI-DD-MOD-008` 四段式编译链）
    ///
    /// 与 `6001` / `6002` **严格区分**：后两者是 DSL **文本**不合法；本码表示
    /// DSL 文本合法、但**编译子阶段**失败（引用无效 / 缺可追溯信息等）。
    /// `stage` 为失败子阶段，`dsl_fragment_ref` 指向出错的 DSL 片段。
    #[error("[UAI-E-6010] Rig compile failed at stage '{stage}': {reason} (fragment: {dsl_fragment_ref})")]
    RigCompileFailed {
        /// 失败子阶段标识
        stage: String,
        /// 失败原因
        reason: String,
        /// 出错的 DSL 片段引用
        dsl_fragment_ref: String,
    },

    // ===== 经验回写 / 规律挖掘 (7xxx) =====
    /// [UAI-E-7001] 人工修正非法
    #[error("[UAI-E-7001] Invalid correction: {msg}")]
    InvalidCorrection { msg: String },

    /// [UAI-E-7002] 模式版本冲突
    #[error("[UAI-E-7002] Pattern version conflict: {msg}")]
    PatternVersionConflict { msg: String },
}

impl UaiError {
    /// 错误类别
    pub fn category(&self) -> ErrorCategory {
        match self {
            Self::InvalidMeshFormat { .. }
            | Self::EmptyMesh { .. }
            | Self::DegenerateTriangle { .. }
            | Self::DuplicateVertex { .. }
            | Self::JsonSchemaError { .. } => ErrorCategory::Parse,

            Self::FileNotFound { .. } | Self::FileReadError { .. } => ErrorCategory::Io,

            Self::SkeletonGenerationFailed { .. }
            | Self::BottleneckDetectionFailed { .. }
            | Self::InconsistentHierarchy { .. }
            | Self::JointInferenceFailed { .. } => ErrorCategory::Topology,

            Self::LlmTimeout { .. }
            | Self::LlmRateLimit { .. }
            | Self::LlmResponseInvalid { .. }
            | Self::PhysicsSimulationFailed { .. }
            | Self::PhysicsNaN
            | Self::ProviderNotFound { .. }
            | Self::VectorDimensionMismatch { .. } => ErrorCategory::Provider,

            Self::DslSyntaxError { .. }
            | Self::DslSemanticError { .. }
            | Self::RigCompileFailed { .. } => ErrorCategory::Dsl,

            Self::InvalidCorrection { .. } | Self::PatternVersionConflict { .. } => {
                ErrorCategory::Learning
            }

            Self::MissingConfig { .. } | Self::ConfigParseError { .. } => ErrorCategory::Config,

            Self::InvariantViolation { .. } | Self::NumericalInstability { .. } => {
                ErrorCategory::Internal
            }
        }
    }

    /// 错误码字符串 (如 "UAI-E-1001")
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidMeshFormat { .. } => "UAI-E-1001",
            Self::EmptyMesh { .. } => "UAI-E-1002",
            Self::DegenerateTriangle { .. } => "UAI-E-1003",
            Self::DuplicateVertex { .. } => "UAI-E-1004",
            Self::JsonSchemaError { .. } => "UAI-E-1021",
            Self::SkeletonGenerationFailed { .. } => "UAI-E-2030",
            Self::BottleneckDetectionFailed { .. } => "UAI-E-2010",
            Self::InconsistentHierarchy { .. } => "UAI-E-2012",
            Self::JointInferenceFailed { .. } => "UAI-E-2020",
            Self::LlmTimeout { .. } => "UAI-E-3010",
            Self::LlmRateLimit { .. } => "UAI-E-3011",
            Self::LlmResponseInvalid { .. } => "UAI-E-3012",
            Self::PhysicsSimulationFailed { .. } => "UAI-E-3020",
            Self::PhysicsNaN => "UAI-E-3021",
            Self::ProviderNotFound { .. } => "UAI-E-3001",
            Self::VectorDimensionMismatch { .. } => "UAI-E-3031",
            Self::FileNotFound { .. } => "UAI-E-4001",
            Self::FileReadError { .. } => "UAI-E-4003",
            Self::MissingConfig { .. } => "UAI-E-5001",
            Self::ConfigParseError { .. } => "UAI-E-5021",
            Self::DslSyntaxError { .. } => "UAI-E-6001",
            Self::DslSemanticError { .. } => "UAI-E-6002",
            Self::RigCompileFailed { .. } => "UAI-E-6010",
            Self::InvalidCorrection { .. } => "UAI-E-7001",
            Self::PatternVersionConflict { .. } => "UAI-E-7002",
            Self::InvariantViolation { .. } => "UAI-E-9001",
            Self::NumericalInstability { .. } => "UAI-E-9003",
        }
    }
}

impl From<io::Error> for UaiError {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::NotFound => Self::FileNotFound {
                path: e.to_string(),
            },
            _ => Self::FileReadError {
                path: "<unknown>".to_string(),
                source: e,
            },
        }
    }
}

/// Provider 层的错误统一汇入 `UaiError`（`ErrorCategory::Provider`）。
///
/// 依据 `UAI-Coding-Standards` §5.4「错误转换用 `From` 实现」。
impl From<crate::providers::LlmError> for UaiError {
    fn from(e: crate::providers::LlmError) -> Self {
        match e {
            crate::providers::LlmError::Timeout { ms } => Self::LlmTimeout { ms },
            crate::providers::LlmError::RateLimited { retry_after_ms } => {
                Self::LlmRateLimit { retry_after_ms }
            }
            crate::providers::LlmError::InvalidResponse { reason } => {
                Self::LlmResponseInvalid { reason }
            }
        }
    }
}

impl From<crate::providers::PhysicsError> for UaiError {
    fn from(e: crate::providers::PhysicsError) -> Self {
        match e {
            crate::providers::PhysicsError::SimulationFailed { reason } => {
                Self::PhysicsSimulationFailed { reason }
            }
            crate::providers::PhysicsError::NotANumber => Self::PhysicsNaN,
        }
    }
}

/// Rig 编译链的结构化错误汇入 `UaiError`（`ErrorCategory::Dsl`）。
///
/// 依据 `UAI-Coding-Standards` §5.4「错误转换用 `From` 实现」，并保持
/// `UAI-DD-MOD-008` 的 `CompileError{stage, reason, dsl_fragment_ref}` 三字段不丢。
impl From<crate::rig_compiler::CompileError> for UaiError {
    fn from(e: crate::rig_compiler::CompileError) -> Self {
        Self::RigCompileFailed {
            stage: e.stage.as_str().to_string(),
            reason: e.reason,
            dsl_fragment_ref: e.dsl_fragment_ref,
        }
    }
}

/// Result 便利类型
pub type Result<T> = std::result::Result<T, UaiError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display_format() {
        let err = UaiError::InvalidMeshFormat {
            format: "unknown".into(),
        };
        assert_eq!(err.to_string(), "[UAI-E-1001] Invalid mesh format: unknown");
        assert_eq!(err.code(), "UAI-E-1001");
        assert_eq!(err.category(), ErrorCategory::Parse);
    }

    #[test]
    fn test_error_io_conversion() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "no such file");
        let uai_err: UaiError = io_err.into();
        assert!(matches!(uai_err, UaiError::FileNotFound { .. }));
    }

    /// UAI-E-2030: 骨架生成失败必须与"输入 mesh 为空"可区分。
    ///
    /// 回归防线：PoC 阶段 `run_pipeline` 曾用 `EmptyMesh` 表达"未实现"，
    /// 使调用方无法区分"输入为空"与"该阶段尚未实现"。见 `UAI-Error-Code-Catalog`。
    #[test]
    fn test_error_skeleton_generation_failed_is_distinct_from_empty_mesh() {
        let err = UaiError::SkeletonGenerationFailed {
            reason: "pipeline not yet implemented (PoC stub)".into(),
        };
        assert_eq!(err.code(), "UAI-E-2030");
        assert_eq!(err.category(), ErrorCategory::Topology);
        assert!(err.to_string().starts_with("[UAI-E-2030]"));
        // 与 EmptyMesh 的 code / category 必须不同
        let empty = UaiError::EmptyMesh {
            reason: "no vertices".into(),
        };
        assert_ne!(err.code(), empty.code());
        assert_ne!(err.category(), empty.category());
    }

    /// UAI-E-1021: 请求字段级校验失败必须携带 `field` 与 `reason`，且两者都要出现在显示文本里。
    ///
    /// 依据 `error.rs` 自身的登记规矩「每个变体 ≥ 1 happy path + 1 error path」：
    /// - happy path：变体正确承载字段名与原因；
    /// - error path：与同属 `Parse` 类的 mesh 解析错误**码必须不同**（否则调用方无法区分
    ///   「请求不合法」与「输入资产不合法」）。
    #[test]
    fn test_error_json_schema_error_carries_field_and_reason() {
        let err = UaiError::JsonSchemaError {
            field: "asset_type".into(),
            reason: "required".into(),
        };
        assert_eq!(err.code(), "UAI-E-1021");
        assert_eq!(err.category(), ErrorCategory::Parse);
        assert_eq!(
            err.to_string(),
            "[UAI-E-1021] Request schema error: field 'asset_type': required"
        );
        // 字段名与原因必须真的可从显示文本读出（否则调用方无法定位出错字段）
        assert!(err.to_string().contains("asset_type"));
        assert!(err.to_string().contains("required"));

        // 同为 Parse 类，但码必须不同 —— 区分「请求不合法」与「输入资产不合法」
        let mesh = UaiError::InvalidMeshFormat {
            format: "unknown".into(),
        };
        assert_ne!(err.code(), mesh.code());
    }

    /// UAI-E-5001 / UAI-E-5021：mock 配置错误必须汇入统一错误通道（B-22）。
    ///
    /// 依据 `error.rs` 自身的登记规矩「每个变体 ≥ 1 happy path + 1 error path」：
    /// - happy path：两码各自可取、`category()` 落在 `Config`、显示文本带上下文；
    /// - error path：两码**必须互不相同**，且与 `Parse` / `Io` 类错误可区分
    ///   （否则调用方无法区分「配置缺失」与「配置解析失败」，也分不清配置问题与输入问题）。
    #[test]
    fn test_error_config_variants_are_distinct_and_categorized() {
        let missing = UaiError::MissingConfig {
            scenario_id: "ghost".into(),
        };
        let parse = UaiError::ConfigParseError {
            reason: "unknown field `preset_overall_pas`".into(),
        };

        assert_eq!(missing.code(), "UAI-E-5001");
        assert_eq!(parse.code(), "UAI-E-5021");
        assert_eq!(missing.category(), ErrorCategory::Config);
        assert_eq!(parse.category(), ErrorCategory::Config);
        assert_ne!(missing.code(), parse.code());

        assert_eq!(
            missing.to_string(),
            "[UAI-E-5001] Missing config: scenario 'ghost'"
        );
        assert!(parse.to_string().contains("preset_overall_pas"));

        // 配置类与解析 / IO 类必须可区分
        let mesh = UaiError::InvalidMeshFormat {
            format: "unknown".into(),
        };
        let io_err = UaiError::FileNotFound {
            path: "x.obj".into(),
        };
        assert_ne!(missing.category(), mesh.category());
        assert_ne!(missing.category(), io_err.category());
    }

    /// UAI-E-6010：Rig 编译失败必须与 DSL 文本错误可区分，且三字段不丢。
    ///
    /// - happy path：`From<CompileError>` 后 `stage` / `reason` / `dsl_fragment_ref`
    ///   三者都能从变体与显示文本读出；
    /// - error path：与 `6001` / `6002` 码必须不同（否则调用方无法区分
    ///   「DSL 文本不合法」与「编译子阶段失败」）。
    #[test]
    fn test_error_rig_compile_failed_keeps_three_fields() {
        let compile_err = crate::rig_compiler::CompileError::new(
            crate::rig_compiler::CompileStage::ArticulationToRig,
            "joint references unknown PART",
            "trunk.0",
        );
        let err: UaiError = compile_err.into();

        assert_eq!(err.code(), "UAI-E-6010");
        assert_eq!(err.category(), ErrorCategory::Dsl);
        match &err {
            UaiError::RigCompileFailed {
                stage,
                reason,
                dsl_fragment_ref,
            } => {
                assert_eq!(stage, "articulation_to_rig");
                assert_eq!(reason, "joint references unknown PART");
                assert_eq!(dsl_fragment_ref, "trunk.0");
            }
            other => panic!("expected RigCompileFailed, got {other:?}"),
        }
        let text = err.to_string();
        assert!(text.starts_with("[UAI-E-6010]"));
        assert!(text.contains("articulation_to_rig"));
        assert!(text.contains("trunk.0"));

        // 与 DSL 文本错误必须可区分
        let syntax = UaiError::DslSyntaxError { reason: "x".into() };
        let semantic = UaiError::DslSemanticError { reason: "x".into() };
        assert_ne!(err.code(), syntax.code());
        assert_ne!(err.code(), semantic.code());
    }
}
