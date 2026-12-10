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

/// Resolves the join paused in `folder` (its state is wuji-join.json in the folder's git dir), taking `tree`, the
/// folder's tree, from the caller. A first run writes the conflicted files the conflicted tree has, markers included,
/// saves that it did and answers FilesWritten, listing the ones it lacks as skipped and the gitlinks (submodules)
/// apart. A next run refuses while any file holds a marker line (StillMarked), a folder (no file text)
/// having none; otherwise it commits the conflicted tree with the conflicted paths taken from `tree` as the resolved
/// commit and continues the replay (continue_replay, given `receipts` on every run, never from the state), which
/// settles the conflicted paths `receipts` matches to the running tip's side and then fills conflicted paths from
/// the remembered resolutions. Conflicted again with paths left, it pauses with a new state and answers Conflicted
/// (record_and_pause); clean, it builds the folder tree
/// (resolved_folder_tree), saves that tree with the new tip in the state, moves the request ref there by one op naming
/// `actor` that records it, the state it resolved from and, for a join_on_base_with_settling pause, the base before and after,
/// removes the state and answers Rebased carrying that folder_tree, the tree the caller moves the folder from
/// (record_and_finish). It records the round's resolutions (record_resolutions; SPEC-join WO-join-5) after its
/// continued replay, once the round is accepted: paused again, just before it writes the new pause; clean, once the
/// folder tree is built and before the final op. So the round's own continued replay does not read them; they fill
/// from the next round or the next join on. Before it writes the store it saves the round's pairs (each key's
/// before and after) in the state it resolves from; a new pause carries the list on, and the final op names every
/// pair after the WO-join-7 values. A resolve refused before that point (a marker left, a path that became a
/// folder, a tree it cannot build) records nothing; a refusal after it (writing the new pause, the final op) leaves
/// them; a repeat or a kill after the save goes by the saved list, so a repeat records the same entries again with
/// each key's first before, but after a refused final op it finishes from the saved state without recording, its op
/// naming the saved pairs. A repeat of a clean finish that stopped after the save, with the ref already at the state's
/// rebased_to, only removes the state; with the ref still at the request tip it applies the final op (finish_resolve).
/// Either answers Rebased with the state's folder_tree; a repeat that must still move the ref and has no saved
/// folder_tree is StateCorrupt, the state kept. No state is NothingToResolve; a request ref moved since the pause is
/// StateStale, and the state is kept. Beside Rebased it answers the base the request now stands on
/// (state_base_after): the state's base when the join kept one (the new merge and its partners, or the zone tip with
/// no partners for a join_on_base_with_settling replay onto the unchanged zone), else the zone tip replayed onto with no partners;
/// beside every other answer, None. The answer lists the paths the continued replay settled, each once, in the order first
/// settled; none for a run that continues no replay.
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
