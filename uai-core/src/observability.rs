//! # Observability (日志/追踪初始化)
//!
//! 详见 [`UAI-LOG-001` §7`].
//!
//! [`UAI-LOG-001` §7`]: ../../docs/03-detailed-design/UAI-Log-Design.md

use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// 初始化日志 (PoC 默认: pretty + INFO)
pub fn init() {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let fmt_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(false)
        .with_line_number(true)
        .with_file(false)
        .with_level(true);

    let _ = tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer)
        .try_init();
}
