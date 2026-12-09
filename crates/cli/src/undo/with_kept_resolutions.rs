//! with_kept_resolutions: a `ccwuji undo` report of a resolve step with the remembered resolutions that
//! put_back_resolutions kept because a later resolve changed them.

use crate::report::Report;

/// `report` with one line per key of `kept`, in order: `remembered resolution <key> was changed since, so it is
/// kept`. Exit, outcome, next, owner and fields are unchanged: the spec names no --json field for them.
pub fn with_kept_resolutions(mut report: Report, kept: &[String]) -> Report {
    report
        .lines
        .extend(kept.iter().map(|key| format!("remembered resolution {key} was changed since, so it is kept")));
    report
}
