use super::UninitFinding;
use crate::report::{ExitCode, OutValue, Report};

pub fn uninit_refusal_report(findings: &[UninitFinding]) -> Report {
    let mut objects = Vec::new();
    for finding in findings {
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
        lines: findings.iter().map(|f| f.line.clone()).collect(),
        owner: None,
        next: findings.first().map(|f| f.next.clone()).unwrap_or_default(),
        fields: vec![("findings".into(), OutValue::List(objects))],
    }
}
