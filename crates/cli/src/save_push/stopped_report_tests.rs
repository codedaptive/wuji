use super::{stopped_report, PushFacts};
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn stopped_report_preserves_the_save_answer_and_appends_push_fields() {
    for (name, exit, outcome) in [("refusal", ExitCode::Refused, "refused"), ("busy", ExitCode::Busy, "busy")] {
        let original = Report {
            verb: "save".into(), exit, outcome: outcome.into(), lines: vec!["save stopped".into()],
            owner: Some("this request".into()), next: "try again".into(),
            fields: vec![("written".into(), OutValue::Bool(false))],
        };
        let facts = PushFacts { remote: Some("cloud".into()), refname: Some("refs/heads/req/cli/task".into()), ..PushFacts::default() };
        let report = stopped_report(original, &facts);
        assert_eq!(report.verb, "save-push", "{name}");
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(report.outcome, outcome, "{name}");
        assert_eq!(report.lines, ["save stopped"], "{name}");
        assert_eq!(report.owner.as_deref(), Some("this request"), "{name}");
        assert_eq!(report.next, "try again", "{name}");
        assert_eq!(report.fields, vec![
            ("written".into(), OutValue::Bool(false)), ("saved".into(), OutValue::Raw(vec![])),
            ("commit".into(), OutValue::Null), ("remote".into(), OutValue::Text("cloud".into())),
            ("ref".into(), OutValue::Text("refs/heads/req/cli/task".into())),
            ("remote_commit".into(), OutValue::Null), ("unsaved".into(), OutValue::Texts(vec![])),
            ("kept".into(), OutValue::Null), ("reason".into(), OutValue::Null),
        ], "{name}");
    }
}
