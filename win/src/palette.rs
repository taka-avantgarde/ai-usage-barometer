use std::time::{SystemTime, UNIX_EPOCH};

pub const APP_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
pub const WARN_USED_PCT: i32 = 70;
pub const DANGER_USED_PCT: i32 = 90;

pub const CL_OK: &str = "#C66D28";
pub const CL_WARN: &str = "#B65A1E";
pub const CL_DANGER: &str = "#C52E22";

pub const CX_OK: &str = "#1A8BA6";
pub const CX_WARN: &str = "#52768A";
pub const CX_DANGER: &str = "#783F78";

pub const GM_OK: &str = "#158F6A";
pub const GM_WARN: &str = "#5E7B3A";
pub const GM_DANGER: &str = "#8C3B5A";

pub const BG_GAUGE: (u8, u8, u8, u8) = (0x20, 0x25, 0x2B, 0xF0);
pub const BG_DETAIL: (u8, u8, u8, u8) = (0x20, 0x25, 0x2B, 0xFF);
pub const BG_SETTINGS_OUTER: (u8, u8, u8, u8) = (0x0E, 0x10, 0x14, 0xFF);
pub const BG_SETTINGS_CARD: (u8, u8, u8, u8) = (0x15, 0x18, 0x1F, 0xFF);
pub const BORDER_SUBTLE: (u8, u8, u8, u8) = (0xFF, 0xFF, 0xFF, 0x17);
pub const HAIRLINE: (u8, u8, u8, u8) = (0xFF, 0xFF, 0xFF, 0x12);
pub const FG_PRIMARY: (u8, u8, u8, u8) = (0xEB, 0xF0, 0xF5, 0xFF);
pub const FG_MUTED: (u8, u8, u8, u8) = (0x8F, 0x96, 0xA6, 0xFF);
pub const FG_DIM: (u8, u8, u8, u8) = (0x8C, 0x8C, 0x8C, 0xFF);
pub const ACCENT_ORANGE: (u8, u8, u8, u8) = (0xFF, 0x9F, 0x0A, 0xFF);
pub const BLUE_ON: (u8, u8, u8, u8) = (0x0A, 0x84, 0xFF, 0xFF);
pub const SWITCH_OFF: (u8, u8, u8, u8) = (0x39, 0x39, 0x3D, 0xFF);
pub const SAVED_GREEN: (u8, u8, u8, u8) = (0x15, 0x8F, 0x6A, 0xFF);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceId {
    Claude,
    Codex,
    Gemini,
}

#[allow(dead_code)]
impl ServiceId {
    pub fn display_name(self) -> &'static str {
        match self {
            ServiceId::Claude => "Claude",
            ServiceId::Codex => "Codex",
            ServiceId::Gemini => "Gemini",
        }
    }

    pub fn base_hex(self) -> &'static str {
        match self {
            ServiceId::Claude => CL_OK,
            ServiceId::Codex => CX_OK,
            ServiceId::Gemini => GM_OK,
        }
    }
}

pub fn used_to_color_hex(service: ServiceId, used_pct: i32) -> &'static str {
    match service {
        ServiceId::Claude => {
            if used_pct >= DANGER_USED_PCT {
                CL_DANGER
            } else if used_pct >= WARN_USED_PCT {
                CL_WARN
            } else {
                CL_OK
            }
        }
        ServiceId::Codex => {
            if used_pct >= DANGER_USED_PCT {
                CX_DANGER
            } else if used_pct >= WARN_USED_PCT {
                CX_WARN
            } else {
                CX_OK
            }
        }
        ServiceId::Gemini => {
            if used_pct >= DANGER_USED_PCT {
                GM_DANGER
            } else if used_pct >= WARN_USED_PCT {
                GM_WARN
            } else {
                GM_OK
            }
        }
    }
}

