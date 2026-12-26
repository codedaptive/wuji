use std::path::Path;

use super::BaseReadError;
use crate::report::{failure_report, folder_gone_report, Report};

pub fn base_read_report(verb: &str, folder: &Path, earlier: Vec<String>, error: BaseReadError) -> Report {
    match error {
        BaseReadError::Gone => folder_gone_report(verb, folder, earlier),
        BaseReadError::Failed(why) => {
            let report = failure_report(verb, &why);
            Report { lines: [earlier, report.lines].concat(), ..report }
        }
    }
}
