/// Formats milliseconds as `00h:00m:00s:000ms` (exact port of `MillisecondsToText` in Program.cs).
pub fn milliseconds_to_text(ms: i64) -> String {
    let safe_ms = ms.max(0);
    let total_seconds = safe_ms / 1000;
    let milliseconds = safe_ms % 1000;
    let total_minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    let total_hours = total_minutes / 60;
    let minutes = total_minutes % 60;

    format!(
        "{:02}h:{:02}m:{:02}s:{:03}ms",
        total_hours, minutes, seconds, milliseconds
    )
}

/// Formats milliseconds as `00h:00m:` (exact port of `MillisecondsToTextShorter` in Program.cs).
pub fn milliseconds_to_text_shorter(ms: i64) -> String {
    let safe_ms = ms.max(0);
    let total_minutes = safe_ms / 60_000;
    let total_hours = total_minutes / 60;
    let minutes = total_minutes % 60;

    format!("{:02}h:{:02}m:", total_hours, minutes)
}

/// Formats bits into human-readable decimal & binary byte units (exact port of `BitsToText` in Program.cs).
pub fn bits_to_text(bit: i64) -> String {
    let bytes = (bit.max(0)) / 8;
    if bytes < 1024 {
        format!("{}B", bytes)
    } else if bytes < 1_048_576 {
        let b = bytes as f64;
        format!("{:.2}KB ({:.2}KiB)", b / 1000.0, b / 1024.0)
    } else if bytes < 1_073_742_000 {
        let b = bytes as f64;
        format!("{:.2}MB ({:.2}MiB)", b / 1_000_000.0, b / 1_048_576.0)
    } else if bytes < 1_099_512_000_000 {
        let b = bytes as f64;
        format!(
            "{:.2}GB ({:.2}GiB)",
            b / 1_000_000_000.0,
            b / 1_073_742_000.0
        )
    } else {
        let b = bytes as f64;
        format!(
            "{:.2}TB  ({:.2}TiB)",
            b / 1_000_000_000_000.0,
            b / 1_099_512_000_000.0
        )
    }
}

/// Extracts the 4-digit year from an ISO-8601 timestamp string (e.g. `"\"2024-11-11T11:11:11.111Z\""`).
pub fn extract_year_from_timestamp(ts: &str) -> Option<i64> {
    let cleaned = ts.trim().trim_matches('"');
    if cleaned.len() >= 4 {
        cleaned[0..4].parse::<i64>().ok()
    } else {
        None
    }
}

pub fn anonymize_guild_or_channel_id(guid: Option<i64>, do_anonymize: bool) -> String {
    if do_anonymize {
        return "[Channel/Guild id hidden]".to_string();
    }
    match guid {
        Some(id) => id.to_string(),
        None => "_".to_string(),
    }
}
