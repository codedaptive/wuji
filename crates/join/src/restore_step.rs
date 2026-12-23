use wuji_types::Oid;

/// The one step a restore takes, chosen by decide_restore and restore_state_step (restore_state_step never chooses
/// Stale).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RestoreStep {
    /// Write the recorded state as wuji-join.json.
    Write,
    /// wuji-join.json already holds the recorded state: a repeat, nothing to write.
    AlreadyRestored,
    /// The request ref is not at the recorded state's request tip (`actual` is None when the ref is gone).
    Stale { expected: Oid, actual: Option<Oid> },
    /// wuji-join.json holds a different paused join, which a restore never overwrites.
    StatePresent,
}
