//! paused_zone_line: the line after-publish gives a zone it left out because it is paused in its zone folder
//! (SPEC-cli 06).
//! No sibling test: after_publish_report_tests.rs
//! (a_zone_found_paused_or_a_refused_pause_sets_line_exit_owner_and_next) asserts its text in the report.

use std::path::Path;

/// `zone <z> is paused in <folder>: ccwuji resolve there first`.
pub fn paused_zone_line(zone: &str, folder: &Path) -> String {
    format!("zone {zone} is paused in {}: ccwuji resolve there first", folder.display())
}
