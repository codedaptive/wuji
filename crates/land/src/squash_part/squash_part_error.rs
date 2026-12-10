//! SquashPartError: why a squash of part of a zone stopped. A declaration only; squash_part_error_display_tests
//! exercises the OpFailed and OpRepeated texts, squash_part_error_source_tests its source,
//! squash_part_error_from_read_tests the mapping of after_publish's reads.

use crate::landing::LandingStateError;
use crate::squash::HookedCommitSquashError;
use join::JoinError;
use oplog::OpRecord;

/// A squash_part_with_commit_hooks_settling failure. Debug only: HookedCommitSquashError and LandingStateError are
/// neither Clone nor Eq.
#[derive(Debug)]
pub enum SquashPartError {
    /// Every refusal the squash itself makes, and every git or op-log failure of the reads around it.
    Squash(HookedCommitSquashError),
    /// The landing state could not be read.
    State(LandingStateError),
    /// Replaying a zone commit failed before it could answer clean or conflicted.
    Join(JoinError),
    /// The `land-squash-part` op found a ref not at its expected value, so nothing moved; its `failed` record.
    OpFailed(OpRecord),
    /// The log already held a done op with this attempt's key, so nothing moved; that done record.
    OpRepeated(OpRecord),
}
