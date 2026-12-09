//! settle_receipts: the settle step every join merge runs, for a merge made outside join (land runs it after its own
//! merge_tree). No unit test: it only joins settle_in to gitio::Git; settle_in_tests cover the decisions and the
//! ZITs in tests/receipts cover it.

use crate::receipts::Receipts;
use crate::settle_in::settle_in;
use crate::settled::Settled;
use crate::JoinError;
use gitio::{Git, MergeTreeOutcome, Oid};

/// `outcome` (a merge whose ours is the commit `onto`, the onto side) with each conflicted path `receipts` matches
/// taken from `onto`'s tree, or removed where onto has none, and the paths so settled. All conflicts settled is
/// Clean; others left is Conflicted with those only. No matched path: the outcome unchanged and no git call. A
/// matched path onto cannot give (a folder there) settles nothing. Writes objects only.
pub fn settle_receipts(
    git: &Git,
    onto: &Oid,
    outcome: MergeTreeOutcome,
    receipts: &Receipts,
) -> Result<Settled<MergeTreeOutcome>, JoinError> {
    settle_in(git, onto, outcome, receipts)
}
