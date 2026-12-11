//! moot_kind_word: the word a record and its tags give an event (SPEC-cli 01, "The MOOT-aware mode").

use super::MootKind;

/// The spec's word for `kind`: the record's `kinds` member and its `ccwuji-<word>` tag.
pub fn moot_kind_word(kind: MootKind) -> &'static str {
    match kind {
        MootKind::Conflict => "conflict",
        MootKind::Pause => "pause",
        MootKind::Resolved => "resolved",
        MootKind::Collision => "collision",
        MootKind::Recovery => "recovery",
        MootKind::Undo => "undo",
        MootKind::Refusal => "refusal",
    }
}
