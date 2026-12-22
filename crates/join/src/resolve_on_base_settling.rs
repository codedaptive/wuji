//! resolve_on_base_settling: resolve_on_base, settling the conflicted receipt paths of its continued replay. It
//! takes no lock: the caller holds join-<zone> and has run recover.
//! No unit test: resolve_on_base's header lists the tests of its decisions and the integration cases.
//! tests/receipts/resolve.rs covers its continued replay with the caller's matcher of each run:
//! resolve_on_base_settling_uses_current_matcher and resolve_on_base_settling_without_matcher_conflicts;
//! tests/resolution/put_back.rs the resolution pairs its rounds record and its final op names.

use crate::after_replay_step::AfterReplayStep;
use crate::continue_replay::continue_replay;
use crate::decide_resolve::decide_resolve;
use crate::finish_resolve::finish_resolve;
use crate::join_state_path::join_state_path;
use crate::read_join_state::read_join_state;
use crate::read_marked_files::read_marked_files;
use crate::receipts::Receipts;
use crate::record_and_finish::record_and_finish;
use crate::record_and_pause::record_and_pause;
use crate::remove_join_state::remove_join_state;
use crate::resolve_step::ResolveStep;
use crate::save_join_state::save_join_state;
use crate::settled::Settled;
use crate::state_base_after::state_base_after;
use crate::write_conflicted_files::write_conflicted_files;
use crate::{JoinAnswer, JoinRunError, RequestBase};
use gitio::{Git, Oid};
use std::path::Path;

pub fn resolve_on_base_settling(
    git: &Git,
    folder: &Path,
    tree: &Oid,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<(JoinAnswer, Option<RequestBase>)>, JoinRunError> {
    let git_dir = git.git_dir(folder).map_err(JoinRunError::Git)?;
    let path = join_state_path(&git_dir);
    let state = read_join_state(&path)?;
    let request_now = match &state {
        Some(state) => git.read_ref(&state.request_ref).map_err(JoinRunError::Git)?,
        None => None,
    };
    let files = state.as_ref().map_or(&[][..], |state| state.files.as_slice());
    let step = decide_resolve(state.as_ref(), request_now.as_ref(), || read_marked_files(folder, files), tree)?;
    let unsettled = |answer| Settled { answer, settled: Vec::new() };
    match (step, state) {
        (ResolveStep::NothingToResolve, _) | (_, None) => Err(JoinRunError::NothingToResolve { state: path }),
        (ResolveStep::Stale { expected, actual }, Some(state)) => {
            Err(JoinRunError::StateStale { request_ref: state.request_ref, expected, actual, state: path })
        }
        (ResolveStep::StillMarked(files), Some(_)) => Err(JoinRunError::StillMarked(files)),
        (ResolveStep::WriteFiles { tree, files }, Some(mut state)) => {
            let (files, skipped, gitlinks) = write_conflicted_files(git, folder, &tree, files)?;
            state.files_written = true;
            save_join_state(&git_dir, &state)?;
            Ok(unsettled((JoinAnswer::FilesWritten { commit: state.commit, files, skipped, gitlinks }, None)))
        }
        (ResolveStep::Continue { tree }, Some(state)) => {
            let continued = continue_replay(git, &state, &tree, receipts)?;
            let (step, resolved_tree) = continued.answer;
            let answer = match step {
                AfterReplayStep::Rebase { from, to } => {
                    record_and_finish(git, &git_dir, &path, state, &tree, &resolved_tree, from, to, actor)?
                }
                AfterReplayStep::Pause(next) => record_and_pause(git, &git_dir, folder, state, &resolved_tree, next)?,
            };
            Ok(Settled { answer, settled: continued.settled })
        }
        (ResolveStep::Rebase { from, to, folder_tree }, Some(state)) => {
            finish_resolve(git, &path, &state, from, to, folder_tree, actor)
                .map(|answer| unsettled((answer, Some(state_base_after(&state)))))
        }
        (ResolveStep::Finish { from, to, folder_tree }, Some(state)) => {
            remove_join_state(&path)?;
            let base = state_base_after(&state);
            Ok(unsettled((JoinAnswer::Rebased { request_ref: state.request_ref, from, to, folder_tree }, Some(base))))
        }
    }
}
