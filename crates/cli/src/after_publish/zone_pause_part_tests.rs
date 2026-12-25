// codechi:test rit
//! zone_pause_part: the next part for each pause outcome, compared as a POSIX shell prints it (fill_next_words with
//! shell_word_for for POSIX). Unit tests: pure.

use std::path::PathBuf;

use wuji_types::Oid;

use super::{zone_pause_part, ZonePauseOutcome};
use crate::report::shell_word_for;
use verbs::report::fill_next_words;

#[test]
fn zone_pause_part_by_outcome() {
    let commit = Oid::parse("3a7d1c9e5b2f8a4d6c0e9b1f7a3d5c8e2b4f6a90").unwrap();
    let folder = PathBuf::from("/work/zones/land");
    let rows = [
        (
            "land",
            ZonePauseOutcome::Found { folder: folder.clone(), commit: commit.clone() },
            "cd /work/zones/land, then ccwuji resolve --actor <name>",
        ),
        (
            "land",
            ZonePauseOutcome::Paused { folder: folder.clone(), commit },
            "cd /work/zones/land, then ccwuji resolve --actor <name>",
        ),
        (
            "land",
            ZonePauseOutcome::NoFolder,
            "ccwuji folder zone land <path> --actor <name>, then ccwuji after-publish --move land --actor <name>",
        ),
        (
            "land",
            ZonePauseOutcome::NotAtTip { folder },
            "ccwuji folder refresh /work/zones/land --actor <name>, then ccwuji after-publish --move land --actor <name>",
        ),
        (
            "land",
            ZonePauseOutcome::NotPaused { why: "read-only".to_string() },
            "fix why zone land was not paused, then ccwuji after-publish --move land --actor <name>",
        ),
        (
            "a b",
            ZonePauseOutcome::NoFolder,
            "ccwuji folder zone 'a b' <path> --actor <name>, then ccwuji after-publish --move 'a b' --actor <name>",
        ),
        (
            "land",
            ZonePauseOutcome::NotAtTip { folder: PathBuf::from("/work/a b") },
            "ccwuji folder refresh '/work/a b' --actor <name>, then ccwuji after-publish --move land --actor <name>",
        ),
    ];
    for (zone, pause, expected) in rows {
        let printed = fill_next_words(&zone_pause_part(zone, &pause), |word| shell_word_for(word, false));
        assert_eq!(printed, expected, "{zone} {pause:?}");
    }
}
