// codechi:test rit
//! sum_savings_log: the lines at or after the cutoff summed per repository and in total, a null or absent repo as
//! one row, output above baseline saving 0 for that line, the rows most saved first (ties by name, the unnamed row
//! last), and every line it cannot use counted unreadable. Unit test: a plain function over text.

use super::{sum_savings_log, RepoSavings, SavingsSums};

/// 2024-03-08T00:00:00Z.
const SINCE: u64 = 1_709_856_000;

fn line(time: &str, repo: &str, output: u64, baseline: u64) -> String {
    format!(
        r#"{{"time":"{time}",{repo}"folder":"/f","verb":"status","output_tokens":{output},"baseline_tokens":{baseline},"session":null}}"#
    )
}

fn row(repo: Option<&str>, calls: u64, output_tokens: u64, baseline_tokens: u64, saved_tokens: u64) -> RepoSavings {
    RepoSavings { repo: repo.map(ToString::to_string), calls, output_tokens, baseline_tokens, saved_tokens }
}

#[test]
fn sum_savings_log_sums_the_period_per_repository() {
    let in_period = "2024-03-09T10:00:00Z";
    let log = [
        line(in_period, r#""repo":"alpha","#, 10, 100),
        line(in_period, r#""repo":"alpha","#, 50, 40),
        line("2024-03-08T00:00:00Z", r#""repo":"beta","#, 5, 200),
        line(in_period, r#""repo":null,"#, 1, 11),
        line(in_period, "", 0, 5),
        line(in_period, r#""repo":"gamma","#, 5, 20),
        line(in_period, r#""repo":"delta","#, 5, 20),
        line("2024-03-07T23:59:59Z", r#""repo":"alpha","#, 0, 1000),
        "not json".to_string(),
        String::new(),
        line(in_period, r#""repo":5,"#, 1, 2),
        line("yesterday", r#""repo":"alpha","#, 1, 2),
        r#"{"time":"2024-03-09T10:00:00Z","repo":"alpha","output_tokens":1}"#.to_string(),
        "[1]".to_string(),
    ]
    .join("\n");
    let rows = [
        ("empty record", String::new(), SavingsSums::default()),
        (
            "two repos, a null one, ties and unreadable lines",
            log,
            SavingsSums {
                repositories: vec![
                    row(Some("beta"), 1, 5, 200, 195),
                    row(Some("alpha"), 2, 60, 140, 90),
                    row(Some("delta"), 1, 5, 20, 15),
                    row(Some("gamma"), 1, 5, 20, 15),
                    row(None, 2, 1, 16, 15),
                ],
                total: row(None, 7, 76, 396, 330),
                unreadable: 5,
            },
        ),
    ];
    for (name, text, expected) in rows {
        assert_eq!(sum_savings_log(&text, SINCE), expected, "{name}");
    }
}
