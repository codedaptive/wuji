// codechi:test zit
//! followed_folder_note: the note and next for a moved, refused, on-merge and unlisted zone folder.

use std::path::PathBuf;

use super::followed_folder_note;
use crate::zone_folder_move::{FolderRefusal, FollowedFolder, ZoneFolderOutcome};

/// The line and next a row expects; None when the folder needs no line.
type Expected = Option<(&'static str, Option<&'static str>)>;

#[test]
fn each_followed_folder_gives_its_note() {
    let folder = || PathBuf::from("/work/zones/cli");
    let rows: Vec<(&str, Result<FollowedFolder, String>, Expected)> = vec![
        ("moved", Ok(FollowedFolder::Brought(ZoneFolderOutcome::Moved { folder: folder() })), None),
        (
            "in the way",
            Ok(FollowedFolder::Brought(ZoneFolderOutcome::Refused {
                folder: folder(),
                why: FolderRefusal::InTheWay(vec![PathBuf::from("src/a.rs")]),
            })),
            Some((
                "zone folder /work/zones/cli not moved: local changes are in the way at src/a.rs",
                Some(
                    "move each path listed as in the way out of its zone folder, or put it back to that folder's \
                     index copy, and leave the index as it is; then ccwuji folder refresh /work/zones/cli --actor \
                     <name>",
                ),
            )),
        ),
        (
            "on merge",
            Ok(FollowedFolder::OnMerge(folder())),
            Some((
                "left /work/zones/cli: on a partner merge for a run; ccwuji folder refresh brings it to the tip",
                None,
            )),
        ),
        (
            "no worktree list",
            Err("git could not list the repository's worktrees".to_string()),
            Some((
                "zone folder of zone cli not moved: git could not list the repository's worktrees",
                Some("once git answers again, run ccwuji folder refresh --actor <name> in zone cli's folder"),
            )),
        ),
    ];
    for (name, followed, expected) in rows {
        let expected = expected.map(|(line, next)| (line.to_string(), next.map(ToString::to_string)));
        assert_eq!(followed_folder_note("cli", &followed), expected, "row {name}");
    }
}
