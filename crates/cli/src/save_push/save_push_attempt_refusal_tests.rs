use super::{save_push_attempt_refusal, PushFacts};
use crate::report::{ExitCode, OutValue};

#[test]
fn save_push_attempt_refusal_leaves_work_untouched() {
    let facts = PushFacts { remote: Some("cloud".into()), refname: Some("refs/heads/req/cli/task".into()), ..PushFacts::default() };
    let report = save_push_attempt_refusal(&facts);
    assert_eq!(report.verb, "save-push");
    assert_eq!(report.exit, ExitCode::Refused);
    assert_eq!(report.outcome, "refused");
    assert_eq!(report.lines, ["save-push puts a request's branch on the remote; this is an attempt folder; nothing ran"]);
    assert_eq!(report.owner.as_deref(), Some("this request"));
    assert_eq!(report.next, "keep or drop the attempts, then ccwuji save-push in the request's folder");
    assert_eq!(report.fields, vec![
        ("saved".into(), OutValue::Raw(vec![])), ("commit".into(), OutValue::Null),
        ("remote".into(), OutValue::Text("cloud".into())), ("ref".into(), OutValue::Text("refs/heads/req/cli/task".into())),
        ("remote_commit".into(), OutValue::Null), ("unsaved".into(), OutValue::Texts(vec![])),
        ("kept".into(), OutValue::Null), ("reason".into(), OutValue::Null),
    ]);
}
