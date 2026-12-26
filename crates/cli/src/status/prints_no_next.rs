use verbs::report::Report;

pub fn prints_no_next(report: &Report) -> bool {
    report.verb == "status" && report.outcome == "checkout"
}
