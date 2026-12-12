//! One observation of a pid, used by decide_lock_staleness_tests.

/// A process that can still run may have a known kernel start time. On doubt use Alive(None).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PidState {
    Dead,
    Zombie,
    Alive(Option<u64>),
}
