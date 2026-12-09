//! Removes a request folder whose work has joined, present or gone (SPEC-folders WO-folders-5, WO-folders-8): its
//! worktree, its branch and its snapshot ref by one journalled folder-remove op (delete_folder_refs). No unit test:
//! one call to remove_folder, whose header names the unit tests of its decisions. The op's intent is written before
//! its step removes the worktree, so a kill during the step leaves the intent open; oplog::recover closes it failed,
//! nothing moved, and the repeat finds the folder gone (removed as gone) or its entry removed (NotAFolder: git lists
//! no worktree there), and the joined branch goes in the next sweep (sweep_refs). tests/folders/removal.rs covers, in
//! a throwaway repository: a joined, saved request folder is removed with its branch and snapshot ref deleted by one folder-remove op, and a repeat after the branch
//! was made again at the same tip deletes it again; a folder deleted by hand is removed as gone in one op; a parent
//! refusing reading (mode 000) and a gone folder whose record names another volume are FolderUnreachable, with
//! nothing changed; unsaved work and a capped file are NotRemovedUnsaved; a branch not joined is NotJoined; a detached
//! HEAD, an unborn branch, a wrong branch and a worktree with no record each refuse with NotAFolder; a zone folder is
//! ZoneFolder; a missing zone branch is ZoneBranchMissing; an untracked file in the folder is git's refusal, with
//! the lock file kept; a snapshot ref moved during the op, or a repeat with the branch moved, is RemovedRefsLeft; a
//! git error in the step passes through as Git, and one in the op's ref transaction comes back as Oplog(Git), since
//! apply_teardown_set_aside wraps every op log error but the step's own as Oplog. tests/folders/attempts_remove.rs
//! covers the AttemptsRemain cases attempts_refusal's header names, and an attempt folder being AttemptFolder, with nothing
//! changed.

use std::path::{Path, PathBuf};

use gitio::Git;

use super::remove_folder::remove_folder;
use super::Removed;
use crate::make::FolderError;

/// Removes the request folder at `folder`. First its presence: no non-bare worktree git lists there is NotAFolder;
/// folder_presence's refusals pass through, a NotAFolder naming `folder`; Unreachable is FolderUnreachable naming
/// `folder` and why, with nothing changed. Present: `saved` is the caller's saved flag for it (cli reads it as whether
/// the folder's tree, as snapshot builds it, equals its branch tip's tree; ADR 0070); false, or any file in `refused`
/// (those the snapshot size cap of `cap` bytes refused), is NotRemovedUnsaved before any other git run. Gone: no saved
/// check, since no files remain; HEAD, tip and record come from git's entry and its admin folder (folder_state).
/// Then, for both: a HEAD with no branch or no commit, a worktree with no folder record, a request record with no request, or
/// HEAD on another branch than the record's request branch is NotAFolder; an attempt folder is AttemptFolder; a zone
/// folder is ZoneFolder; a missing zone branch is ZoneBranchMissing; a branch not contained in its zone branch is
/// NotJoined; a request whose attempt branches or attempt folders remain is AttemptsRemain (attempts_refusal), with
/// nothing changed; the next step is keep or drop_attempts. Then delete_folder_refs runs one folder-remove op in the
/// teardown's order: its intent, the lock file off, git's worktree remove without force (git refuses modified or
/// untracked files: Git, the lock file written back, nothing removed), the branch and snapshot ref deleted. Answers
/// Removed::Present or Removed::Gone with the evidence. The caller holds the lock and runs oplog::recover first.
pub fn remove(
    git: &Git,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    actor: &str,
) -> Result<Removed, FolderError> {
    remove_folder(git, folder, saved, refused, cap, None, false, actor).map(|(removed, _)| removed)
}
