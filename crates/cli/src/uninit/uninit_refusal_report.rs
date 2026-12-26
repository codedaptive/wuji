use super::UninitFinding;
use verbs::report::{ExitCode, OutValue, Report};

pub fn uninit_refusal_report(first: &UninitFinding, rest: &[UninitFinding]) -> Report {
    let mut lines = Vec::new();
    let mut objects = Vec::new();
    for finding in std::iter::once(first).chain(rest) {
        lines.push(finding.line.clone());
        objects.push(OutValue::Object(vec![
            ("check".into(), OutValue::Number(finding.check.into())),
            ("name".into(), OutValue::Text(finding.name.clone())),
            ("line".into(), OutValue::Text(finding.line.clone())),
        ]));
    }
    Report {
        verb: "uninit".into(),
        exit: ExitCode::Refused,
        outcome: "work-left".into(),
        lines,
        owner: None,
        next: first.next.clone(),
        fields: vec![("findings".into(), OutValue::List(objects))],
    }
}
