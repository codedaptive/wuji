//! SquashStep: what squash_commit came to, an answer with nothing to write or a commit to put on the squash ref. A
//! declaration only, with no behaviour to test; squash_with_commit_hooks_settling matches it, covered in a throwaway
//! repository by tests/squash_zit/squash_cases.rs, message_cases.rs, commit_hook_cases.rs and resquash.rs.

use crate::squash::{NewSquash, SquashAnswer};

/// One squash's step before any ref moves.
#[derive(Debug)]
pub(crate) enum SquashStep {
    /// Nothing, Conflicted or Same: nothing to write.
    Answered(SquashAnswer),
    /// A hooked commit to put on the squash ref.
    New(NewSquash),
}
