use crate::after_publish::{
    continue_zone_replay, decide_zone_resolve, folder_answered_tree, move_resolved_zone, read_zone_replay_state,
    remove_zone_replay_state, requests_to_rebase, write_zone_replay_state, ZoneResolveStep, PAUSE_FILE,
};
use std::path::Path;
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{
    Oid, OpenRequest, Receipts, Settled, ZoneMove, ZonePauseError, ZoneReplayPause, ZoneReplayState, ZoneResolveError,
    ZoneResolved,
};

#[allow(clippy::too_many_arguments)]
pub fn resolve_zone_replay<G, L, J>(
    git: &G,
    log: &L,
    join: &J,
    fs: &dyn FileSystem,
    folder: &Path,
    tree: &Oid,
    actor: &str,
    receipts: &Receipts,
    open_requests: &[OpenRequest],
) -> Result<Settled<ZoneResolved>, ZoneResolveError>
where
    G: ?Sized + GitRepo + GitRefs + GitObjects,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
{
    let path = git.git_dir(folder).map_err(ZoneResolveError::Git)?.join(PAUSE_FILE);
    let state = read_zone_replay_state(fs, &path)?;
    let zone_now = match &state {
        Some(state) => git.read_ref(&zone_ref(&state.pause)).map_err(ZoneResolveError::Git)?,
        None => None,
    };
    let files = state.as_ref().map_or(&[][..], |state| state.pause.files.as_slice());
    let read_marked = || join.read_marked_files(folder, files).map_err(ZoneResolveError::Files);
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
                join.write_conflicted_files(folder, &tree, files).map_err(ZoneResolveError::Files)?;
            state.files_written = true;
            save(git, fs, folder, &state)?;
            Ok(unsettled(ZoneResolved::FilesWritten { written, skipped, gitlinks }))
        }
        (ZoneResolveStep::Continue { tree }, Some(state)) => {
            let tree = folder_answered_tree(git, fs, folder, &tree, &state.pause.files)?;
            let Settled { answer: (next, not_replayed), settled } =
                continue_zone_replay(git, join, state, &tree, receipts)?;
            save(git, fs, folder, &next)?;
            let answer = match next.new_tip.clone().zip(next.folder_tree.clone()) {
                Some((new_tip, folder_tree)) => {
                    move_resolved_zone(git, log, &next, &new_tip, &path, actor)?;
                    finished(fs, &path, &next.pause, new_tip, folder_tree, not_replayed, open_requests)?
                }
                None => ZoneResolved::Paused { pause: next.pause, not_replayed },
            };
            Ok(Settled { answer, settled })
        }
        (ZoneResolveStep::Apply { new_tip, folder_tree }, Some(state)) => {
            move_resolved_zone(git, log, &state, &new_tip, &path, actor)?;
            finished(fs, &path, &state.pause, new_tip, folder_tree, Vec::new(), open_requests).map(unsettled)
        }
        (ZoneResolveStep::Finish { new_tip, folder_tree }, Some(state)) => {
            finished(fs, &path, &state.pause, new_tip, folder_tree, Vec::new(), open_requests).map(unsettled)
        }
    }
}

fn zone_ref(pause: &ZoneReplayPause) -> String {
    format!("refs/heads/zone/{}", pause.zone)
}

fn save<G: ?Sized + GitRepo>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    state: &ZoneReplayState,
) -> Result<(), ZoneResolveError> {
    write_zone_replay_state(git, fs, folder, state).map(|_| ()).map_err(|error| match error {
        ZonePauseError::Git(e) => ZoneResolveError::Git(e),
        ZonePauseError::Write(e) => ZoneResolveError::Write(e),
        ZonePauseError::Unencodable { path } => ZoneResolveError::Unencodable { path },
    })
}

fn finished(
    fs: &dyn FileSystem,
    path: &Path,
    pause: &ZoneReplayPause,
    new_tip: Oid,
    folder_tree: Oid,
    not_replayed: Vec<Oid>,
    open_requests: &[OpenRequest],
) -> Result<ZoneResolved, ZoneResolveError> {
    remove_zone_replay_state(fs, path)?;
    let rebase = requests_to_rebase(open_requests, &new_tip);
    let zone_move = ZoneMove::Moved { zone: pause.zone.clone(), old: pause.tip.clone(), new: new_tip, rebase };
    Ok(ZoneResolved::Moved { zone_move, folder_tree, not_replayed })
}
