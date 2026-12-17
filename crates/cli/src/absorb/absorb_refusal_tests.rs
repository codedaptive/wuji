// codechi:test zit
use super::absorb_refusal;
use crate::report::ExitCode;

/// A row's name, whether a join is paused, the attempts, then the expected why line and next (None: no refusal).
type Row<'a> = (&'a str, bool, &'a [String], Option<(&'a str, &'a str)>);

#[test]
fn absorb_refusal_answers() {
    let attempts = vec!["refs/heads/try/core/task/1".to_string(), "/w/task-2".to_string()];
    let rows: Vec<Row> = vec![
        ("free", false, &[], None),
        ("paused", true, &[], Some(("a join is paused in this folder, so absorb rewrites nothing", "ccwuji resolve"))),
        ("paused and attempts", true, &attempts, Some(("a join is paused in this folder, so absorb rewrites nothing", "ccwuji resolve"))),
        (
            "attempts",
            false,
            &attempts,
            Some((
                "attempts of this request remain (refs/heads/try/core/task/1, /w/task-2), so absorb rewrites nothing",
                "wait for the harness to keep or drop the attempts",
            )),
        ),
    ];
    for (name, paused, attempts, expected) in rows {
        let report = absorb_refusal(paused, attempts);
        let Some((why, next)) = expected else {
            assert_eq!(report, None, "{name}");
            continue;
        };
        let report = report.unwrap_or_else(|| panic!("{name}: no refusal"));
        assert_eq!(report.verb, "absorb", "{name}");
        assert_eq!(report.exit, ExitCode::Refused, "{name}");
        assert_eq!(report.lines, vec![why, "nothing changed"], "{name}");
        assert_eq!(report.next, next, "{name}");
    }
}
