use crate::squash::NewSquash;
use wuji_types::SquashAnswer;

/// One squash's step before any ref moves.
#[derive(Debug)]
pub(crate) enum SquashStep {
    /// Nothing, Conflicted or Same: nothing to write.
    Answered(SquashAnswer),
    /// A hooked commit to put on the squash ref.
    New(NewSquash),
}
