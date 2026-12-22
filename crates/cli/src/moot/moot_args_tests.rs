// codechi:test zit
//! moot_args: query write_journal with the record as content and one tag per kind after ccwuji.

use super::{moot_args, MootKind};

#[test]
fn record_and_tags_in_order() {
    let rows: [(&[MootKind], &str); 3] = [
        (&[MootKind::Conflict], "ccwuji,ccwuji-conflict"),
        (&[MootKind::Recovery, MootKind::Refusal], "ccwuji,ccwuji-recovery,ccwuji-refusal"),
        (
            &[MootKind::Pause, MootKind::Resolved, MootKind::Collision, MootKind::Undo],
            "ccwuji,ccwuji-pause,ccwuji-resolved,ccwuji-collision,ccwuji-undo",
        ),
    ];
    for (kinds, tags) in rows {
        assert_eq!(
            moot_args("{\"a\":1}", kinds),
            ["query", "write_journal", "--", "--content", "{\"a\":1}", "--tags", tags],
            "{kinds:?}"
        );
    }
}
