//! What a writer does after a refused take of the `oplog` lock: try again, or give up and report the refusal.
//! A bare type; decide_oplog_wait_tests exercises it.

/// The answer of decide_oplog_wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OplogWait {
    /// The lock is busy and the bound is not reached: wait a little and take it again.
    Retry,
    /// Report the refusal: the bound is reached, or the refusal is not one that waiting can clear.
    Refuse,
}
