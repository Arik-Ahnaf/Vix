//! Reading and writing times. All times are in seconds.

/// `m:ss`, as on the ruler and clips.
pub fn short(seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

/// `m:ss.cc`, as beside the playback controls.
pub fn precise(seconds: f64) -> String {
    let centis = (seconds.max(0.0) * 100.0).round() as u64;
    format!(
        "{}:{:02}.{:02}",
        centis / 6000,
        centis / 100 % 60,
        centis % 100
    )
}

/// Reads `ss`, `mm:ss` or `hh:mm:ss`. The seconds may have a fraction.
pub fn parse(text: &str) -> Option<f64> {
    let parts: Vec<&str> = text.trim().split(':').collect();
    if parts.len() > 3 {
        return None;
    }
    let (seconds, larger) = parts.split_last()?;
    if !seconds.starts_with(|c: char| c.is_ascii_digit())
        || !seconds.chars().all(|c| c.is_ascii_digit() || c == '.')
    {
        return None;
    }
    let seconds: f64 = seconds.parse().ok()?;
    if !larger.is_empty() && seconds >= 60.0 {
        return None;
    }

    let mut whole = 0.0;
    for (i, part) in larger.iter().enumerate() {
        let value: u32 = part.parse().ok()?;
        if i > 0 && value >= 60 {
            return None;
        }
        whole = whole * 60.0 + f64::from(value);
    }
    Some(whole * 60.0 + seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_times() {
        assert_eq!(short(0.0), "0:00");
        assert_eq!(short(24.0), "0:24");
        assert_eq!(short(3600.0), "60:00");
        assert_eq!(precise(12.04), "0:12.04");
        assert_eq!(precise(59.999), "1:00.00");
        assert_eq!(precise(-1.0), "0:00.00");
    }

    #[test]
    fn parses_times() {
        assert_eq!(parse("00:00:00"), Some(0.0));
        assert_eq!(parse("01:02:03"), Some(3723.0));
        assert_eq!(parse("1:05.5"), Some(65.5));
        assert_eq!(parse(" 90 "), Some(90.0));
    }

    #[test]
    fn rejects_bad_times() {
        for text in [
            "", ":", "abc", "1:", "1:60", "1:60:00", "1:2:3:4", "-5", "inf", "1.2.3",
        ] {
            assert_eq!(parse(text), None, "{text:?}");
        }
    }
}
