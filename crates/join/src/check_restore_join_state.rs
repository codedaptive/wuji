use wuji_api::{FileSystem, GitRepo};
use crate::join_state_path::join_state_path;
use crate::read_join_state::read_join_state;
use crate::recorded_join_state::recorded_join_state;
use crate::resolution::resolution_pairs_of::resolution_pairs_of;
use crate::restore_refusal::restore_refusal;
use crate::restore_state_step::restore_state_step;
use wuji_types::{JoinRunError, ValuedRecord};
use std::path::Path;

pub fn check_restore_join_state<G: ?Sized + GitRepo>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    op: &ValuedRecord,
) -> Result<(), JoinRunError> {
    let read_state = || {
        let git_dir = git.git_dir(folder).map_err(JoinRunError::Git)?;
        let path = join_state_path(&git_dir);
        let existing = read_join_state(fs, &path)?;
        Ok((path, existing))
    };
    let record = |op: &ValuedRecord| {
        let recorded = recorded_join_state(op)?;
        resolution_pairs_of(op)?;
        Ok(recorded)
    };
    restore_refusal(op, record, read_state, restore_state_step)
}