pub fn parse_hex_rgb(hex: &str) -> (u8, u8, u8) {
    let trimmed = hex.trim().trim_start_matches('#');
    if trimmed.len() == 6 {
        if let Ok(v) = u32::from_str_radix(trimmed, 16) {
            return (((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8);
        }
    }
    (FG_PRIMARY.0, FG_PRIMARY.1, FG_PRIMARY.2)
}

pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Strict SemVer validator matching `^v?[0-9]+\.[0-9]+\.[0-9]+$`.
pub fn is_valid_semver(s: &str) -> bool {
    let body = s.strip_prefix('v').unwrap_or(s);
    let mut parts = body.split('.');
    let Some(a) = parts.next() else { return false };
    let Some(b) = parts.next() else { return false };
    let Some(c) = parts.next() else { return false };
    if parts.next().is_some() {
        return false;
    }
    [a, b, c]
        .iter()
        .all(|p| !p.is_empty() && p.bytes().all(|ch| ch.is_ascii_digit()))
}

pub fn semver_is_newer(candidate: &str, current: &str) -> bool {
    if !is_valid_semver(candidate) || !is_valid_semver(current) {
        return false;
    }
    let parse = |s: &str| -> (u64, u64, u64) {
        let mut it = s
            .strip_prefix('v')
            .unwrap_or(s)
            .split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0));
        (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
    };
    parse(candidate) > parse(current)
}

/// Howard Hinnant's civil-from-days inverse: days since 1970-01-01.
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = m as u64;
    let d = d as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

/// Parse an ISO-8601 timestamp (`Z`, `+HH:MM`, `-HH:MM`, fractional seconds) or numeric epoch string.
pub fn parse_iso_epoch(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if s.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
        if let Ok(v) = s.parse::<i64>() {
            return (v > 0).then_some(v);
        }
    }
    let bytes = s.as_bytes();
    if bytes.len() < 19 || bytes[4] != b'-' || bytes[7] != b'-' || (bytes[10] != b'T' && bytes[10] != b' ') {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    let hour: i64 = s.get(11..13)?.parse().ok()?;
    let min: i64 = s.get(14..16)?.parse().ok()?;
    let sec: i64 = s.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || min > 59 || sec > 60 {
        return None;
    }
    let mut rest = &s[19..];
    if rest.starts_with('.') {
        let end = rest[1..]
            .find(|c: char| !c.is_ascii_digit())
            .map(|i| i + 1)
            .unwrap_or(rest.len());
        rest = &rest[end..];
    }
    let offset_secs: i64 = if rest.is_empty() || rest == "Z" || rest == "z" {
        0
    } else {
        let sign = match rest.as_bytes().first()? {
            b'+' => 1i64,
            b'-' => -1i64,
            _ => return None,
        };
        let tz = &rest[1..];
        let (oh, om) = if let Some((h, m)) = tz.split_once(':') {
            (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?)
        } else if tz.len() == 4 {
            (tz[0..2].parse::<i64>().ok()?, tz[2..4].parse::<i64>().ok()?)
        } else if tz.len() == 2 {
            (tz.parse::<i64>().ok()?, 0)
        } else {
            return None;
        };
        sign * (oh * 3600 + om * 60)
    };
    let days = days_from_civil(year, month, day);
    Some(days * 86_400 + hour * 3600 + min * 60 + sec - offset_secs)
}

pub fn format_remaining(resets_at: i64, now: i64) -> String {
    if resets_at <= 0 {
        return String::new();
    }
    let delta = resets_at - now;
    if delta <= 0 {
        return String::new();
    }
    if delta >= 86_400 {
        format!("{}d {}h", delta / 86_400, (delta % 86_400) / 3600)
    } else if delta >= 3600 {
        format!("{}h {:02}m", delta / 3600, (delta % 3600) / 60)
    } else {
        format!("{}m", (delta / 60).max(1))
    }
}

pub fn format_clock_hms(epoch: i64) -> String {
    // Simple UTC-free local-ish HH:MM:SS fallback; Win32 layer can supply local time string.
    let s = epoch.rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_thresholds_match_atlas_ssot() {
        assert_eq!(used_to_color_hex(ServiceId::Claude, 0), "#C66D28");
        assert_eq!(used_to_color_hex(ServiceId::Claude, 69), "#C66D28");
        assert_eq!(used_to_color_hex(ServiceId::Claude, 70), "#B65A1E");
        assert_eq!(used_to_color_hex(ServiceId::Claude, 89), "#B65A1E");
        assert_eq!(used_to_color_hex(ServiceId::Claude, 90), "#C52E22");

        assert_eq!(used_to_color_hex(ServiceId::Codex, 50), "#1A8BA6");
        assert_eq!(used_to_color_hex(ServiceId::Codex, 75), "#52768A");
        assert_eq!(used_to_color_hex(ServiceId::Codex, 95), "#783F78");

        assert_eq!(used_to_color_hex(ServiceId::Gemini, 10), "#158F6A");
        assert_eq!(used_to_color_hex(ServiceId::Gemini, 70), "#5E7B3A");
        assert_eq!(used_to_color_hex(ServiceId::Gemini, 99), "#8C3B5A");
    }

    #[test]
    fn semver_rejects_injection_and_compares_correctly() {
        assert!(is_valid_semver("v0.11.0"));
        assert!(is_valid_semver("0.11.0"));
        assert!(!is_valid_semver("v9.9.9\" & calc.exe"));
        assert!(!is_valid_semver("v0.11"));
        assert!(!is_valid_semver("v0.11.0-beta"));
        assert!(!is_valid_semver(""));
        assert!(semver_is_newer("v0.11.0", "v0.10.7"));
        assert!(semver_is_newer("0.11.1", "0.11.0"));
        assert!(!semver_is_newer("v0.10.7", "v0.11.0"));
        assert!(!semver_is_newer("v0.11.0", "v0.11.0"));
        assert!(!semver_is_newer("v9.9.9;rm -rf /", "v0.11.0"));
    }

    #[test]
    fn iso_epoch_and_remaining_formatting() {
        assert_eq!(parse_iso_epoch("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_iso_epoch("2026-12-26T00:00:00Z"), Some(1_798_243_200));
        assert_eq!(
            parse_iso_epoch("2026-12-26T09:00:00.123456+09:00"),
            Some(1_798_243_200)
        );
        assert_eq!(parse_iso_epoch("2026-12-25T19:00:00-05:00"), Some(1_798_243_200));
        assert_eq!(format_remaining(10_000, 10_000), "");
        assert_eq!(format_remaining(10_000 + 45, 10_000), "1m");
        assert_eq!(format_remaining(10_000 + 3600 * 2 + 60 * 5, 10_000), "2h 05m");
        assert_eq!(format_remaining(10_000 + 86_400 * 3 + 3600 * 4, 10_000), "3d 4h");
    }
}
