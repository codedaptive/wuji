// codechi:test zit
use super::absorb_refusal;
use verbs::report::{ExitCode, Holder};

type Row<'a> = (&'a str, Holder, bool, &'a [String], Option<(&'a str, &'a str)>);

#[test]
fn absorb_refusal_answers() {
    let attempts = vec!["refs/heads/try/core/task/1".to_string(), "/w/task-2".to_string()];
    let rows: Vec<Row> = vec![
        ("free", Holder::Request, false, &[], None),
        ("paused", Holder::Request, true, &[], Some(("a join is paused in this folder, so absorb rewrites nothing", "ccwuji resolve"))),
        ("paused and attempts", Holder::Request, true, &attempts, Some(("a join is paused in this folder, so absorb rewrites nothing", "ccwuji resolve"))),
        ("checkout free", Holder::Checkout, false, &[], None),
        ("checkout paused", Holder::Checkout, true, &[], Some(("a join is paused in this folder, so absorb rewrites nothing", "ccwuji resolve"))),
        (
            "attempts",
            Holder::Request,
            false,
            &attempts,
            Some((
                "attempts of this request remain (refs/heads/try/core/task/1, /w/task-2), so absorb rewrites nothing",
                "wait for the harness to keep or drop the attempts",
            )),
        ),
    ];
    let mut failed = Vec::new();
    for (name, holder, paused, attempts, expected) in rows {
        let result = std::panic::catch_unwind(|| {
            let report = absorb_refusal(paused, attempts, holder);
            let Some((why, next)) = expected else {
                assert_eq!(report, None, "{name}");
                return;
            };
            let report = report.unwrap_or_else(|| panic!("{name}: no refusal"));
            assert_eq!(report.verb, "absorb", "{name}");
            assert_eq!(report.exit, ExitCode::Refused, "{name}");
            if matches!(holder, Holder::Checkout) { assert_eq!(report.owner.as_deref(), Some("this checkout"), "{name}"); }
            assert_eq!(report.lines, vec![why, "nothing changed"], "{name}");
            assert_eq!(report.next, next, "{name}");
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
