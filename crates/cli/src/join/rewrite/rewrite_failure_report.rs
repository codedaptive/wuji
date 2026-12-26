use std::path::Path;

use verbs::report::Report;
use verbs::request_base::{base_read_report, BaseReadError};
use wuji_types::Oid;

pub(super) fn rewrite_failure_report(
    verb: &str,
    folder: &Path,
    earlier: &[String],
    done: Option<&str>,
    onto: Option<&Oid>,
    error: BaseReadError,
) -> Report {
    let why = match error {
        BaseReadError::Gone => {
            let before = earlier.iter().cloned().chain(done.map(str::to_string)).collect();
            return base_read_report(verb, folder, before, BaseReadError::Gone);
        }
        BaseReadError::Failed(why) => why,
    };
    let what = match (done, onto) {
        (Some(done), _) => {
            format!("{done}; the folder record was not rewritten and the folder did not move: {why}")
        }
        (None, Some(onto)) => format!(
            "the folder record of {} was not rewritten to base {onto} and the folder did not move: {why}",
            folder.display()
        ),
        (None, None) => format!(
            "the folder record of {} was not rewritten and the folder did not move: {why}",
            folder.display()
        ),
    };
    base_read_report(verb, folder, earlier.to_vec(), BaseReadError::Failed(what))
}
