// codechi:test zut
use verbs::report::{ExitCode, Report};

use super::prints_no_next;

#[test]
fn only_checkout_status_prints_no_next() {
    for (verb, outcome, expected) in [
        ("status", "checkout", true),
        ("status", "saved", false),
        ("join", "checkout", false),
    ] {
        let report = Report {
            verb: verb.into(),
            exit: ExitCode::Done,
            outcome: outcome.into(),
            lines: Vec::new(),
            owner: None,
            next: String::new(),
            fields: Vec::new(),
        };
        assert_eq!(prints_no_next(&report), expected, "{verb} {outcome}");
    }
}
