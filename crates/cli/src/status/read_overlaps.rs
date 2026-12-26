use wuji_system::System;
use std::path::{Path, PathBuf};

use ::join::overlap_for;
use folders::make::read_folder_record;
use folders::{folder_presence, Folders};
use gitio::Git;
use verbs::folder_records::skip_gone_folder;
use verbs::report::{failure_report, own_git_failure, Report};
use verbs::request_base::fork_point;
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{request_branch, snap_ref, FolderKind, FolderRecord, GitError, JoinError, Oid, Worktree};

use super::{open_requests_for, overlaps_with};
use crate::with_op_log;

pub fn read_overlaps(
    git: &Git,
    worktrees: Vec<Worktree>,
    zone: &str,
    request: &str,
    zone_tip: &Oid,
    verb: &str,
    own: &Path,
) -> Result<Vec<(String, Vec<PathBuf>)>, Report> {
    let fail = |what: String| failure_report(verb, &what);
    let git_failed = |error: &GitError| own_git_failure(verb, error, Some(own), &error.to_string());
    let mut folders = Vec::new();
    let mut git_dirs = Vec::new();
    for worktree in worktrees {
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
        if let Some((git_dir, record)) = skip_gone_folder(read, || folder_presence(&System, &worktree))? {
            let (branch_tip, snapshot) = tips(git, &record, zone, fail, git_failed)?;
            folders.push((record, branch_tip, snapshot));
            git_dirs.push(git_dir);
        }
    }
    let common = git.common_dir().map_err(|error| git_failed(&error))?;
    let open = with_op_log(git, &common, |log| {
        let folders_ops = Folders::new(git, log, &System);
        open_requests_for(zone, &folders, |name, tip| {
            let folder = folders.iter().zip(&git_dirs).find(|((record, ..), _)| {
                record.kind == FolderKind::Request && record.zone == zone && record.request.as_deref() == Some(name)
            });
            let folder = folder.map(|((record, ..), git_dir)| (record, git_dir.as_path()));
            fork_point(git, &folders_ops, folder, zone, tip, || Ok(zone_tip.clone()), |error| match error {
                None => format!("the request {name} shares no commit with the zone {zone}"),
                Some(error) => error.to_string(),
            })
        })
    })
    .map_err(fail)?;
    let pairs = overlap_for(git, &open, request).map_err(|error| match &error {
        JoinError::Git(git) => git_failed(git),
        _ => fail(error.to_string()),
    })?;
    Ok(overlaps_with(request, &pairs))
}

fn tips(
    git: &Git,
    record: &FolderRecord,
    zone: &str,
    fail: impl Fn(String) -> Report,
    git_failed: impl Fn(&GitError) -> Report,
) -> Result<(Option<Oid>, Option<Oid>), Report> {
    let Some(request) = record.request.as_deref().filter(|_| record.zone == zone) else {
        return Ok((None, None));
    };
    let branch = request_branch(zone, request).map_err(|error| fail(error.reason))?;
    let snapshot = snap_ref(zone, request).map_err(|error| fail(error.reason))?;
    let read = |refname: &str| git.read_ref(refname).map_err(|error| git_failed(&error));
    Ok((read(&format!("refs/heads/{branch}"))?, read(&snapshot)?))
}
