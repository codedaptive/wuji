//! continue_zone_replay: a zone resolve's Continue step, the paused replay continued from the resolved commit.
//! No unit test: it runs git; replay_records_tests covers the record writes it builds from the replay.
//! tests/after_publish_zit (resolving.rs) covers it: resolve_writes_markers_refuses_them_then_moves_and_records_every_commit
//! a clean continue after a conflict on the second of three commits, resolve_two_conflicts_preserves_earlier_resolutions_in_folder_tree
//! a continue that pauses again and then one whose folder tree holds both rounds' paths.

use crate::after_publish::{
    conflicted_pause, current_zone_records, replay_records, ZoneReplayPause, ZoneReplayState, ZoneResolveError,
};
use gitio::{Git, Oid};
use join::{replay_mapped_continued_settling, resolved_commit_of, MappedCommit, Receipts, ReplayResult, Settled};
use std::path::PathBuf;

/// Builds the resolved tree (the pause's tree with its conflicted files taken from the caller's `tree`), commits it
/// on the replayed tip (join's resolved_commit_of) and continues the replay of the remaining commits onto it (join's
/// replay_mapped_continued_settling, `receipts` settling as there). The full mapping is the pause's followed by the
/// continued one; the resolved paths are the pause's `resolved` then each of its `files` not already among them.
/// Conflicted again: the next state is the new pause built by conflicted_pause (the new conflict's commit, replayed
/// tip, tree, files and remaining commits, the full mapping and resolved paths, its writes replay_records over the
/// full mapping and the records read now, the same zone, tip, origin and deletes), files not written. Clean: the next
/// state is the pause with the full mapping and resolved paths, files written, the new tip, and the folder tree (the
/// pause tip's tree with every resolved path taken from `tree`). Answers the next state, not yet written, with the
/// paths settled. Writes objects only; moves no ref.
pub(crate) fn continue_zone_replay(
    git: &Git,
    state: ZoneReplayState,
    tree: &Oid,
    receipts: &Receipts,
) -> Result<Settled<ZoneReplayState>, ZoneResolveError> {
    let pause = state.pause;
    let resolved_tree = git.tree_with_paths_answered(&pause.tree, tree, &pause.files).map_err(ZoneResolveError::Tree)?;
    let resolved_commit =
        resolved_commit_of(git, &pause.commit, &pause.replayed_tip, &resolved_tree).map_err(ZoneResolveError::Join)?;
    let continued = replay_mapped_continued_settling(
        git,
        &pause.origin,
        &pause.commit,
        &resolved_commit,
        &pause.replayed_tip,
        &pause.remaining,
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
    Ok(Settled { answer: next, settled: continued.settled })
}

/// The state saved before the op of a clean continue: `pause` with the full mapping and every resolved path, files
/// written, `new_tip`, and the folder tree.
fn clean(
    git: &Git,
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
