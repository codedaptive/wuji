//! refuse_if_paused: the check a verb whose op would move zone/<z> makes before it moves anything.
//! No sibling test: it runs git (find_paused_zone); zone_paused_refusal_tests covers the refusal it gives.

use gitio::Git;

use super::{find_paused_zone, resolve_in_next, zone_paused_refusal};
use crate::report::{failure_report, Report};

/// Ok when `zone` is not paused. Paused: zone_paused_refusal under `verb` with the verb's `nothing` line and next
/// `cd <folder>, then ccwuji resolve --actor <name>` (resolve_in_next). A pause that cannot be found or read is
/// failure_report with why.
pub(crate) fn refuse_if_paused(git: &Git, verb: &str, zone: &str, nothing: &str) -> Result<(), Report> {
    match find_paused_zone(git, zone) {
        Ok(None) => Ok(()),
        Ok(Some(paused)) => {
            Err(zone_paused_refusal(verb, zone, &paused.folder, nothing, &resolve_in_next(&paused.folder)))
        }
        Err(why) => Err(failure_report(verb, &why)),
    }
}
