//! decide_order: the order a squash of part of a zone puts the zone in. decide_order_tests covers it.

use crate::squash_part::ZoneOrder;

/// `kept` is the length of the leading run of taken commits. When no commit left out lies below a taken one (the
/// last taken is inside that run, or none is taken), nothing is replayed. Otherwise the commits after the run are
/// replayed: the taken ones, then the ones left out, each group in zone order.
pub(crate) fn decide_order(taken: &[bool]) -> ZoneOrder {
    let kept = taken.iter().take_while(|t| **t).count();
    let last_taken = taken.iter().rposition(|t| *t);
    let replay = match last_taken {
        Some(last) if last >= kept => {
            let group = |want: bool| (kept..taken.len()).filter(move |i| taken[*i] == want);
            group(true).chain(group(false)).collect()
        }
        _ => vec![],
    };
    ZoneOrder { kept, replay, last_taken }
}
