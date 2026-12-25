use wuji_api::{FileSystem, GitRepo, GitRefs};
use crate::decide_restore::decide_restore;
use crate::join_state_path::join_state_path;
use crate::read_join_state::read_join_state;
use crate::recorded_join_state::recorded_join_state;
use crate::restore_step::RestoreStep;
use crate::save_join_state::save_join_state;
use crate::{PausedJoin, RestoredJoin};
use wuji_types::{JoinRunError, ValuedRecord};
use std::path::Path;

pub fn restore_join_state<G: ?Sized + GitRepo + GitRefs>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    op: &ValuedRecord,
) -> Result<RestoredJoin, JoinRunError> {
    let recorded = recorded_join_state(op)?;
    let git_dir = git.git_dir(folder).map_err(JoinRunError::Git)?;
    let path = join_state_path(&git_dir);
    let request_now = git.read_ref(&recorded.request_ref).map_err(JoinRunError::Git)?;
    let existing = read_join_state(fs, &path)?;
    let paused = PausedJoin {
        commit: recorded.commit.clone(),
        request_tip: recorded.request_tip.clone(),
        files: recorded.files.clone(),
    };
    match decide_restore(existing.as_ref(), &recorded, request_now.as_ref()) {
        RestoreStep::Write => {
            save_join_state(fs, &git_dir, &recorded)?;
            Ok(RestoredJoin::Restored { state: path, paused })
        }
        RestoreStep::AlreadyRestored => Ok(RestoredJoin::AlreadyRestored { state: path, paused }),
        RestoreStep::Stale { expected, actual } => {
            Err(JoinRunError::RestoreStale { request_ref: recorded.request_ref, expected, actual })
        }
        RestoreStep::StatePresent => Err(JoinRunError::StatePresent { state: path }),
    }
}
