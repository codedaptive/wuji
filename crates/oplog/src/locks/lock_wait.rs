//! What a taker does after a refused take of a lock: try again, or give up and report the refusal.
//! A bare type; decide_lock_wait_tests exercises it.

/// The answer of decide_lock_wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LockWait {
    /// The lock is busy and its bound is not reached: wait a little and take it again.
    Retry,
    /// Report the refusal: the bound is reached, the lock is one that is not waited for, or the refusal is not one
    /// that waiting can clear.
    Refuse,
}
