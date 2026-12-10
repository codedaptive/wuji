//! land_batch_with: a plain landing's steps, land_batch_with_target with the landing's own target. It takes no lock:
//! the caller holds `land` and has run recover.
//! No unit test: it runs git through land_batch_with_target. Covered through land_batch_checked_settling by the
//! landing_zit tests in landing.rs, batch.rs, backing_out.rs, hooks.rs, kills.rs, evidence.rs and receipts.rs
//! (landing_settles_receipts_to_integration), and commit_files_zit's committing.rs.

use crate::landing::{land_batch_with_target, BatchLandAnswer, LandError, LandingTarget};
use crate::squash::{LandRefs, Squash};
use gitio::{Git, Oid};
use join::{Receipts, Settled};
use std::ops::ControlFlow;

/// land_batch_with_target, where a new landing lands at its target with no resolution: the squash for a
/// fast-forward, else the merge commit named after the zone. A conflicted target answers Conflicted with its files
/// and writes no state and no op, so the batch is untouched.
pub(crate) fn land_batch_with<R>(
    git: &Git,
    refs: &LandRefs,
    squash: &Squash,
    actor: &str,
    receipts: &Receipts,
    gate: impl Fn(&Oid) -> Result<ControlFlow<R>, LandError>,
) -> Result<Result<Settled<BatchLandAnswer>, R>, LandError> {
    let target = |_: &Oid, _: &str, target| {
        Ok(match target {
            LandingTarget::Commit(commit) => ControlFlow::Continue((commit, None)),
            LandingTarget::Conflicted { files, .. } => ControlFlow::Break(BatchLandAnswer::Conflicted { files }),
        })
    };
    land_batch_with_target(git, refs, squash, actor, receipts, gate, target)
}
