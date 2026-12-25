use wuji_api::GitObjects;
use crate::settle_in::settle_in;
use wuji_types::{JoinError, MergeTreeOutcome, Oid, Receipts, Settled};

pub fn settle_receipts<G: ?Sized + GitObjects>(
    git: &G,
    onto: &Oid,
    outcome: MergeTreeOutcome,
    receipts: &Receipts,
) -> Result<Settled<MergeTreeOutcome>, JoinError> {
    settle_in(git, onto, outcome, receipts)
}
