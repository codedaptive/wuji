//! drop_attempts_set_aside: drop_attempts, setting the attempt folders it removes aside (SPEC-folders WO-folders-8
//! "Set aside").
//! No unit test: one call to drop_with, whose header names its tests. tests/folders/set_aside.rs covers it in a
//! throwaway repository.

use gitio::Git;

use super::drop_with::drop_with;
use crate::make::FolderError;
use crate::teardown::SetAside;

/// drop_attempts' contract, with each present attempt folder set aside in the op's step (renamed to a sibling, its
/// entry removed) rather than deleted under the lock, unless git's refusals or a nested repository keep it in place.
/// Answers the attempt numbers dropped, in k order, with the folders set aside: the caller deletes their files with
/// finish_set_aside once it holds no lock, and sweep_set_aside deletes any it leaves.
pub fn drop_attempts_set_aside(
    git: &Git,
    zone: &str,
    request: &str,
    saved: &[(u32, bool)],
    actor: &str,
) -> Result<(Vec<u32>, Vec<SetAside>), FolderError> {
    drop_with(git, zone, request, saved, actor, true)
}
