//! SquashPartError from a SquashError, so `?` carries the squash readers' refusals as the squash's own. A plain
//! wrap with no decision of its own, so no unit test; no tests/squash_part_zit case takes the error path through it.

use crate::squash::{HookedCommitSquashError, SquashError};
use crate::squash_part::SquashPartError;

impl From<SquashError> for SquashPartError {
    /// The refusal unchanged, as Squash(HookedCommitSquashError::Squash).
    fn from(error: SquashError) -> Self {
        SquashPartError::Squash(HookedCommitSquashError::Squash(error))
    }
}
