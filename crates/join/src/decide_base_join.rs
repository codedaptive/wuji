use crate::base_join_decision::BaseJoinDecision;
use crate::base_join_read::BaseJoinRead;
use crate::partner::Partner;
use std::iter::once;

pub(crate) fn decide_base_join(read: &BaseJoinRead) -> BaseJoinDecision {
    if read.request_in_zone {
        return BaseJoinDecision::Joined;
    }
    let unchanged = same_partners(&read.recorded, &read.current)
        && read.base_parents.iter().eq(once(&read.zone_tip).chain(read.recorded.iter().map(|partner| &partner.tip)));
    if unchanged {
        return BaseJoinDecision::ReplayOntoZone { base: read.base.clone(), onto: read.zone_tip.clone() };
    }
    BaseJoinDecision::Remerge
}

fn same_partners(recorded: &[Partner], current: &[Partner]) -> bool {
    let count = |partners: &[Partner], wanted: &Partner| partners.iter().filter(|partner| *partner == wanted).count();
    recorded.len() == current.len()
        && recorded.iter().all(|partner| count(recorded, partner) == count(current, partner))
}
