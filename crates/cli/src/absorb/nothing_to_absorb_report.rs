//! nothing_to_absorb_report: absorb with no changed path to fold (SPEC-cli 02, "ccwuji absorb").
//! nothing_to_absorb_report_tests covers it.

use crate::report::{ExitCode, Report};

/// Done (exit 0), outcome "nothing-to-absorb", the line `nothing to absorb` then `cap_lines` (save's lines for the
/// files the size cap left unsaved), nothing moved, with `next`: what status gives for the folder.
pub(crate) fn nothing_to_absorb_report(cap_lines: Vec<String>, next: &str) -> Report {
    Report {
        verb: "absorb".to_string(),
        exit: ExitCode::Done,
        outcome: "nothing-to-absorb".to_string(),
        lines: std::iter::once("nothing to absorb".to_string()).chain(cap_lines).collect(),
        owner: None,
        next: next.to_string(),
        fields: Vec::new(),
    }
}
