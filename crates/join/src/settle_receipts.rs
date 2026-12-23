use wuji_api::GitObjects;
use crate::receipts::Receipts;
use crate::settle_in::settle_in;
use crate::settled::Settled;
use crate::JoinError;
use wuji_types::{MergeTreeOutcome, Oid};

pub fn settle_receipts<G: ?Sized + GitObjects>(
    git: &G,
    onto: &Oid,
    outcome: MergeTreeOutcome,
    receipts: &Receipts,
) -> Result<Settled<MergeTreeOutcome>, JoinError> {
    settle_in(git, onto, outcome, receipts)
}
