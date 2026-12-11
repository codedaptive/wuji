//! The tokens-saved section of `ccwuji stats` (SPEC-cli 05): its plain lines and its --json object.
//! Pure; tested by tokens_saved_section_tests.

use super::{RepoSavings, SavingsSums};
use crate::report::OutValue;
use crate::savings_record::rfc3339_utc;

/// What the estimates count, the words after `estimates: ` on the plain line and the JSON `counted` member.
const COUNTED: &str = "each answer and the git output it replaces, counted at four characters to a token; an upper \
                       bound, as if all of that output would have been read";

/// The name of the row for lines that record no repository.
const NOT_RECORDED: &str = "(repository not recorded)";

/// Lines: `tokens saved since <since> (estimates)`; then, with answers in the period, one line per row in the sums'
/// order, the total line and the estimates line, or else `no answers recorded since <since>`; then
/// `unreadable savings lines: N` only when N > 0. Each row is `<repo>: <calls> answers, saved ≈ <S> tokens of <B>
/// (<P>%)`, P being 100·S/B rounded down, 0 when B is 0. The object: since, estimate (true), counted,
/// repositories, total (no repo) and unreadable.
pub fn tokens_saved_section(sums: &SavingsSums, since: u64) -> (Vec<String>, OutValue) {
    let since = rfc3339_utc(since);
    let mut lines = vec![format!("tokens saved since {since} (estimates)")];
    if sums.total.calls == 0 {
        lines.push(format!("no answers recorded since {since}"));
    } else {
        lines.extend(sums.repositories.iter().map(|row| row_line(row.repo.as_deref().unwrap_or(NOT_RECORDED), row)));
        lines.push(row_line("total", &sums.total));
        lines.push(format!("estimates: {COUNTED}"));
    }
    if sums.unreadable > 0 {
        lines.push(format!("unreadable savings lines: {}", sums.unreadable));
    }
    let repositories = sums
        .repositories
        .iter()
        .map(|row| {
            let repo = row.repo.clone().map_or(OutValue::Null, OutValue::Text);
            OutValue::Object([vec![("repo".to_string(), repo)], row_members(row)].concat())
        })
        .collect();
    let object = OutValue::Object(vec![
        ("since".to_string(), OutValue::Text(since)),
        ("estimate".to_string(), OutValue::Bool(true)),
        ("counted".to_string(), OutValue::Text(COUNTED.to_string())),
        ("repositories".to_string(), OutValue::List(repositories)),
        ("total".to_string(), OutValue::Object(row_members(&sums.total))),
        ("unreadable".to_string(), OutValue::Number(sums.unreadable)),
    ]);
    (lines, object)
}

fn row_line(name: &str, row: &RepoSavings) -> String {
    format!(
        "{name}: {} answers, saved ≈ {} tokens of {} ({}%)",
        row.calls,
        row.saved_tokens,
        row.baseline_tokens,
        percent(row)
    )
}

fn row_members(row: &RepoSavings) -> Vec<(String, OutValue)> {
    vec![
        ("calls".to_string(), OutValue::Number(row.calls)),
        ("output_tokens".to_string(), OutValue::Number(row.output_tokens)),
        ("baseline_tokens".to_string(), OutValue::Number(row.baseline_tokens)),
        ("saved_tokens".to_string(), OutValue::Number(row.saved_tokens)),
        ("percent".to_string(), OutValue::Number(percent(row))),
    ]
}

/// Saved is never above baseline, so the percent is at most 100; u128 keeps 100·S from overflowing.
fn percent(row: &RepoSavings) -> u64 {
    match row.baseline_tokens {
        0 => 0,
        baseline => u64::try_from(u128::from(row.saved_tokens) * 100 / u128::from(baseline)).unwrap_or(100),
    }
}
