use verbs::report::Report;

pub fn with_repeat_next(mut report: Report, plain: &str, repeat: &str) -> Report {
    if let Some(lead) = report.next.strip_suffix(plain) {
        report.next = format!("{lead}{repeat}");
    }
    report
}
