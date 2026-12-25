// codechi:test zut
use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::Oid;

use super::{checkout_status_report, CheckoutStatus};

const BASE: &str = "1111111111111111111111111111111111111111";
const MOVED: &str = "2222222222222222222222222222222222222222";

#[test]
fn a_checkouts_status_is_one_line_per_fact() {
    let rows = [(BASE, 0, false, "main has not moved since the base"), (MOVED, 2, true, "main has moved since the base")];
    for (parent_tip, commits, moved, last) in rows {
        let status = CheckoutStatus {
            branch: "work-a".to_string(),
            parent: "main".to_string(),
            base: Oid::parse(BASE).unwrap(),
            parent_tip: Oid::parse(parent_tip).unwrap(),
            commits_above_base: commits,
        };
        let text = |value: &str| OutValue::Text(value.to_string());
        assert_eq!(
            checkout_status_report(&status),
            Report {
                verb: "status".to_string(),
                exit: ExitCode::Done,
                outcome: "checkout".to_string(),
                lines: vec![
                    "branch: work-a".to_string(),
                    "parent: main".to_string(),
                    format!("base: {BASE}"),
                    format!("parent tip: {parent_tip}"),
                    format!("commits above the base: {commits}"),
                    last.to_string(),
                ],
                owner: None,
                next: "nothing to do".to_string(),
                fields: vec![
                    ("branch".to_string(), text("work-a")),
                    ("parent".to_string(), text("main")),
                    ("base".to_string(), text(BASE)),
                    ("parent_tip".to_string(), text(parent_tip)),
                    ("commits_above_base".to_string(), OutValue::Number(commits as u64)),
                    ("parent_moved".to_string(), OutValue::Bool(moved)),
                ],
            },
            "{last}"
        );
    }
}
