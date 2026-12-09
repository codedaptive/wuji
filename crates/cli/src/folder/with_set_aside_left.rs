//! A `ccwuji folder` removal's report with the set-aside folders finish_set_aside could not delete (SPEC-cli 05
//! folder remove, keep, drop).

use folders::SetAsideLeft;

use super::path_why_value;
use crate::report::{ExitCode, OutValue, Report};

/// `report` with one line `its files set aside at <path> were not all deleted: <why>` per `left`; its exit and
/// outcome stand, as the removal does. When any is left, a Done report's next becomes `ccwuji sweep` and any other
/// keeps its own next with `, then ccwuji sweep` after it. The field `set_aside_left` is, with `as_list` (keep,
/// drop), a list of {path, why}, empty when none; else (remove) the first {path, why}, or null.
pub fn with_set_aside_left(mut report: Report, left: &[SetAsideLeft], as_list: bool) -> Report {
    for folder in left {
        let (path, why) = (folder.path.display(), &folder.why);
        report.lines.push(format!("its files set aside at {path} were not all deleted: {why}"));
    }
    if !left.is_empty() {
        report.next = match report.exit {
            ExitCode::Done => "ccwuji sweep".to_string(),
            _ => format!("{}, then ccwuji sweep", report.next),
        };
    }
    let mut objects = left.iter().map(|folder| path_why_value(&folder.path, &folder.why));
    let field = if as_list { OutValue::List(objects.collect()) } else { objects.next().unwrap_or(OutValue::Null) };
    report.fields.push(("set_aside_left".to_string(), field));
    report
}
