// codechi:test zut
use verbs::report::{ExitCode, OutValue};
use wuji_types::Oid;

use super::push_report;
use crate::push_answer::PushAnswer;

#[test]
fn push_preserves_the_answer_and_orders_the_branch_fields() {
    let tip = Oid::parse(&"a".repeat(40)).unwrap();
    for (answer, next, remote_commit, reason) in [
        (
            PushAnswer {
                exit: ExitCode::Done,
                outcome: "remote-ahead".into(),
                lines: vec!["nothing was pushed".into()],
                owner: None,
                next: None,
                remote_commit: Some(Oid::parse(&"b".repeat(40)).unwrap()),
                kept: None,
                reason: None,
            },
            "nothing to do",
            OutValue::Text("b".repeat(40)),
            OutValue::Null,
        ),
        (
            PushAnswer {
                exit: ExitCode::Refused,
                outcome: "push-refused".into(),
                lines: vec!["cloud refused refs/heads/main: protected".into()],
                owner: Some("whoever runs cloud".into()),
                next: Some("fix what cloud refused, then ccwuji push main".into()),
                remote_commit: None,
                kept: None,
                reason: Some("protected".into()),
            },
            "fix what cloud refused, then ccwuji push main",
            OutValue::Null,
            OutValue::Text("protected".into()),
        ),
    ] {
        let report = push_report(&answer, "main", &tip, "cloud", "refs/heads/main");
        assert_eq!(report.verb, "push");
        assert_eq!(report.exit, answer.exit);
        assert_eq!(report.outcome, answer.outcome);
        assert_eq!(report.lines, answer.lines);
        assert_eq!(report.owner, answer.owner);
        assert_eq!(report.next, next);
        assert_eq!(
            report.fields,
            vec![
                ("branch".into(), OutValue::Text("main".into())),
                ("commit".into(), OutValue::Text("a".repeat(40))),
                ("remote".into(), OutValue::Text("cloud".into())),
                ("ref".into(), OutValue::Text("refs/heads/main".into())),
                ("remote_commit".into(), remote_commit),
                ("reason".into(), reason),
            ],
            "{}", answer.outcome
        );
    }
}
