use crate::after_publish::{conflicted_pause, current_zone_records, replay_records};
use std::path::PathBuf;
use wuji_api::{GitObjects, GitRefs, JoinOps};
use wuji_types::{MappedCommit, Oid, Receipts, ReplayResult, Settled, ZoneReplayPause, ZoneReplayState, ZoneResolveError};

pub(crate) fn continue_zone_replay<G: ?Sized + GitRefs + GitObjects, J: ?Sized + JoinOps>(
    git: &G,
    join: &J,
    state: ZoneReplayState,
    tree: &Oid,
    receipts: &Receipts,
) -> Result<Settled<(ZoneReplayState, Vec<Oid>)>, ZoneResolveError> {
    let pause = state.pause;
    let resolved_tree = git.tree_with_paths_answered(&pause.tree, tree, &pause.files).map_err(ZoneResolveError::Tree)?;
    let line = join.continue_line(&pause.commit, &pause.remaining, &pause.tip).map_err(ZoneResolveError::Join)?;
    let resolved_commit =
        join.resolved_commit_of(&pause.commit, &pause.replayed_tip, &resolved_tree).map_err(ZoneResolveError::Join)?;
    let continued = join
        .replay_mapped_continued(
            &pause.origin,
            &pause.commit,
            &resolved_commit,
            &pause.replayed_tip,
            &line.replay,
            receipts,
        )
        .map_err(ZoneResolveError::Join)?;
    let mapped: Vec<MappedCommit> = pause.mapped.iter().cloned().chain(continued.answer.mapped).collect();
    let mut resolved = pause.resolved.clone();
    resolved.extend(pause.files.iter().filter(|file| !pause.resolved.contains(file)).cloned());
    let next = match continued.answer.result {
        ReplayResult::Clean(new_tip) => clean(git, pause, mapped, resolved, new_tip, tree)?,
        ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } => {
            let records = current_zone_records(git, &pause.zone).map_err(ZoneResolveError::Git)?;
            let writes = replay_records(&pause.zone, &mapped, &records);
            let pause = conflicted_pause(
                pause.zone,
                pause.tip,
                pause.origin,
                commit,
                replayed_tip,
                tree,
                files,
                resolved,
                remaining,
                mapped,
                pause.deletes,
                writes,
            );
            ZoneReplayState { pause, files_written: false, new_tip: None, folder_tree: None }
        }
    };
    Ok(Settled { answer: (next, line.not_replayed), settled: continued.settled })
}

fn clean<G: ?Sized + GitObjects>(
    git: &G,
    pause: ZoneReplayPause,
    mapped: Vec<MappedCommit>,
    resolved: Vec<PathBuf>,
    new_tip: Oid,
    tree: &Oid,
) -> Result<ZoneReplayState, ZoneResolveError> {
    let tip_tree = git.commit_info(&pause.tip).map_err(ZoneResolveError::Git)?.tree;
    let folder_tree = git.tree_with_paths_answered(&tip_tree, tree, &resolved).map_err(ZoneResolveError::Tree)?;
    let pause = ZoneReplayPause { mapped, resolved, ..pause };
    Ok(ZoneReplayState { pause, files_written: true, new_tip: Some(new_tip), folder_tree: Some(folder_tree) })
}
