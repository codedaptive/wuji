// codechi:test zit
//! zone_folder_not_moved: the not-moved line and next for each zone folder outcome; the next carries the folder as a
//! fill-in word, the line prints it raw and is compared raw. Each next is compared as a POSIX shell prints it
//! (fill_next_words with shell_word_for for POSIX), so the rows hold on every platform.

use std::path::PathBuf;

use super::zone_folder_not_moved;
use crate::report::{fill_next_words, shell_word_for};
use crate::zone_folder_move::{FolderRefusal, ZoneFolderOutcome};

/// The line and next a row expects; None when the folder needs no line.
type Expected = Option<(&'static str, &'static str)>;

#[test]
fn each_outcome_gives_its_not_moved_line_and_next() {
    let folder = || PathBuf::from("/work/zones/cli");
    let refused = |why: FolderRefusal| ZoneFolderOutcome::Refused { folder: folder(), why };
    let rows: Vec<(&str, ZoneFolderOutcome, Expected)> = vec![
        ("no folder", ZoneFolderOutcome::NoFolder, None),
        ("at tip", ZoneFolderOutcome::AtTip { folder: folder() }, None),
        ("moved", ZoneFolderOutcome::Moved { folder: folder() }, None),
        (
            "in the way",
            refused(FolderRefusal::InTheWay(vec![PathBuf::from("src/a.rs"), PathBuf::from("b.rs")])),
            Some((
                "zone folder /work/zones/cli not moved: local changes are in the way at src/a.rs, b.rs",
                "move each path listed as in the way out of its zone folder, or put it back to that folder's index \
                 copy, and leave the index as it is; then ccwuji folder refresh /work/zones/cli --actor <name>",
            )),
        ),
        (
            "unmerged",
            refused(FolderRefusal::Unmerged(vec![PathBuf::from("c.rs"), PathBuf::from("d/e.rs")])),
            Some((
                "zone folder /work/zones/cli not moved: its index has unmerged entries at c.rs, d/e.rs",
                "finish or undo the merge in each zone folder whose index has unmerged entries, leaving no unmerged \
                 entry; then ccwuji folder refresh /work/zones/cli --actor <name>",
            )),
        ),
        (
            "no zone commit",
            refused(FolderRefusal::NoZoneCommit),
            Some((
                "zone folder /work/zones/cli not moved: its index matches no commit zone cli has held",
                "take the staged changes out of each zone folder whose index matches no zone commit, without \
                 resetting its index to HEAD alone; then ccwuji folder refresh /work/zones/cli --actor <name>",
            )),
        ),
        (
            "failed",
            ZoneFolderOutcome::Failed { folder: folder(), why: "git could not find its git dir".to_string() },
            Some((
                "zone folder /work/zones/cli not moved: git could not find its git dir",
                "clear what stopped git in each zone folder that failed; then ccwuji folder refresh /work/zones/cli \
                 --actor <name>",
            )),
        ),
        (
            "failed, a folder with a space",
            ZoneFolderOutcome::Failed {
                folder: PathBuf::from("/work/zones/my cli"),
                why: "git could not find its git dir".to_string(),
            },
            Some((
                "zone folder /work/zones/my cli not moved: git could not find its git dir",
                "clear what stopped git in each zone folder that failed; then ccwuji folder refresh \
                 '/work/zones/my cli' --actor <name>",
            )),
        ),
    ];
    for (name, outcome, expected) in rows {
        let expected = expected.map(|(line, next)| (line.to_string(), next.to_string()));
        let printed = zone_folder_not_moved("cli", &outcome)
            .map(|(line, next)| (line, fill_next_words(&next, |word| shell_word_for(word, false))));
        assert_eq!(printed, expected, "row {name}");
    }
}
