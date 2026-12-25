use std::path::PathBuf;

use super::{OutValue, Report};

pub fn with_settled(mut report: Report, settled: &[PathBuf], onto: &str) -> Report {
    if !settled.is_empty() {
        report.lines.push(format!("settled {} receipt paths to {onto}", settled.len()));
    }
    let paths = settled.iter().map(|path| path.display().to_string()).collect();
    report.fields.push(("settled".to_string(), OutValue::Texts(paths)));
    report
}
