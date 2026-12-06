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

/// 将 ISO-8601 时间戳格式化为紧凑的本地时间 `MM-DD HH:MM`。
pub fn format_session_time(iso: &str) -> String {
    let trimmed = iso.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    #[cfg(target_arch = "wasm32")]
    {
        let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(trimmed));
        if !d.get_time().is_nan() {
            let month = d.get_month() + 1;
            let day = d.get_date();
            let hour = d.get_hours();
            let min = d.get_minutes();
            return format!("{:02}-{:02} {:02}:{:02}", month, day, hour, min);
        }
    }

    format_iso_fallback_cst(trimmed)
}

/// 纯 Rust 兜底解析 `YYYY-MM-DDTHH:MM...`（UTC 尾缀 `+00:00`/`Z` 按东八区换算）。
fn format_iso_fallback_cst(iso: &str) -> String {
    let bytes = iso.as_bytes();
    if bytes.len() < 16 || bytes[4] != b'-' || bytes[7] != b'-' || (bytes[10] != b'T' && bytes[10] != b' ') || bytes[13] != b':' {
        return iso.to_string();
    }
    let Ok(year) = iso[0..4].parse::<i32>() else { return iso.to_string(); };
    let Ok(month) = iso[5..7].parse::<u32>() else { return iso.to_string(); };
    let Ok(day) = iso[8..10].parse::<u32>() else { return iso.to_string(); };
    let Ok(hour) = iso[11..13].parse::<u32>() else { return iso.to_string(); };
    let Ok(min) = iso[14..16].parse::<u32>() else { return iso.to_string(); };

    let is_utc = iso.ends_with('Z') || iso.ends_with("+00:00");
    if !is_utc {
        return format!("{:02}-{:02} {:02}:{:02}", month, day, hour, min);
    }

    let mut h = hour + 8;
    let mut d = day;
    let mut m = month;
    if h >= 24 {
        h -= 24;
        d += 1;
        let max_d = match m {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) { 29 } else { 28 },
            _ => 31,
        };
        if d > max_d {
            d = 1;
            m = if m >= 12 { 1 } else { m + 1 };
        }
    }
    format!("{:02}-{:02} {:02}:{:02}", m, d, h, min)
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

    #[test]
    fn test_format_session_time_utc_to_cst() {
        assert_eq!(format_session_time("2026-12-06T13:28:58.930945+00:00"), "12-06 21:28");
        assert_eq!(format_session_time("2026-12-06T20:15:00Z"), "12-07 04:15");
        assert_eq!(format_session_time(""), "");
    }
}
