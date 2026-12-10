//! read_landing_resolutions: the landing batch's resolved members and their resolution commits, in landing order.
//! No unit test: it reads a file; landing_resolutions_tests covers the pairs it names.
//! Covered by landing_zit's resolution::resolved_landing_records_tree_state_op_and_attribution and
//! resolution::plain_merge_landing_has_no_resolution.

use crate::landing::{landing_resolutions, read_landing_state, LandingStateError};
use gitio::{Git, Oid};

/// No landing state is None; otherwise each member that landed on a resolution, earlier members first, as its change
/// ID's text and its resolution commit (empty when no member did). Resolving a pending commit_files_with_commit_hooks
/// commit (resolve_landing_state) changes only the newest member's integration, never a member's change ID or
/// resolution, so the answer is the state's without reading integration's ref. Read only: it writes nothing and reads
/// nothing else. Finding the common dir failing is Git, with the repository's path and the git error; reading the
/// state failing is Read or Corrupt as read_landing_state says.
pub fn read_landing_resolutions(git: &Git) -> Result<Option<Vec<(String, Oid)>>, LandingStateError> {
    let common = git.common_dir().map_err(|error| LandingStateError::Git { path: git.repo.clone(), source: error })?;
    Ok(read_landing_state(&common)?.map(|state| landing_resolutions(&state)))
}
