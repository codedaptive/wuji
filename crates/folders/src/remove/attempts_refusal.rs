//! remove_set_aside's attempts check: a request folder is not removed while its attempts remain. No unit test: it runs git
//! to list the try refs and the worktrees, through attempts_left; attempts_remaining_tests covers what counts as an
//! attempt left. tests/folders/attempts_remove.rs covers, in a throwaway repository: a request folder with an attempt
//! branch left (no folder) is AttemptsRemain naming it, with nothing changed; one with an attempt folder left (its
//! branch present) likewise; one with only a hand-made `try/<zone>/<request>/01` ref, which is not an attempt, is
//! removed and that ref left; after keep_set_aside or drop_attempts_set_aside, remove_set_aside goes ahead; an attempt folder whose branch was
//! deleted is AttemptsRemain naming its path, since keep_set_aside and drop_attempts_set_aside refuse an orphan (OrphanAttempt) until
//! remake_orphans makes it ordinary.

use std::path::Path;

use gitio::Git;

use crate::attempts::attempts_left;
use crate::make::FolderError;

/// Ok when nothing of `request`'s attempts in `zone` is left: no attempt branch and no attempt folder, as
/// attempts_left reads them from the refs under `refs/heads/try/<zone>/<request>/` and the worktree list.
/// Otherwise AttemptsRemain for `folder`, naming the branches by full name and the folders by path as display text;
/// the next step is keep_set_aside or drop_attempts_set_aside; an attempt folder whose branch is gone is refused by both (OrphanAttempt)
/// until remake_orphans, which the caller runs first, makes it ordinary, and with no snapshot to re-make it from it is
/// copied out and removed by hand. A git error listing refs or worktrees passes through as Git.
pub(crate) fn attempts_refusal(git: &Git, folder: &Path, zone: &str, request: &str) -> Result<(), FolderError> {
    let attempts = attempts_left(git, zone, request)?;
    if attempts.is_empty() {
        return Ok(());
    }
    Err(FolderError::AttemptsRemain {
        path: folder.to_path_buf(),
        attempts,
    })
}
