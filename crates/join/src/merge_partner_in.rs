use wuji_api::{GitObjects, GitHistory};
use crate::settle_in::settle_in;
use wuji_types::{JoinError, MergeTreeOutcome, Oid, Receipts, Settled};

pub(crate) fn merge_partner_in<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    zone_tip: &Oid,
    running: &Oid,
    partner: &Oid,
    receipts: &Receipts,
) -> Result<Settled<MergeTreeOutcome>, JoinError> {
    settle_in(git, zone_tip, git.merge_tree(zone_tip, None, running, partner)?, receipts)
}
