use ::join::paused_join;
use gitio::Git;
use wuji_api::GitHistory;
use wuji_system::System;
use wuji_types::{Oid, StatusPaths};

use crate::record_for_verb;
use super::{is_saved, joined_from_reads, no_work_yet, read_branch_reads, read_stalled_move, StatusState};
use verbs::config::SnapshotSettings;
use verbs::context::FolderContext;
use verbs::report::{failure_report, own_git_failure, Report};

pub fn read_progress(
    folder: &FolderContext,
    settings: &SnapshotSettings,
    actor: &str,
    verb: &str,
) -> Result<(StatusState, Oid), Report> {
    let fail = |what: String| failure_report(verb, &what);
    let record = record_for_verb(verb, folder)?;
    let git = Git::new(&folder.toplevel);
    let own = Some(folder.toplevel.as_path());
    let reads = read_branch_reads(&git, record, settings, actor, verb, own)?;
    let zone_moved = !git
        .is_ancestor(&reads.zone_tip, &reads.branch_tip)
        .map_err(|error| own_git_failure(verb, &error, own, &error.to_string()))?;
    let state = StatusState {
        zone: record.zone.clone(),
        request: record.request.clone().unwrap_or_default(),
        paths: StatusPaths::default(),
        left_out: Vec::new(),
        saved: is_saved(&reads.saved.tree, &reads.tip_tree),
        refused: reads.saved.refused.clone(),
        zone_moved,
        joined: joined_from_reads(&record.base, &reads),
        paused: paused_join(&System, &folder.git_dir).map_err(|error| fail(error.to_string()))?,
        stalled: read_stalled_move(&git, folder, &reads.branch_ref, verb)?,
        overlaps: Vec::new(),
        gaps: Vec::new(),
        no_work_yet: no_work_yet(&record.base, &reads.branch_tip, &reads.saved.tree, &reads.tip_tree),
    };
    Ok((state, reads.zone_tip))
}
