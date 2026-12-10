//! join_paused_refusal: join's answer to a zone paused in its zone folder (SPEC-cli 03 join item 2 "A paused zone",
//! 06 "While a zone is paused"), given after item 1's save and before join::join, under `join-<zone>`.
//! Shell API: run_join calls it with find_paused_zone's answer; join_paused_refusal_tests covers it.

use crate::report::{failure_report, with_moved_first, Report};
use crate::zone_pause::{resolve_in_next, zone_paused_refusal, PausedZone};

const VERB: &str = "join";

/// Ok when `found` holds no pause. A pause: zone_paused_refusal under join for `zone` and the pause's folder, with
/// the line `nothing was joined` and next `ccwuji resolve --actor <name> in <folder>, then ccwuji join`. A pause that could not be
/// found or read (`found`'s Err) is failure_report with why. Either refusal puts `moved` (moved_before's line: what
/// the save before it moved) first.
pub(crate) fn join_paused_refusal(
    found: Result<Option<PausedZone>, String>,
    zone: &str,
    moved: Option<&str>,
) -> Result<(), Report> {
    let report = match found {
        Ok(None) => return Ok(()),
        Ok(Some(paused)) => {
            let next = format!("{}, then ccwuji join", resolve_in_next(&paused.folder));
            zone_paused_refusal(VERB, zone, &paused.folder, "nothing was joined", &next)
        }
        Err(why) => failure_report(VERB, &why),
    };
    Err(Report { lines: with_moved_first(moved, report.lines), ..report })
}
