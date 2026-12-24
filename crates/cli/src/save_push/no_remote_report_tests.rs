use super::{no_remote_report, PushFacts};
use crate::report::{ExitCode, OutValue};

#[test]
fn no_remote_report_refuses_before_anything_runs() {
    let facts = PushFacts { refname: Some("refs/heads/req/cli/task".into()), ..PushFacts::default() };
    let report = no_remote_report(&facts);
    assert_eq!(report.verb, "save-push");
    assert_eq!(report.exit, ExitCode::Usage);
    assert_eq!(report.outcome, "no-remote");
    assert_eq!(report.lines, ["the Wuji config names no checkpoint_remote, so save-push has nowhere to push; nothing ran"]);
    assert_eq!(report.owner.as_deref(), Some("whoever set up Wuji in this repository"));
    assert_eq!(report.next, "set it with ccwuji init and --checkpoint-remote <name>, then ccwuji save-push");
    assert_eq!(report.fields, vec![
        ("saved".into(), OutValue::Raw(vec![])), ("commit".into(), OutValue::Null),
        ("remote".into(), OutValue::Null), ("ref".into(), OutValue::Text("refs/heads/req/cli/task".into())),
        ("remote_commit".into(), OutValue::Null), ("unsaved".into(), OutValue::Texts(vec![])),
        ("kept".into(), OutValue::Null), ("reason".into(), OutValue::Null),
    ]);
}
