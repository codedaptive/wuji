use super::verb_names;
use crate::report::Report;

const PARTNERS_FORM: &str = " [--with <zone>|<zone>/<request>]...";

pub fn own_usage_report(report: Report) -> Report {
    let every_verb = format!("verbs: {}", verb_names());
    Report {
        lines: report.lines.into_iter().filter(|line| *line != every_verb).collect(),
        next: report.next.replace(PARTNERS_FORM, ""),
        ..report
    }
}
