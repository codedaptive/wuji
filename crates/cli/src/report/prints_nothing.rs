use verbs::report::{ExitCode, Report};

pub fn prints_nothing(report: &Report) -> bool {
    report.verb == "guard-hook" && report.exit == ExitCode::Done
}
