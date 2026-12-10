//! zone_pause_part: the next part for each pause outcome. Unit tests: pure.

use std::path::PathBuf;

use gitio::Oid;

use super::{zone_pause_part, ZonePauseOutcome};

#[test]
fn zone_pause_part_by_outcome() {
    let commit = Oid::parse("3a7d1c9e5b2f8a4d6c0e9b1f7a3d5c8e2b4f6a90").unwrap();
    let folder = PathBuf::from("/work/zones/land");
    let rows = [
        (ZonePauseOutcome::Found { folder: folder.clone(), commit: commit.clone() }, "ccwuji resolve --actor <name> in /work/zones/land"),
        (ZonePauseOutcome::Paused { folder: folder.clone(), commit }, "ccwuji resolve --actor <name> in /work/zones/land"),
        (ZonePauseOutcome::NoFolder, "ccwuji folder zone land <path> --actor <name>, then ccwuji after-publish --move land --actor <name>"),
        (
            ZonePauseOutcome::NotAtTip { folder },
            "ccwuji folder refresh /work/zones/land --actor <name>, then ccwuji after-publish --move land --actor <name>",
        ),
        (
            ZonePauseOutcome::NotPaused { why: "read-only".to_string() },
            "fix why zone land was not paused, then ccwuji after-publish --move land --actor <name>",
        ),
    ];
    for (pause, expected) in rows {
        assert_eq!(zone_pause_part("land", &pause), expected, "{pause:?}");
    }
}
