use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory, GitFolder, LogOps};
use crate::accumulate_paths::accumulate_paths;
use crate::after_replay_step::AfterReplayStep;
use crate::continue_replay::continue_replay;
use crate::decide_resolve::decide_resolve;
use crate::join_state_path::join_state_path;
use crate::read_join_state::read_join_state;
use crate::read_marked_files::read_marked_files;
use crate::record_outcome::pause_record::PauseRecord;
use crate::record_outcome::record_and_finish::record_and_finish;
use crate::record_outcome::record_and_pause::record_and_pause;
use crate::resolve_step::ResolveStep;
use crate::resume_finish::resume_finish;
use crate::resume_rebase::resume_rebase;
use crate::save_join_state::save_join_state;
use crate::write_conflicted_files::write_conflicted_files;
use wuji_types::{JoinAnswer, ResolvedBase, JoinRunError, Oid, Receipts, Settled};
use std::path::Path;

pub fn resolve_on_base_settling<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitFolder,
    L: ?Sized + LogOps,
>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    tree: &Oid,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<(JoinAnswer, Option<ResolvedBase>)>, JoinRunError> {
    let git_dir = git.git_dir(folder).map_err(JoinRunError::Git)?;
    let path = join_state_path(&git_dir);
    let state = read_join_state(fs, &path)?;
    let request_now = match &state {
        Some(state) => git.read_ref(&state.request_ref).map_err(JoinRunError::Git)?,
        None => None,
    };
    let files = state.as_ref().map_or(&[][..], |state| state.files.as_slice());
    let step = decide_resolve(state.as_ref(), request_now.as_ref(), || read_marked_files(fs, folder, files), tree)?;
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
            save_join_state(fs, &git_dir, &state)?;
            Ok(unsettled((JoinAnswer::FilesWritten { commit: state.commit, files, skipped, gitlinks }, None)))
        }
        (ResolveStep::Continue { tree }, Some(state)) => {
            let continued = continue_replay(git, fs, &state, &tree, receipts)?;
            let (step, resolved_tree, not_replayed) = continued.answer;
            let finished = match step {
                AfterReplayStep::Rebase { from, to } => {
                    record_and_finish(
                        git, log, fs, &git_dir, &path, state, &tree, &resolved_tree, from, to, not_replayed, actor,
                        receipts,
                    )?
                }
                AfterReplayStep::Pause(next) => {
                    let record = PauseRecord { state, resolved_tree, next, not_replayed };
                    unsettled(record_and_pause(git, fs, &git_dir, folder, record)?)
                }
            };
            let settled = accumulate_paths(&continued.settled, &finished.settled);
            Ok(Settled { answer: finished.answer, settled })
        }
        (ResolveStep::Rebase { from, to, folder_tree }, Some(state)) => {
            resume_rebase(git, log, fs, &git_dir, &path, state, from, to, folder_tree, actor, receipts)
        }
        (ResolveStep::Finish { from, to, folder_tree }, Some(state)) => {
            resume_finish(git, fs, &path, state, from, to, folder_tree, receipts)
        }
    }
}
