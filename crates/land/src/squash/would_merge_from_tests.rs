// codechi:test zut
use super::{would_merge_from, WouldMerge};
use std::path::PathBuf;
use wuji_types::{MergeTreeOutcome, Oid};
fn tree() -> Oid {
    Oid::parse("4444444444444444444444444444444444444444").unwrap()
}

#[test]
fn would_merge_from_answers_clean_and_conflicted() {
    let rows = [
        (MergeTreeOutcome::Clean(tree()), WouldMerge::Yes),
        (
            MergeTreeOutcome::Conflicted {
                tree: tree(),
                files: vec![PathBuf::from("src/b.rs"), PathBuf::from("a.txt")],
            },
            WouldMerge::No { files: vec![PathBuf::from("src/b.rs"), PathBuf::from("a.txt")] },
        ),
    ];
    for (outcome, expected) in rows {
        assert_eq!(would_merge_from(outcome), expected);
    }
}
