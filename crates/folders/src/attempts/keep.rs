//! Keeps one attempt: one folder-keep op logs its intent, removes every attempt folder in its step, then moves the
//! request branch to the kept attempt's tip and deletes every attempt branch (SPEC-folders WO-folders-8 "The
//! teardown's order"). Before anything is touched, attempt k's folder with its branch gone is AttemptMissing, any
//! other attempt folder whose branch is gone (an orphan) is OrphanAttempt (next step: remake_orphans, which the
//! caller runs first), and an attempt folder that cannot be reached is FolderUnreachable.
//! No unit test: one call to keep_with, whose header names the tests of its decisions and the ZITs that cover it.

use gitio::{Git, Oid};

use super::keep_with::keep_with;
use crate::make::FolderError;

/// Keeps attempt `k` of `request` in `zone` and returns (the request branch's tip before, the kept tip), so the caller
/// can move the request folder with move_folder(old, new). `saved` is the caller's answer per attempt to be dropped, as
/// (k, saved): for an attempt with a folder, snapshot's folder_saved_state(..).saved with no file refused. Before
/// anything is touched: the request branch must exist (RequestBranchMissing), attempt k must exist (AttemptMissing,
/// which is also the answer for an orphan k, as it has no branch), no attempt folder may have lost its branch
/// (OrphanAttempt naming them; next step: remake_orphans, which the caller runs), every other attempt, with a folder or
/// not, must be saved (AttemptsUnsaved), the kept tip must descend from the request tip (RequestMovedOn), and every
/// attempt folder must be reachable (FolderUnreachable naming it and why; one that cannot be reached is never taken
/// as gone). Then the folder-keep op runs (keep_with's apply_keep). Its intent is logged, then its step removes each
/// attempt folder, the kept attempt's last: the lock file is deleted and git removes the folder without force, so git itself
/// refuses modified or untracked files (Git naming the folder, that lock file written back, the op logged as failed
/// step-refused and no ref moved; folders removed before the refused one stay removed). A try branch or the request
/// branch moved between the read and the op is AttemptRefsLeft, naming the attempt folders removed; every branch is
/// kept. The caller holds the lock and runs oplog::recover first; keep takes no lock itself. After a completed keep
/// no attempt branch is left, so a repeat is AttemptMissing.
pub fn keep(
    git: &Git,
    zone: &str,
    request: &str,
    k: u32,
    saved: &[(u32, bool)],
    actor: &str,
) -> Result<(Oid, Oid), FolderError> {
    keep_with(git, zone, request, k, saved, actor, false).map(|(before, kept, _)| (before, kept))
}
