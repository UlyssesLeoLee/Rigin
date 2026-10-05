//! # 统一错误类型 (`UaiError`)
//!
//! 所有公开 API 失败时返回 `UaiError`。详见 `UAI-ERR-001` (30+ 错误码, 6 大类)。
//!
//! ## 设计原则
//!
//! - **thiserror derive**: 自动实现 `Error` trait (ADR-005)
//! - **错误码格式**: `[UAI-E-XXXX] <简明描述>: <附加上下文>`
//! - **可枚举**: 用户可 `match` 错误变体
//! - **可序列化**: JSON 错误输出便于日志聚合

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

    // ===== Topology (2xxx) =====
    // 本段变体由 topology / joint / skeleton 三个模块引入,
    // 错误码登记于 `UAI-Error-Code-Catalog §2xxx`。
    /// [UAI-E-2001] 拓扑图为空
    #[error("[UAI-E-2001] Empty topology graph: {details}")]
    EmptyGraph { details: String },

    /// [UAI-E-2010] Bottleneck 检测无结果
    #[error("[UAI-E-2010] Bottleneck detection failed: {details}")]
    BottleneckDetectionFailed { details: String },

    /// [UAI-E-2020] 关节推理无结果
    #[error("[UAI-E-2020] Joint inference failed: {details}")]
    JointInferenceFailed { details: String },

    /// [UAI-E-2021] 关节层级非法 (自环 / 环 / 多根)
    #[error("[UAI-E-2021] Joint hierarchy invalid: {details}")]
    JointHierarchyCycle { details: String },

    /// [UAI-E-2022] 关节轴非单位向量
    #[error("[UAI-E-2022] Invalid joint axis: {details}")]
    InvalidJointAxis { details: String },

    /// [UAI-E-2030] 骨架生成失败
    #[error("[UAI-E-2030] Skeleton generation failed: {details}")]
    SkeletonGenerationFailed { details: String },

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

    // ===== Config (5xxx) =====
    /// [UAI-E-5001] 配置或参数非法
    #[error("[UAI-E-5001] Invalid config: {msg}")]
    Config { msg: String },

    // ===== Internal (9xxx) =====
    /// [UAI-E-9001] 不变量违反
    #[error("[UAI-E-9001] Invariant violation: {msg}")]
    InvariantViolation { msg: String },

    /// [UAI-E-9003] 数值不稳定
    #[error("[UAI-E-9003] Numerical instability: {context}")]
    NumericalInstability { context: String },
}

impl UaiError {
    /// 错误类别
    pub fn category(&self) -> ErrorCategory {
        match self {
            Self::InvalidMeshFormat { .. }
            | Self::EmptyMesh { .. }
            | Self::DegenerateTriangle { .. }
            | Self::DuplicateVertex { .. } => ErrorCategory::Parse,

            Self::EmptyGraph { .. }
            | Self::BottleneckDetectionFailed { .. }
            | Self::JointInferenceFailed { .. }
            | Self::JointHierarchyCycle { .. }
            | Self::InvalidJointAxis { .. }
            | Self::SkeletonGenerationFailed { .. } => ErrorCategory::Topology,

            Self::FileNotFound { .. } | Self::FileReadError { .. } => ErrorCategory::Io,

            Self::Config { .. } => ErrorCategory::Config,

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
            Self::EmptyGraph { .. } => "UAI-E-2001",
            Self::BottleneckDetectionFailed { .. } => "UAI-E-2010",
            Self::JointInferenceFailed { .. } => "UAI-E-2020",
            Self::JointHierarchyCycle { .. } => "UAI-E-2021",
            Self::InvalidJointAxis { .. } => "UAI-E-2022",
            Self::SkeletonGenerationFailed { .. } => "UAI-E-2030",
            Self::FileNotFound { .. } => "UAI-E-4001",
            Self::FileReadError { .. } => "UAI-E-4003",
            Self::Config { .. } => "UAI-E-5001",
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

    /// 2xxx 拓扑类错误: 错误码 / 分类 / 显示格式三者一致
    ///
    /// 覆盖 UAI-Error-Code-Catalog §2xxx 登记的变体; 这些变体由
    /// `topology` / `joint` / `skeleton` 三个模块引入 (见各模块源码引用)。
    #[test]
    fn test_error_topology_variants() {
        let cases: Vec<(UaiError, &str, &str)> = vec![
            (
                UaiError::EmptyGraph {
                    details: "no nodes".into(),
                },
                "UAI-E-2001",
                "[UAI-E-2001] Empty topology graph: no nodes",
            ),
            (
                UaiError::BottleneckDetectionFailed {
                    details: "0 candidates".into(),
                },
                "UAI-E-2010",
                "[UAI-E-2010] Bottleneck detection failed: 0 candidates",
            ),
            (
                UaiError::JointInferenceFailed {
                    details: "no joint".into(),
                },
                "UAI-E-2020",
                "[UAI-E-2020] Joint inference failed: no joint",
            ),
            (
                UaiError::JointHierarchyCycle {
                    details: "joint 0 -> joint 0".into(),
                },
                "UAI-E-2021",
                "[UAI-E-2021] Joint hierarchy invalid: joint 0 -> joint 0",
            ),
            (
                UaiError::InvalidJointAxis {
                    details: "norm=0".into(),
                },
                "UAI-E-2022",
                "[UAI-E-2022] Invalid joint axis: norm=0",
            ),
            (
                UaiError::SkeletonGenerationFailed {
                    details: "no root".into(),
                },
                "UAI-E-2030",
                "[UAI-E-2030] Skeleton generation failed: no root",
            ),
        ];
        assert_eq!(cases.len(), 6, "2xxx 变体登记表有 6 条");
        for (err, code, display) in cases {
            assert_eq!(err.code(), code);
            assert_eq!(err.category(), ErrorCategory::Topology);
            assert_eq!(err.to_string(), display);
        }
    }
}
