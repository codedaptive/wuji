// codechi:test zut
use verbs::report::{ExitCode, OutValue, Report};

use super::parent_checked_out_report;

#[test]
fn a_checkouts_parent_checked_out_elsewhere_is_one_line_per_path() {
    assert_eq!(
        parent_checked_out_report("main", &["/w/main".into()]),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Refused,
            outcome: "checked-out".to_string(),
            lines: vec![
                "main is checked out at /w/main, so moving it would leave that checkout's files behind the branch"
                    .to_string(),
            ],
            owner: Some("whoever works in /w/main".to_string()),
            next: "git -C /w/main switch --detach, then repeat the same command".to_string(),
            fields: vec![
                ("branch".to_string(), OutValue::Text("main".to_string())),
                ("checked_out".to_string(), OutValue::Texts(vec!["/w/main".to_string()])),
            ],
        }
    );
    let two = parent_checked_out_report("main", &["/w/main".into(), "/w/other".into()]);
    assert_eq!(
        two.lines,
        [
            "main is checked out at /w/main, so moving it would leave that checkout's files behind the branch",
            "main is checked out at /w/other, so moving it would leave that checkout's files behind the branch",
        ]
    );
}
