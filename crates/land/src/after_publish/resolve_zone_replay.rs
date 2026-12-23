use crate::after_publish::{
    continue_zone_replay, decide_zone_resolve, move_resolved_zone, read_zone_replay_state, remove_zone_replay_state,
    requests_to_rebase, write_zone_replay_state, ZoneMove, ZonePauseError, ZoneReplayPause, ZoneReplayState,
    ZoneResolveError, ZoneResolveStep, ZoneResolved, PAUSE_FILE,
};
use gitio::{Git, Oid};
use join::{read_marked_files, write_conflicted_files, OpenRequest, Receipts, Settled};
use std::path::Path;
use wuji_api::FileSystem;

pub fn resolve_zone_replay(
    git: &Git,
    fs: &dyn FileSystem,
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
    let read_marked = || read_marked_files(fs, folder, files).map_err(ZoneResolveError::Files);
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
