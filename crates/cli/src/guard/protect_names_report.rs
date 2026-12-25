use crate::args::{usage_report, UsageError};
use crate::report::{failure_report, Report};

pub fn protect_names_report(
    checked: Result<Result<(), String>, wuji_types::GitError>,
    verb: &str,
    json: bool,
) -> Option<Report> {
    match checked {
        Err(error) => Some(failure_report(verb, &format!("git could not check a --protect name: {error}"))),
        Ok(Err(reason)) => Some(usage_report(&UsageError { verb: Some(verb.to_string()), reason, json })),
        Ok(Ok(())) => None,
    }
}
