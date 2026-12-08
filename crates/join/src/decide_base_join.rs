//! decide_base_join: the join decision for a request made on a partner merge. decide_base_join_tests covers
//! each rule.

use crate::base_join_decision::BaseJoinDecision;
use crate::base_join_read::BaseJoinRead;
use std::iter::once;

/// The rules, in this order: the request tip in the zone -> Joined; the current partners are the recorded ones
/// (zone, request and tip, in the same order) and the base's parents are exactly the zone tip followed by their
/// tips -> ReplayOntoZone from the base onto the zone tip; anything else (the zone or a partner moved, a partner
/// added, dropped or reordered) -> Remerge.
pub(crate) fn decide_base_join(read: &BaseJoinRead) -> BaseJoinDecision {
    if read.request_in_zone {
        return BaseJoinDecision::Joined;
    }
    let unchanged = read.current == read.recorded
        && read.base_parents.iter().eq(once(&read.zone_tip).chain(read.current.iter().map(|partner| &partner.tip)));
    if unchanged {
        return BaseJoinDecision::ReplayOntoZone { base: read.base.clone(), onto: read.zone_tip.clone() };
    }
    BaseJoinDecision::Remerge
}
