//! When a verb reads the integration branch's tip, which decides how integration_tip answers a missing branch.
//! A bare type: integration_tip_answer_tests exercises both variants.

/// Where in its run a verb reads refs/heads/<integration>.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipRead {
    /// The verb has written nothing and moved no ref yet, so a missing integration branch is refused
    /// (ref_missing_refusal, exit 3).
    BeforeWrite,
    /// The verb's land or publish call has already moved refs, so a missing integration branch is a failure (exit 5):
    /// "nothing was written" would be false.
    AfterWrite,
}
