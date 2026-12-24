use super::{push_fields, PushFacts};
use crate::report::Report;

pub fn stopped_report(report: Report, facts: &PushFacts) -> Report {
    let mut fields = report.fields;
    fields.extend(push_fields(facts));
    Report { verb: "save-push".to_string(), fields, ..report }
}
