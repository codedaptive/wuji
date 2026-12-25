// codechi:test rit
//! folder_error_text: folder_error_why_for's lines joined with "; " (NotSaved without folders' "next step",
//! ZoneFolder's two lines, NotAFolder worded for the own folder or a path in the way), and folders' Display for
//! DiskProbe, which folder_error_why gives no line.

use std::path::PathBuf;

use folders::FolderError;
use wuji_types::LockError;

use super::folder_error_text;

#[test]
fn folder_error_text_joins_the_why_lines_or_falls_back_to_display() {
    let not_a_folder =
        || FolderError::NotAFolder { path: PathBuf::from("/w/fix-1"), reason: "it has no worktree".to_string() };
    let rows = [
        (FolderError::NotSaved { path: PathBuf::from("/w/fix-1") }, false, "/w/fix-1 holds work that is not saved"),
        (
            FolderError::ZoneFolder { path: PathBuf::from("/w/zone-core"), zone: "core".to_string() },
            false,
            "/w/zone-core is the zone folder of zone core; nothing changed",
        ),
        (
            FolderError::DiskProbe { path: PathBuf::from("/wt"), reason: "the system gave no figure".to_string() },
            false,
            "cannot read free disk at /wt: the system gave no figure",
        ),
        (FolderError::Lock(LockError::BadName("x/y".into())), false, "the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran"),
        (not_a_folder(), true, "/w/fix-1 is not a Wuji folder: it has no worktree"),
        (not_a_folder(), false, "/w/fix-1 is in the way and is not a Wuji folder: it has no worktree"),
    ];
    for (error, own, expected) in rows {
        assert_eq!(folder_error_text(&error, own), expected, "{error:?} own {own}");
    }
}
