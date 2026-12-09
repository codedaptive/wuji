//! Drops every attempt of a request: one folder-drop-attempts op logs its intent, removes every attempt folder in
//! its step, then deletes every attempt branch (SPEC-folders WO-folders-8 "The teardown's order"). An attempt folder
//! whose branch is gone (an orphan) is OrphanAttempt, and one that cannot be reached is FolderUnreachable, before
//! anything is touched; for an orphan the next step is remake_orphans, which the caller runs first.
//! The request branch does not move; the attempts' trysnap refs stay until sweep_refs takes them when the request
//! closes.
//! No unit test: one call to drop_with, whose header names the tests of its decisions and the ZITs that cover it.

use gitio::Git;

use super::drop_with::drop_with;
use crate::make::FolderError;

/// Drops every attempt of `request` in `zone` and returns the attempt numbers dropped, in k order. `saved` is the
/// caller's answer per attempt, as (k, saved): for an attempt with a folder, snapshot's folder_saved_state(..).saved
/// with no file refused. Before anything is touched: the names must make a request branch (Plan), no attempt folder may
/// have lost its branch (OrphanAttempt naming them; next step: remake_orphans, which the caller runs), every attempt,
/// with a folder or not, must be saved (AttemptsUnsaved), and every attempt folder must be reachable
/// (FolderUnreachable naming it and why; one that cannot be reached is never taken as gone). No attempts and no
/// orphan folders: Ok(empty), nothing removed and no op logged, which is also what a repeat after a completed drop
/// finds. Then, when there is a branch to delete, the folder-drop-attempts op runs (drop_with's apply_drop); with
/// none there is no attempt folder either, and no op is logged. Its intent is logged, then its step removes each
/// attempt folder in k order: the lock file is deleted and git removes the folder without force, so git itself
/// refuses modified or untracked files (Git naming the folder, that lock file written back, the op logged as failed step-refused and no
/// ref moved; folders removed before the refused one stay removed). A try branch moved between the read and the op
/// is AttemptRefsLeft, naming the attempt folders removed; every attempt branch is kept. The caller holds the lock
/// and runs oplog::recover first; drop_attempts takes no lock itself.
pub fn drop_attempts(
    git: &Git,
    zone: &str,
    request: &str,
    saved: &[(u32, bool)],
    actor: &str,
) -> Result<Vec<u32>, FolderError> {
    drop_with(git, zone, request, saved, actor, false).map(|(dropped, _)| dropped)
}
