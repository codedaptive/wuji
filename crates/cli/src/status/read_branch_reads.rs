use std::path::Path;

use gitio::Git;
use snapshot::folder_saved_state;
use wuji_api::{GitHistory, GitObjects};
use wuji_system::System;
use wuji_types::{FolderKind, FolderRecord};

use super::{branchless_request_line, progress_branch, read_tips, saved_state_report, BranchReads};
use verbs::config::SnapshotSettings;
use verbs::report::{failure_report, own_git_failure, Report};
use crate::save::snapshot_target_for;

pub fn read_branch_reads(
    git: &Git,
    record: &FolderRecord,
    settings: &SnapshotSettings,
    actor: &str,
    verb: &str,
    own: Option<&Path>,
) -> Result<BranchReads, Report> {
    let fail = |what: String| failure_report(verb, &what);
    let zone = &record.zone;
    let (Some(request), Some(target)) = (record.request.as_deref(), snapshot_target_for(record, actor)) else {
        return Err(fail("this folder's record names no request".to_string()));
    };
    let branch =
        progress_branch(zone, request, record.kind).map_err(|_| fail(branchless_request_line(request, zone)))?;
    let (branch_ref, branch_tip, zone_tip) = read_tips(git, &branch, zone, verb, own)?;
    let attempt_branch = matches!(record.kind, FolderKind::Attempt(_)).then_some(branch.as_str());
    let saved = folder_saved_state(git, &System, &target, &settings.excludes, settings.cap_bytes)
        .map_err(|error| saved_state_report(&error, request, zone, verb, attempt_branch, own))?;
    let tip_tree = git
        .commit_info(&branch_tip)
        .map_err(|error| {
            own_git_failure(verb, &error, own, &format!("git could not read the commit {branch_tip}"))
        })?
        .tree;
    let request_in_zone = git.is_ancestor(&branch_tip, &zone_tip).map_err(|error| {
        let what = format!("git could not tell whether {branch_tip} is in the zone at {zone_tip}");
        own_git_failure(verb, &error, own, &what)
    })?;
    Ok(BranchReads { branch_ref, branch_tip, zone_tip, request_in_zone, saved, tip_tree })
}
