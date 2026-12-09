//! resolve_zone_replay: resolve a zone replay paused in its zone folder, then move the zone. It takes no lock: the
//! caller holds join-<zone> and has run recover.
//! No unit test: it runs git and writes files; decide_zone_resolve_tests covers which step it takes and
//! changed_record_tests the stale-record rule. tests/after_publish_zit (resolving.rs) covers it: the first run's
//! markers, a next run with markers left refused, a resolved run moving the zone by one op, a zone pausing twice, a
//! repeat after the op only removing the state, a zone moved since the pause refused as StateStale with the state
//! kept, and the publishing zone's record deletes in its move op.

use crate::after_publish::{
    continue_zone_replay, decide_zone_resolve, move_resolved_zone, read_zone_replay_state, remove_zone_replay_state,
    requests_to_rebase, write_zone_replay_state, ZoneMove, ZonePauseError, ZoneReplayPause, ZoneReplayState,
    ZoneResolveError, ZoneResolveStep, ZoneResolved, PAUSE_FILE,
};
use gitio::{Git, Oid};
use join::{read_marked_files, write_conflicted_files, OpenRequest, Receipts, Settled};
use std::path::Path;

/// Resolves the zone replay paused in `folder` (its state is wuji-zone-replay.json in the folder's own git dir),
/// taking `tree`, the folder's tree, from the caller. By decide_zone_resolve over the state and where
/// `refs/heads/zone/<zone>` is now: no state is NothingToResolve; the zone ref elsewhere is StateStale naming it, the
/// state kept; markers left are StillMarked. The first run writes the conflicted files into the folder (join's
/// write_conflicted_files), saves the state with files written and answers FilesWritten. A next run continues the
/// replay (continue_zone_replay): conflicted again, it writes the new pause as the state and answers Paused, moving
/// nothing; clean, it saves the state with the new tip and folder tree before the op, then moves the zone
/// (move_resolved_zone), removes the state and answers Moved. A saved new tip the zone is not at yet is moved the
/// same way; one the zone is already at only removes the state. Every Moved is ZoneMove::Moved from the pause's tip
/// to the new tip, with the `open_requests` whose base is not the new tip, beside the folder tree. Only a continued
/// replay settles paths; every other answer has none. No remembered resolution is read or written.
pub fn resolve_zone_replay(
    git: &Git,
    folder: &Path,
    tree: &Oid,
    actor: &str,
    receipts: &Receipts,
    open_requests: &[OpenRequest],
) -> Result<Settled<ZoneResolved>, ZoneResolveError> {
    let path = git.git_dir(folder).map_err(ZoneResolveError::Git)?.join(PAUSE_FILE);
    let state = read_zone_replay_state(&path)?;
    let zone_now = match &state {
        Some(state) => git.read_ref(&zone_ref(&state.pause)).map_err(ZoneResolveError::Git)?,
        None => None,
    };
    let files = state.as_ref().map_or(&[][..], |state| state.pause.files.as_slice());
    let read_marked = || read_marked_files(folder, files).map_err(ZoneResolveError::Files);
    let step = decide_zone_resolve(state.as_ref(), zone_now.as_ref(), read_marked, tree)?;
    let unsettled = |answer| Settled { answer, settled: Vec::new() };
    match (step, state) {
        (ZoneResolveStep::NothingToResolve, _) | (_, None) => Err(ZoneResolveError::NothingToResolve { state: path }),
        (ZoneResolveStep::Stale { expected, actual }, Some(state)) => Err(ZoneResolveError::StateStale {
            state: path,
            refname: zone_ref(&state.pause),
            expected: Some(expected),
            actual,
        }),
        (ZoneResolveStep::StillMarked(files), Some(_)) => Err(ZoneResolveError::StillMarked { files }),
        (ZoneResolveStep::WriteFiles { tree, files }, Some(mut state)) => {
            let (written, skipped, gitlinks) =
                write_conflicted_files(git, folder, &tree, files).map_err(ZoneResolveError::Files)?;
            state.files_written = true;
            save(git, folder, &state)?;
            Ok(unsettled(ZoneResolved::FilesWritten { written, skipped, gitlinks }))
        }
        (ZoneResolveStep::Continue { tree }, Some(state)) => {
            let Settled { answer: next, settled } = continue_zone_replay(git, state, &tree, receipts)?;
            save(git, folder, &next)?;
            let answer = match next.new_tip.clone().zip(next.folder_tree.clone()) {
                Some((new_tip, folder_tree)) => {
                    move_resolved_zone(git, &next, &new_tip, &path, actor)?;
                    finished(&path, &next.pause, new_tip, folder_tree, open_requests)?
                }
                None => ZoneResolved::Paused(next.pause),
            };
            Ok(Settled { answer, settled })
        }
        (ZoneResolveStep::Apply { new_tip, folder_tree }, Some(state)) => {
            move_resolved_zone(git, &state, &new_tip, &path, actor)?;
            finished(&path, &state.pause, new_tip, folder_tree, open_requests).map(unsettled)
        }
        (ZoneResolveStep::Finish { new_tip, folder_tree }, Some(state)) => {
            finished(&path, &state.pause, new_tip, folder_tree, open_requests).map(unsettled)
        }
    }
}

/// `refs/heads/zone/<zone>` for the pause's zone.
fn zone_ref(pause: &ZoneReplayPause) -> String {
    format!("refs/heads/zone/{}", pause.zone)
}

/// Writes `state` as the folder's state file; ZonePauseError's arms map to the same-named ZoneResolveError arms.
fn save(git: &Git, folder: &Path, state: &ZoneReplayState) -> Result<(), ZoneResolveError> {
    write_zone_replay_state(git, folder, state).map(|_| ()).map_err(|error| match error {
        ZonePauseError::Git(e) => ZoneResolveError::Git(e),
        ZonePauseError::Write(e) => ZoneResolveError::Write(e),
        ZonePauseError::Unencodable { path } => ZoneResolveError::Unencodable { path },
    })
}

/// Removes the state at `path` and answers Moved: the zone from the pause's tip to `new_tip`, the open requests to
/// rebase, and `folder_tree`.
fn finished(
    path: &Path,
    pause: &ZoneReplayPause,
    new_tip: Oid,
    folder_tree: Oid,
    open_requests: &[OpenRequest],
) -> Result<ZoneResolved, ZoneResolveError> {
    remove_zone_replay_state(path)?;
    let rebase = requests_to_rebase(open_requests, &new_tip);
    let zone_move = ZoneMove::Moved { zone: pause.zone.clone(), old: pause.tip.clone(), new: new_tip, rebase };
    Ok(ZoneResolved::Moved { zone_move, folder_tree })
}
