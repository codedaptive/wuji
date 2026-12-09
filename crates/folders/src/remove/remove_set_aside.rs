//! remove_set_aside: remove, setting a present folder aside, with receipt paths excluded from the joined decision
//! (SPEC-folders WO-folders-5 "Joined", WO-folders-8 "Set aside").
//! No unit test: one call to remove_folder, whose header names its tests. tests/folders/set_aside.rs and
//! removal_receipts.rs cover it in a throwaway repository.

use std::path::{Path, PathBuf};

use gitio::Git;

use super::remove_folder::remove_folder;
use super::Removed;
use crate::make::FolderError;
use crate::teardown::SetAside;

/// remove's contract, with two differences. A branch not contained in its zone branch is joined all the same when
/// git's merge of its tip into the zone tip (from the base its own commits start at) leaves every conflicted path a
/// receipt path by `receipts` and the merged tree equal to the zone tip's at every other path; otherwise NotJoined, as
/// remove, with nothing changed. And a present folder is set aside in the op's step (renamed to a sibling, its entry
/// removed) rather than deleted under the lock, unless git's refusals or a nested repository keep it in place. Answers
/// with the folders set aside: the caller deletes their files with finish_set_aside once it holds no lock, and
/// sweep_set_aside deletes any it leaves.
pub fn remove_set_aside(
    git: &Git,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    receipts: &dyn Fn(&Path) -> bool,
    actor: &str,
) -> Result<(Removed, Vec<SetAside>), FolderError> {
    remove_folder(git, folder, saved, refused, cap, Some(receipts), true, actor)
}
