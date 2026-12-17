// codechi:test zit
//! moot_kind_word: each kind's word as the spec writes it.

use super::{moot_kind_word, MootKind};

#[test]
fn each_kind_has_the_spec_word() {
    let rows = [
        (MootKind::Conflict, "conflict"),
        (MootKind::Pause, "pause"),
        (MootKind::Resolved, "resolved"),
        (MootKind::Collision, "collision"),
        (MootKind::Recovery, "recovery"),
        (MootKind::Undo, "undo"),
        (MootKind::Refusal, "refusal"),
    ];
    for (kind, word) in rows {
        assert_eq!(moot_kind_word(kind), word, "{kind:?}");
    }
}
