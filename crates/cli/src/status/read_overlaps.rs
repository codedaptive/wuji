use wuji_system::System;
use std::path::PathBuf;

use ::join::overlap_for;
use folders::make::read_folder_record;
use folders::plan::{request_branch, snap_ref};
use folders::{folder_presence, FolderKind, FolderRecord};
use gitio::Git;
use wuji_types::Oid;

use super::{open_requests_for, overlaps_with};
use crate::folder_records::skip_gone_folder;
use crate::report::{failure_report, Report};
use crate::request_base::fork_point;

pub fn read_overlaps(
    git: &Git,
    zone: &str,
    request: &str,
    zone_tip: &Oid,
    verb: &str,
) -> Result<Vec<(String, Vec<PathBuf>)>, Report> {
    let fail = |what: String| failure_report(verb, &what);
    let mut folders = Vec::new();
    let mut git_dirs = Vec::new();
    for worktree in git.worktree_list().map_err(|error| fail(error.to_string()))? {
        if worktree.bare || worktree.prunable {
            continue;
        }
        let read = git.git_dir(&worktree.path).map_err(|error| fail(error.to_string())).and_then(|git_dir| {
            match read_folder_record(&System, &git_dir) {
                Ok(record) => Ok(record.map(|record| (git_dir, record))),
                Err(error) => {
                    Err(fail(format!("the folder record of {} cannot be read: {error}", worktree.path.display())))
                }
            }
        });
        if let Some((git_dir, record)) = skip_gone_folder(read, || folder_presence(git, &System, &worktree))? {
            let (branch_tip, snapshot) = tips(git, &record, zone).map_err(fail)?;
            folders.push((record, branch_tip, snapshot));
            git_dirs.push(git_dir);
        }
    }
    let fork_at = |name: &str, tip: &Oid| {
        let folder = folders.iter().zip(&git_dirs).find(|((record, ..), _)| {
            record.kind == FolderKind::Request && record.zone == zone && record.request.as_deref() == Some(name)
        });
        let folder = folder.map(|((record, ..), git_dir)| (record, git_dir.as_path()));
        fork_point(git, folder, zone, tip, || Ok(zone_tip.clone()), |error| match error {
            None => format!("the request {name} shares no commit with the zone {zone}"),
            Some(error) => error.to_string(),
        })
    };
    let open = open_requests_for(zone, &folders, fork_at).map_err(fail)?;
    let pairs = overlap_for(git, &open, request).map_err(|error| fail(error.to_string()))?;
    Ok(overlaps_with(request, &pairs))
}

/// The request branch's tip and the snapshot ref's commit of a record of `zone` naming a request; None for both
/// otherwise, as open_requests_for skips such a record.
fn tips(git: &Git, record: &FolderRecord, zone: &str) -> Result<(Option<Oid>, Option<Oid>), String> {
    let Some(request) = record.request.as_deref().filter(|_| record.zone == zone) else {
        return Ok((None, None));
    };
    let branch = request_branch(zone, request).map_err(|error| error.reason)?;
    let snapshot = snap_ref(zone, request).map_err(|error| error.reason)?;
    let read = |refname: &str| git.read_ref(refname).map_err(|error| error.to_string());
    Ok((read(&format!("refs/heads/{branch}"))?, read(&snapshot)?))
}
