//! drop_attempts_set_aside: drops every attempt of a request: one folder-drop-attempts op logs its intent, sets every
//! attempt folder aside in its step, then deletes every attempt branch (SPEC-folders WO-folders-8 "The teardown's
//! order", "Set aside"). An attempt folder whose branch is gone (an orphan) is OrphanAttempt, and one that cannot be
//! reached is FolderUnreachable, before anything is touched; for an orphan the next step is remake_orphans, which the
//! caller runs first. The request branch does not move; the attempts' trysnap refs stay until sweep_refs takes them
//! when the request closes.
//! No unit test: one call to drop_with, whose header names the tests of its decisions and the ZITs that cover it.

use gitio::Git;

use super::drop_with::drop_with;
use crate::make::FolderError;
use crate::teardown::SetAside;

/// Drops every attempt of `request` in `zone` and returns the attempt numbers dropped, in k order, with the folders
/// set aside. `saved` is the caller's answer per attempt, as (k, saved): for an attempt with a folder, snapshot's
/// folder_saved_state(..).saved with no file refused. Before anything is touched: the names must make a request
/// branch (Plan), no attempt folder may have lost its branch (OrphanAttempt naming them; next step: remake_orphans,
/// which the caller runs), every attempt folder must be saved (AttemptsUnsaved; an attempt with no folder is no
/// refusal, the caller passes it saved, and its branch is deleted with its tip recorded in the op and its trysnap ref
/// left), and every attempt folder must be reachable (FolderUnreachable naming it and why; one that cannot be
/// reached is never taken as gone).
/// No attempts and no orphan folders: Ok(empty), nothing removed and no op logged, which is also what a repeat after
/// a completed drop finds. Then, when there is a branch to delete, the folder-drop-attempts op runs (drop_with's
/// apply_drop); with none there is no attempt folder either, and no op is logged. Its intent is logged, then its step
/// takes each attempt folder in k order: a folder with a changed, untracked or conflicted path is MoveRefused naming
/// it and those paths before it moves, its lock file as it was (the op logged as failed step-refused and no ref
/// moved; folders set aside before the refused one stay set aside); otherwise it is set aside (renamed to a sibling,
/// its entry removed), unless a nested repository or `modules` keeps it in place (removed by git's worktree remove
/// without force: its refusal is Git naming the folder). A try branch moved between the read and the op is
/// AttemptRefsLeft, naming the attempt folders removed; every attempt branch is kept. The caller deletes the
/// set-aside folders' files with finish_set_aside once it holds no lock, and sweep_set_aside deletes any it leaves.
/// The caller holds the lock and runs oplog::recover first; drop_attempts_set_aside takes no lock itself.
pub fn drop_attempts_set_aside(
    git: &Git,
    zone: &str,
    request: &str,
    saved: &[(u32, bool)],
    actor: &str,
) -> Result<(Vec<u32>, Vec<SetAside>), FolderError> {
    drop_with(git, zone, request, saved, actor)
}
