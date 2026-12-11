//! MootKind: an event the MOOT-aware mode logs (SPEC-cli 01, "The MOOT-aware mode").
//! A bare type; moot_kind_word_tests and moot_kinds_tests exercise it.

/// The events in the spec's order, which is the order a record lists them in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MootKind {
    Conflict,
    Pause,
    Resolved,
    Collision,
    Recovery,
    Undo,
    Refusal,
}
