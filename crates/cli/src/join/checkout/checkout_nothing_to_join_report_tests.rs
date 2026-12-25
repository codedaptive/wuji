// codechi:test zut
use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::Oid;

use super::checkout_nothing_to_join_report;

#[test]
fn a_checkout_with_nothing_of_its_own_names_its_branch_and_parent() {
    let base = "3".repeat(40);
    assert_eq!(
        checkout_nothing_to_join_report("work-a", "main", &Oid::parse(&base).unwrap(), None),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Refused,
            outcome: "nothing-to-join".to_string(),
            lines: vec![
                "work-a changes nothing beyond main at 333333333333".to_string(),
                "nothing was joined; its commits and snapshots are kept".to_string(),
            ],
            owner: Some("work-a".to_string()),
            next: "check that the folder's own work is saved (ccwuji status), then ccwuji join".to_string(),
            fields: vec![("base".to_string(), OutValue::Text(base))],
        }
    );
}
