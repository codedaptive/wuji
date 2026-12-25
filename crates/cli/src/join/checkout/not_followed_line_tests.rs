// codechi:test zut
use std::path::PathBuf;

use verbs::zone_folder_move::{FolderRefusal, ZoneFolderOutcome};

use super::not_followed_line;

#[test]
fn a_checkout_that_did_not_follow_its_branch_is_named_with_why() {
    let folder = || PathBuf::from("/w/p");
    let refused = |why| ZoneFolderOutcome::Refused { folder: folder(), why };
    let rows = [
        (ZoneFolderOutcome::Moved { folder: folder() }, None),
        (ZoneFolderOutcome::AtTip { folder: folder() }, None),
        (
            refused(FolderRefusal::InTheWay(vec!["a/x".into(), "a/y".into()])),
            Some("checkout /w/p not moved: local changes are in the way at a/x, a/y"),
        ),
        (
            refused(FolderRefusal::Unmerged(vec!["a/x".into()])),
            Some("checkout /w/p not moved: its index has unmerged entries at a/x"),
        ),
        (
            refused(FolderRefusal::NoZoneCommit),
            Some("checkout /w/p not moved: its index is not at the tip work-p moved from"),
        ),
        (
            ZoneFolderOutcome::Failed { folder: folder(), why: "git could not read its index".into() },
            Some("checkout /w/p not moved: git could not read its index"),
        ),
    ];
    for (outcome, expected) in rows {
        assert_eq!(not_followed_line("work-p", &outcome).as_deref(), expected, "{outcome:?}");
    }
}
