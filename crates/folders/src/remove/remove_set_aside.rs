//! remove_set_aside: removes a request folder whose work has joined, present or gone (SPEC-folders WO-folders-5
//! "Joined", WO-folders-8 "Set aside"): its worktree, its branch and its snapshot ref by one journalled folder-remove
//! op (delete_folder_refs), a present folder set aside in the op's step. No unit test: one call to remove_folder,
//! whose header names the unit tests of its decisions. The op's intent is written before its step sets the worktree
//! aside, so a kill during the step leaves the intent open; oplog::recover closes it failed, nothing moved, and the
//! repeat finds the folder gone (removed as gone) or its entry removed (NotAFolder: git lists no worktree there), and
//! the joined branch goes in the next sweep (sweep_refs). tests/folders/removal.rs covers, in a throwaway repository:
//! a joined, saved request folder is removed with its branch and snapshot ref deleted by one folder-remove op, and a
//! repeat after the branch was made again at the same tip deletes it again; a folder deleted by hand is removed as
//! gone in one op; a parent refusing reading (mode 000) and a gone folder whose record names another volume are
//! FolderUnreachable, with nothing changed; unsaved work and a capped file are NotRemovedUnsaved; a gone folder whose
//! snapshot's tree differs from its branch tip's is NotRemovedUnsaved before the join check, with nothing changed
//! (remove_gone_folder_with_differing_snapshot_refuses_before_join_check); a branch not joined
//! is NotJoined; a detached HEAD, an unborn branch, a wrong branch and a worktree with no record each refuse with
//! NotAFolder; a zone folder is ZoneFolder; a missing zone branch is ZoneBranchMissing; an untracked file in the
//! folder is MoveRefused naming it, with the lock file kept; a snapshot ref moved during the op, or a repeat with the
//! branch moved, is RemovedRefsLeft; a git error in the op's ref transaction comes back as Oplog(Git), since
//! apply_teardown_set_aside wraps every op log error but the step's own as Oplog. tests/folders/attempts_remove.rs
//! covers the AttemptsRemain cases attempts_refusal's header names, and an attempt folder being AttemptFolder, with
//! nothing changed. tests/folders/set_aside.rs and removal_receipts.rs cover the folder set aside (set_aside.rs also
//! covers a git error in the step passing through as Git) and the receipts matcher.

use std::path::{Path, PathBuf};

use gitio::Git;

use super::remove_folder::remove_folder;
use super::Removed;
use crate::make::FolderError;
use crate::teardown::SetAside;

/// Removes the request folder at `folder`. First its presence: no non-bare worktree git lists there is NotAFolder;
/// folder_presence's refusals pass through, a NotAFolder naming `folder`; Unreachable is FolderUnreachable naming
/// `folder` and why, with nothing changed. Present: `saved` is the caller's saved flag for it (cli reads it as whether
/// the folder's tree, as snapshot builds it, equals its branch tip's tree; ADR 0070); false, or any file in `refused`
/// (those the snapshot size cap of `cap` bytes refused), is NotRemovedUnsaved before any other git run. Gone: no saved
/// check, since no files remain; HEAD, tip and record come from git's entry and its admin folder (folder_state).
/// Then, for both: a HEAD with no branch or no commit, a worktree with no folder record, a request record with no
/// request, or HEAD on another branch than the record's request branch is NotAFolder; an attempt folder is
/// AttemptFolder; a gone request folder whose snapshot ref's tree differs from its branch tip's is NotRemovedUnsaved
/// (no files named, no cap), with nothing changed, before the join check below, and a git error in that compare
/// passes through as Git; a zone folder is ZoneFolder; a missing zone branch is ZoneBranchMissing. A branch not contained in
/// its zone branch is joined all the same when git's merge of its tip into the zone tip (from the base its own commits
/// start at) leaves every conflicted path a receipt path by `receipts` and the merged tree equal to the zone tip's at
/// every other path; otherwise NotJoined, with nothing changed. A request whose attempt branches or attempt folders
/// remain is AttemptsRemain (attempts_refusal), with nothing changed; the next step is keep_set_aside or
/// drop_attempts_set_aside. Then delete_folder_refs runs one folder-remove op in the teardown's order: its intent, then
/// its step: a present folder with a changed, untracked or conflicted path is MoveRefused naming the folder and those
/// paths before anything moves, its lock file as it was; otherwise the folder is set aside (renamed to a sibling, its
/// entry removed), unless a nested repository or `modules` keeps it in place (removed by git's worktree remove
/// without force: its refusal is Git, the lock file written back, nothing removed); then the branch and snapshot ref
/// deleted. Answers Removed::Present or Removed::Gone with the evidence, and the folders set aside: the caller deletes
/// their files with finish_set_aside once it holds no lock, and sweep_set_aside deletes any it leaves. The caller
/// holds the lock and runs oplog::recover first.
pub fn remove_set_aside(
    git: &Git,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    receipts: &dyn Fn(&Path) -> bool,
    actor: &str,
) -> Result<(Removed, Vec<SetAside>), FolderError> {
    remove_folder(git, folder, saved, refused, cap, receipts, actor)
}
