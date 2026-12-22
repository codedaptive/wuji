// codechi:test zit
//! HeldFolder::reason: the snapshot-differs text gives SnapshotHoldsWork; any other text, empty included, gives
//! Unreadable carrying that text.

use std::path::PathBuf;

use super::{HeldFolder, HeldReason};

#[test]
fn reason_reads_the_kind_from_why() {
    let rows = [
        ("its last snapshot holds work its branch lacks", HeldReason::SnapshotHoldsWork),
        (
            "git read-tree abc: fatal: failed to unpack tree object abc",
            HeldReason::Unreadable("git read-tree abc: fatal: failed to unpack tree object abc".to_string()),
        ),
        ("", HeldReason::Unreadable(String::new())),
    ];
    for (why, want) in rows {
        let held = HeldFolder {
            path: PathBuf::from("/tmp/gone"),
            why: why.to_string(),
        };
        assert_eq!(held.reason(), want, "why {why:?}");
    }
}
