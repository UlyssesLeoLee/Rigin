//! # Observability (日志/追踪初始化)
//!
//! 详见 [`UAI-LOG-001` §7]。
//!
//! [`UAI-LOG-001` §7]: ../../docs/03-detailed-design/UAI-Log-Design.md

use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// 初始化日志 (`PoC` 默认: pretty + INFO)
///
/// **日志写 `stderr`，不写 `stdout`**（2026-12-25 第 35 轮修正）：
/// `fmt::layer()` 的**默认** writer 是 `stdout` ⇒ 只要运行期产生任何日志
/// （网格校验告警、LLM 降级、物理未参与……），`uai-cli <cmd> --json` 的
/// **stdout 就不再是合法 JSON** —— 日志行与 JSON 载荷混在同一流里，
/// 消费方（`| jq`、脚本 `json.loads`）会直接解析失败。
/// 实测：`uai-cli batch-submit tests/fixtures/edge_cases --json` 的 stdout
/// 头部是 `… WARN uai_core::pipeline: mesh validation warning …`，
/// 其后才是 `{ "status": "success", … }` ⇒ **数据通道被日志污染**。
///
/// 改为 `stderr` 后：日志仍在控制台可见（默认 stderr 同样打印到终端），
/// 而 **stdout 只承载数据** ⇒ `--json` 模式恢复「可直接解析」的契约。
pub fn init() {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let fmt_layer = fmt::layer()
        .with_writer(std::io::stderr)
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
