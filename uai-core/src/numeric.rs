//! # 数值转换工具 (Numeric Helpers)
//!
//! 集中放置**跨模块复用**的数值转换，消除散落各处的 `as` 转换。
//!
//! ## 为什么要集中
//!
//! CI 门禁为 `cargo clippy --all-targets --all-features -- -D warnings`
//! （见 `.github/workflows/ci.yml`），而 workspace 开启了 `clippy::pedantic`：
//! `cast_precision_loss`（`usize`/`u32` → `f32`）与 `cast_possible_truncation`
//! 都是 **deny 级**告警。直接写 `n as f32` 既触发告警，**又真的可能丢精度**
//! （`usize` 在 64 位平台可达 2^64，而 `f32` 尾数只有 23 位）。
//!
//! 本模块提供的转换是**饱和转换**（saturating）：超出目标类型范围时取该类型的
//! 上界，而不是静默回绕或截断。

/// 将 `usize` 计数饱和转换为 `f32`
///
/// - `usize` → `u32`：超过 `u32::MAX` 时饱和为 `u32::MAX`
/// - `u32` → `f32`：超出 `f32` 精确表示范围（2^24）时**必然**丢精度，
///   这是 `f32` 的表示能力上限，无法通过转换消除；此处保证**不发生回绕**
///   且结果单调不减。
///
/// 用于把"节点数 / 边数 / 顶点数"等计数转成特征向量的 `f32` 分量。
pub fn count_to_f32(count: usize) -> f32 {
    u32_count_to_f32(u32::try_from(count).unwrap_or(u32::MAX))
}

/// 将 `u32` 计数饱和转换为 `f32`
///
/// 与 [`count_to_f32`] 同义，供已有 `u32` 计数（如节点度数）使用。
///
/// > **精度说明**：`u32 → f32` 是**有损**转换（`f32` 尾数 24 位 < `u32` 32 位），
/// > Rust 因此不提供 `From<u32> for f32`。对"计数"语义可接受：
/// > 超过 2^24 的计数在特征向量中本就没有区分度；
/// > 且本函数保证**不回绕**（`u32::MAX` → `4294967296.0` 而非 `0.0`）。
pub fn u32_count_to_f32(count: u32) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    {
        count as f32
    }
}

/// 将 `f64` 饱和转换为 `i64`（用于网格坐标量化）
///
/// - `NaN` → `0`（无意义值，不参与分桶）
/// - `±∞` 与超出 `i64` 范围的值 → 饱和到 `i64::MAX` / `i64::MIN`
///   （与"超大有限值"的处理保持一致：`floor(∞)` 仍是 `∞`）
/// - 其余 → **向负无穷取整**（`floor`），保证量化分桶关于原点对称
///
/// > **为什么必须 floor 而不是截断**
/// >
/// `as i64` 对负数是**向零截断**：`-0.5` 与 `0.5` 都会得到 `0`，
/// 于是量化容差 `eps` 两侧、位于原点附近的两个顶点会被**错误合并**，
/// 直接破坏拓扑图（节点数变少、边被误判为自环）。
///
/// # Examples
///
/// ```
/// use uai_core::numeric::saturating_floor_to_i64;
///
/// assert_eq!(saturating_floor_to_i64(0.5), 0);
/// assert_eq!(saturating_floor_to_i64(-0.5), -1);
/// assert_eq!(saturating_floor_to_i64(f64::NAN), 0);
/// ```
pub fn saturating_floor_to_i64(value: f64) -> i64 {
    // i64 的精确整数区间上界（2^63）。用字面量而非 `i64::MAX as f64`：
    // 后者是 `i64 → f64` 的有损转换，会触发 `cast_precision_loss`。
    const I64_LIMIT: f64 = 9_223_372_036_854_775_808.0;
    if value.is_nan() {
        return 0;
    }
    let floored = value.floor();
    if floored >= I64_LIMIT {
        i64::MAX
    } else if floored <= -I64_LIMIT {
        i64::MIN
    } else {
        // 经过上面的范围守卫，此处 `floored` 必然落在 `i64` 可表示区间内。
        #[allow(clippy::cast_possible_truncation)]
        {
            floored as i64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_to_f32_is_monotonic_and_saturates() {
        assert!(count_to_f32(0).abs() < f32::EPSILON);
        assert!((count_to_f32(8) - 8.0).abs() < f32::EPSILON);
        assert!(count_to_f32(usize::MAX) > 0.0);
        assert!(count_to_f32(10) > count_to_f32(9));
    }

    #[test]
    fn test_u32_count_to_f32() {
        assert!((u32_count_to_f32(4) - 4.0).abs() < f32::EPSILON);
    }

    /// 量化分桶必须**关于原点对称**——否则原点附近的顶点会被错误合并。
    #[test]
    fn test_floor_is_symmetric_around_origin() {
        assert_eq!(saturating_floor_to_i64(0.5), 0);
        assert_eq!(saturating_floor_to_i64(-0.5), -1);
        // 关键：-0.5 与 +0.5 必须落在**不同**分桶
        assert_ne!(
            saturating_floor_to_i64(-0.5),
            saturating_floor_to_i64(0.5),
            "negative and positive halves must not share a bucket"
        );
    }

    #[test]
    fn test_non_finite_and_overflow_are_handled() {
        assert_eq!(saturating_floor_to_i64(f64::NAN), 0);
        assert_eq!(saturating_floor_to_i64(f64::INFINITY), i64::MAX);
        assert_eq!(saturating_floor_to_i64(f64::NEG_INFINITY), i64::MIN);
        assert_eq!(saturating_floor_to_i64(1e30), i64::MAX);
        assert_eq!(saturating_floor_to_i64(-1e30), i64::MIN);
    }
}
