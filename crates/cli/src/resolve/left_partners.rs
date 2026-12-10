//! left_partners: the partners a resolve left behind, for left_set_report. Caller: run_resolve.
//! left_partners_tests covers each case.

use ::join::RequestBase;
use folders::RecordedBase;

/// The zones of `recorded`'s partners, in order, when the resolve's `base` (resolve_on_base_settling's answer) has no
/// partners: the rebase put the request on the zone tip without the partners its record named. Empty when there is
/// no base or the base has partners.
pub(crate) fn left_partners(base: Option<&RequestBase>, recorded: &RecordedBase) -> Vec<String> {
    match base {
        Some(base) if base.partners.is_empty() => {
            recorded.partners.iter().map(|partner| partner.zone.clone()).collect()
        }
        _ => Vec::new(),
    }
}
