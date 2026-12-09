//! keep_set_aside: keep, setting the attempt folders it removes aside (SPEC-folders WO-folders-8 "Set aside").
//! No unit test: one call to keep_with, whose header names its tests. tests/folders/set_aside.rs covers it in a
//! throwaway repository.

use gitio::{Git, Oid};

use super::keep_with::keep_with;
use crate::make::FolderError;
use crate::teardown::SetAside;

/// keep's contract, with each present attempt folder set aside in the op's step (renamed to a sibling, its entry
/// removed) rather than deleted under the lock, unless git's refusals or a nested repository keep it in place.
/// Answers keep's (the request branch's tip before, the kept tip) with the folders set aside: the caller deletes
/// their files with finish_set_aside once it holds no lock, and sweep_set_aside deletes any it leaves.
pub fn keep_set_aside(
    git: &Git,
    zone: &str,
    request: &str,
    k: u32,
    saved: &[(u32, bool)],
    actor: &str,
) -> Result<(Oid, Oid, Vec<SetAside>), FolderError> {
    keep_with(git, zone, request, k, saved, actor, true)
}
