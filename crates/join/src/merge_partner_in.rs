use wuji_api::{GitObjects, GitHistory};
use crate::receipts::Receipts;
use crate::settle_in::settle_in;
use crate::settled::Settled;
use crate::JoinError;
use wuji_types::{MergeTreeOutcome, Oid};

pub(crate) fn merge_partner_in<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    zone_tip: &Oid,
    running: &Oid,
    partner: &Oid,
    receipts: &Receipts,
) -> Result<Settled<MergeTreeOutcome>, JoinError> {
    settle_in(git, zone_tip, git.merge_tree(zone_tip, None, running, partner)?, receipts)
}
