//! SquashPartError from a HookedCommitSquashError, so `?` carries squash_commit's and record_squash's refusals.
//! A plain wrap in Squash with no decision of its own, so no unit test; no tests/squash_part_zit case takes the
//! error path through it.

use crate::squash::HookedCommitSquashError;
use crate::squash_part::SquashPartError;

impl From<HookedCommitSquashError> for SquashPartError {
    /// The refusal unchanged, as Squash.
    fn from(error: HookedCommitSquashError) -> Self {
        SquashPartError::Squash(error)
    }
}
