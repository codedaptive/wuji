//! read_resolutions: the landing batch's members that landed on a resolution, in landing order, in the cli's words,
//! read by publish.
//! No sibling test: it reads the landing state through land's read_landing_resolutions, which first runs git to find
//! the common dir; landing_state_error_report_tests covers its error's text. The integration test
//! crates/cli/tests/land_runs/land_flow/resolution.rs reaches it through the binary.

use gitio::{Git, Oid};

use super::landing_state_error_report;
use crate::report::Report;

/// read_landing_resolutions' pairs of change ID and resolution commit; no landing state is an empty list; an Err is
/// landing_state_error_report(verb, error).
pub fn read_resolutions(git: &Git, verb: &str) -> Result<Vec<(String, Oid)>, Report> {
    land::read_landing_resolutions(git)
        .map(Option::unwrap_or_default)
        .map_err(|error| landing_state_error_report(verb, &error))
}
