//! The sums of the user's savings record over a period, for `ccwuji stats`. Pure; tested by sum_savings_log_tests.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use wuji_types::{parse_json, JsonValue};

use super::{utc_seconds, RepoSavings, SavingsSums};

/// Sums the lines of `text` (savings.jsonl, SPEC-cli 01 "The tokens-saved record") whose time is at or after
/// `since`, per repository and in total. An empty line is skipped. A line that is not a JSON object with a
/// `YYYY-MM-DDTHH:MM:SSZ` time, numeric output_tokens and baseline_tokens, and a repo that is a string, null or
/// absent is unreadable and counted, whatever its time; absent and null repos share one row.
pub fn sum_savings_log(text: &str, since: u64) -> SavingsSums {
    let mut sums = SavingsSums::default();
    let mut rows: BTreeMap<Option<String>, RepoSavings> = BTreeMap::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let Some((time, repo, output, baseline)) = read_line(line) else {
            sums.unreadable += 1;
            continue;
        };
        if !u64::try_from(time).is_ok_and(|time| time >= since) {
            continue;
        }
        let row = rows.entry(repo.clone()).or_insert_with(|| RepoSavings { repo, ..RepoSavings::default() });
        add(row, output, baseline);
        add(&mut sums.total, output, baseline);
    }
    sums.repositories = rows.into_values().collect();
    sums.repositories.sort_by_key(|row| (Reverse(row.saved_tokens), row.repo.is_none(), row.repo.clone()));
    sums
}

fn add(row: &mut RepoSavings, output: u64, baseline: u64) {
    row.calls += 1;
    row.output_tokens = row.output_tokens.saturating_add(output);
    row.baseline_tokens = row.baseline_tokens.saturating_add(baseline);
    row.saved_tokens = row.saved_tokens.saturating_add(baseline.saturating_sub(output));
}

/// The line's time in seconds, its repo, output_tokens and baseline_tokens; None when any is missing or not usable.
fn read_line(line: &str) -> Option<(i64, Option<String>, u64, u64)> {
    let Ok(JsonValue::Object(members)) = parse_json(line) else {
        return None;
    };
    let member = |name: &str| members.iter().find(|(key, _)| key == name).map(|(_, value)| value);
    let time = match member("time")? {
        JsonValue::String(time) => utc_seconds(time)?,
        _ => return None,
    };
    let repo = match member("repo") {
        None | Some(JsonValue::Null) => None,
        Some(JsonValue::String(repo)) => Some(repo.clone()),
        Some(_) => return None,
    };
    match (member("output_tokens")?, member("baseline_tokens")?) {
        (JsonValue::Number(output), JsonValue::Number(baseline)) => Some((time, repo, *output, *baseline)),
        _ => None,
    }
}
