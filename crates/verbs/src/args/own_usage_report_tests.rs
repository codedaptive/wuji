// codechi:test zut
use super::{own_usage_report, usage_report, UsageError};
use crate::report::{ExitCode, Report};

#[test]
fn a_checkout_usage_answer_names_its_own_verb_only() {
    let rows = [
        ("join", "ccwuji join [--key <operation key>] [--json]"),
        ("need", "ccwuji need <path>... [--key <key>] [--json]"),
        ("status", "ccwuji status [--json]"),
    ];
    for (verb, next) in rows {
        let reason = "--key needs a value".to_string();
        let full = usage_report(&UsageError { verb: Some(verb.to_string()), reason, json: false });
        assert_eq!(
            own_usage_report(full),
            Report {
                verb: verb.to_string(),
                exit: ExitCode::Usage,
                outcome: "usage".to_string(),
                lines: vec!["--key needs a value".to_string()],
                owner: None,
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{verb}"
        );
    }
}
