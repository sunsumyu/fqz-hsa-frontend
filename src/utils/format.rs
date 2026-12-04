//! Pure formatting utility functions

/// Format token quantities into human-readable compact notation (e.g. 1.25M t, 45.2k t, 500 t).
pub fn format_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.2}M t", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k t", n as f64 / 1_000.0)
    } else {
        format!("{} t", n)
    }
}

/// Format duration in milliseconds to human-readable string.
pub fn format_duration_ms(ms: u64) -> String {
    if ms >= 1000 {
        format!("{:.2}s", ms as f64 / 1000.0)
    } else {
        format!("{}ms", ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_tokens_millions() {
        assert_eq!(format_tokens(1_250_000), "1.25M t");
        assert_eq!(format_tokens(10_000_000), "10.00M t");
    }

    #[test]
    fn test_format_tokens_thousands() {
        assert_eq!(format_tokens(45_200), "45.2k t");
        assert_eq!(format_tokens(1_000), "1.0k t");
    }

    #[test]
    fn test_format_tokens_small() {
        assert_eq!(format_tokens(500), "500 t");
        assert_eq!(format_tokens(0), "0 t");
    }

    // --- 边界补充测试 ---

    #[test]
    fn test_format_tokens_boundary_999_and_1000() {
        // 千位边界：999 保持原值，1000 进入 k 区间
        assert_eq!(format_tokens(999), "999 t");
        assert_eq!(format_tokens(1000), "1.0k t");
        assert_eq!(format_tokens(1_001), "1.0k t");
    }

    #[test]
    fn test_format_tokens_boundary_999_999_and_1m() {
        // 百万边界：999_999 四舍五入显示为 "1000.0k t"（千分位进位展示特性），
        // 1_000_000 进入 M 区间 —— 固化当前展示口径
        assert_eq!(format_tokens(999_999), "1000.0k t");
        assert_eq!(format_tokens(1_000_000), "1.00M t");
    }

    #[test]
    fn test_format_tokens_very_large() {
        // 超大数值仅显示为 M 级（无溢出）
        let s = format_tokens(u64::MAX);
        assert!(s.ends_with("M t"), "超大数值应稳定显示为 M 级: {}", s);
    }

    #[test]
    fn test_format_tokens_exact_half_rounding() {
        // 1450 → 1.45 → {:.1} → "1.4k t"（银行家舍入之外的普通四舍五入）
        assert_eq!(format_tokens(1450), "1.4k t");
        assert_eq!(format_tokens(1500), "1.5k t");
    }

    #[test]
    fn test_format_duration_boundaries() {
        assert_eq!(format_duration_ms(0), "0ms");
        assert_eq!(format_duration_ms(999), "999ms");
        assert_eq!(format_duration_ms(1000), "1.00s");
        assert_eq!(format_duration_ms(1500), "1.50s");
        assert_eq!(format_duration_ms(60_000), "60.00s");
    }
}
