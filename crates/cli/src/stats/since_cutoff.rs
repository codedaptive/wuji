//! The start of `ccwuji stats`' tokens-saved period, from its --since word. Tested by since_cutoff_tests.

use super::utc_seconds;

/// The default period, `7d` (SPEC-cli 05).
const DEFAULT_DAYS: u64 = 7;

/// Seconds since 1970 at which the period starts, given `now`. None is 7 days back; `<n>d` and `<n>h` are n days or
/// hours back (n digits only); `YYYY-MM-DD` is that date at 00:00 UTC, a real date. A start before 1970 is 0. Any
/// other word is Err with the reason, which the caller reports as stats' usage (exit 2).
pub fn since_cutoff(word: Option<&str>, now: u64) -> Result<u64, String> {
    let Some(word) = word else {
        return Ok(now.saturating_sub(DEFAULT_DAYS * 86_400));
    };
    let back = |count: &str, unit: u64| {
        let count = count.parse::<u64>().ok().filter(|_| count.bytes().all(|b| b.is_ascii_digit()))?;
        Some(now.saturating_sub(count.saturating_mul(unit)))
    };
    let cutoff = match (word.strip_suffix('d'), word.strip_suffix('h')) {
        (Some(days), _) => back(days, 86_400),
        (_, Some(hours)) => back(hours, 3600),
        _ => utc_seconds(&format!("{word}T00:00:00Z"))
            .filter(|_| word.len() == 10)
            .map(|secs| u64::try_from(secs).unwrap_or(0)),
    };
    cutoff.ok_or_else(|| format!("--since takes <n>d, <n>h or YYYY-MM-DD, not {word:?}"))
}
