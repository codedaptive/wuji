// codechi:test zit
//! tokens_saved_section: the heading, the rows with their percent rounded down (0 with no baseline), the total and
//! estimates lines, the no-answers form, the unreadable line only when there are unreadable lines, and the --json
//! object's text. Unit test: SavingsSums is plain data; the object is rendered with render_json.

use super::{tokens_saved_section, RepoSavings, SavingsSums};
use crate::report::render_json;
use verbs::report::{ExitCode, Report};

/// 2024-03-08T00:00:00Z.
const SINCE: u64 = 1_709_856_000;

const ESTIMATES: &str = "estimates: each answer and the git output it replaces, counted at four characters to a \
                         token; an upper bound, as if all of that output would have been read";

const COUNTED_JSON: &str = r#""counted":"each answer and the git output it replaces, counted at four characters to a token; an upper bound, as if all of that output would have been read""#;

fn row(repo: Option<&str>, calls: u64, output_tokens: u64, baseline_tokens: u64, saved_tokens: u64) -> RepoSavings {
    RepoSavings { repo: repo.map(ToString::to_string), calls, output_tokens, baseline_tokens, saved_tokens }
}

#[test]
fn tokens_saved_section_lines_and_object() {
    let rows = [
        (
            "rows, percent rounded down and zero baseline, unreadable",
            SavingsSums {
                repositories: vec![row(Some("alpha"), 2, 1, 3, 2), row(None, 1, 0, 0, 0)],
                total: row(None, 3, 1, 3, 2),
                unreadable: 2,
            },
            vec![
                "tokens saved since 2024-03-08T00:00:00Z (estimates)",
                "alpha: 2 answers, saved ≈ 2 tokens of 3 (66%)",
                "(repository not recorded): 1 answers, saved ≈ 0 tokens of 0 (0%)",
                "total: 3 answers, saved ≈ 2 tokens of 3 (66%)",
                ESTIMATES,
                "unreadable savings lines: 2",
            ],
            format!(
                r#"{{"since":"2024-03-08T00:00:00Z","estimate":true,{COUNTED_JSON},"repositories":[{{"repo":"alpha","calls":2,"output_tokens":1,"baseline_tokens":3,"saved_tokens":2,"percent":66}},{{"repo":null,"calls":1,"output_tokens":0,"baseline_tokens":0,"saved_tokens":0,"percent":0}}],"total":{{"calls":3,"output_tokens":1,"baseline_tokens":3,"saved_tokens":2,"percent":66}},"unreadable":2}}"#
            ),
        ),
        (
            "no answers",
            SavingsSums::default(),
            vec!["tokens saved since 2024-03-08T00:00:00Z (estimates)", "no answers recorded since 2024-03-08T00:00:00Z"],
            format!(
                r#"{{"since":"2024-03-08T00:00:00Z","estimate":true,{COUNTED_JSON},"repositories":[],"total":{{"calls":0,"output_tokens":0,"baseline_tokens":0,"saved_tokens":0,"percent":0}},"unreadable":0}}"#
            ),
        ),
        (
            "no answers, unreadable lines",
            SavingsSums { unreadable: 1, ..SavingsSums::default() },
            vec![
                "tokens saved since 2024-03-08T00:00:00Z (estimates)",
                "no answers recorded since 2024-03-08T00:00:00Z",
                "unreadable savings lines: 1",
            ],
            format!(
                r#"{{"since":"2024-03-08T00:00:00Z","estimate":true,{COUNTED_JSON},"repositories":[],"total":{{"calls":0,"output_tokens":0,"baseline_tokens":0,"saved_tokens":0,"percent":0}},"unreadable":1}}"#
            ),
        ),
    ];
    for (name, sums, lines, object) in rows {
        let (got_lines, got_object) = tokens_saved_section(&sums, SINCE);
        assert_eq!(got_lines, lines, "{name}");
        let report = Report {
            verb: "stats".to_string(),
            exit: ExitCode::Done,
            outcome: "counted".to_string(),
            lines: Vec::new(),
            owner: None,
            next: String::new(),
            fields: vec![("tokens_saved".to_string(), got_object)],
        };
        let json = render_json(&report);
        assert!(json.ends_with(&format!(",\"tokens_saved\":{object}}}\n")), "{name}: {json}");
    }
}
