use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory};
use crate::after_replay::after_replay;
use crate::after_replay_step::AfterReplayStep;
use crate::check_onto::check_onto;
use crate::join_state::JoinState;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_commits::replay_commits;
use crate::resolved_commit::resolved_commit;
use crate::settled::Settled;
use crate::tree_refusal::tree_refusal;
use crate::JoinRunError;
use wuji_types::Oid;

pub(crate) fn continue_replay<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    fs: &dyn FileSystem,
    state: &JoinState,
    caller_tree: &Oid,
    receipts: &Receipts,
) -> Result<Settled<(AfterReplayStep, Oid)>, JoinRunError> {
    check_onto(git, &state.onto).map_err(JoinRunError::Replay)?;
    let resolved_tree = git
        .tree_with_paths_answered(&state.tree, caller_tree, &state.files)
        .map_err(|error| tree_refusal(error, &state.files))?;
    let resolved = resolved_commit(git, state, &resolved_tree).map_err(JoinRunError::Replay)?;
    let replayed = replay_commits(git, &state.onto, &resolved, &state.remaining, Remembering::On(fs), receipts)
        .map_err(JoinRunError::Replay)?;
    let step = after_replay(
        &state.request_ref,
        &state.request_tip,
        &state.onto,
        &state.all_files,
        state.base.as_ref(),
        state.base_before.as_ref(),
        replayed.answer.result,
    );
    Ok(Settled { answer: (step, resolved_tree), settled: replayed.settled })
}
