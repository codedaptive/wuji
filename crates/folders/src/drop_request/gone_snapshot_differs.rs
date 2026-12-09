//! gone_snapshot_differs: whether a gone folder's snapshot has a tree other than its branch tip's, by comparing the
//! two commits' trees (SPEC-folders WO-folders-5 "Drop").
//! No unit test: it runs git; tests/folders/drop.rs covers it: a gone folder whose snapshot's tree differs (joined
//! and unjoined) and one whose tree equals the tip's.

use gitio::{Git, Oid};

use crate::make::FolderError;

/// True when the folder is `gone`, has a snapshot ref at `snap`, and that commit's tree differs from the tree of
/// `tip`. False, with no git run, for a present folder or one with no snapshot ref. Git::commit_info refuses a commit
/// whose author, committer or message is not UTF-8, so such a snapshot or tip is that Git error, as FolderError::Git.
pub(crate) fn gone_snapshot_differs(git: &Git, gone: bool, snap: Option<&Oid>, tip: &Oid) -> Result<bool, FolderError> {
    let Some(snap) = snap.filter(|_| gone) else {
        return Ok(false);
    };
    Ok(git.commit_info(snap).map_err(FolderError::Git)?.tree != git.commit_info(tip).map_err(FolderError::Git)?.tree)
}
