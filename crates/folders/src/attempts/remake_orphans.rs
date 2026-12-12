use std::path::PathBuf;
use std::time::Duration;

use gitio::{Git, Oid, Person};
use oplog::{read_wuji_trailers, write_wuji_trailers, PidProbe};

use super::{orphan_attempts, remade_message, remade_trailers, remake_plan, Remake, RemakeStopped, Snap};
use crate::make::{
    git_cone, make_branch, read_folder_record, refill_cone, with_folder_record, with_folders_lock, FolderError,
};
use crate::plan::{attempt_branch, is_whole, request_branch, TRYSNAP_REF_PREFIX};
use crate::record::FolderRecord;

struct Prepared {
    remake: Remake,
    git_dir: PathBuf,
    tip: Oid,
}

pub fn remake_orphans(
    git: &Git,
    zone: &str,
    request: &str,
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<Vec<PathBuf>, RemakeStopped> {
    let mut remade = Vec::new();
    match remake_each(git, zone, request, actor, pids, folders_wait, &mut remade) {
        Ok(()) => Ok(remade),
        Err(error) => Err(RemakeStopped { remade, error }),
    }
}

fn remake_each(
    git: &Git,
    zone: &str,
    request: &str,
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
    remade: &mut Vec<PathBuf>,
) -> Result<(), FolderError> {
    let branch = request_branch(zone, request).map_err(FolderError::Plan)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    let key = format!("folders:remake:{branch}");
    let prepared = with_folders_lock(git, &common, &key, folders_wait, pids, || {
        prepare(git, zone, request)
    })?;
    remade.reserve(prepared.len());
    for Prepared { remake, git_dir, tip } in prepared {
        let branch = attempt_branch(zone, request, remake.k).map_err(FolderError::Plan)?;
        let folder = &remake.folder;
        let folder_key = format!("folder:remake:{}", git_dir.display());
        with_folder_record(git, &common, folder, &git_dir, &folder_key, folders_wait, pids, |read| {
            let cone = folder_cone(git, &remake, &read.record)?;
            git.set_index(folder, &remake.tree).map_err(FolderError::Git)?;
            if !cone.is_empty() {
                git.sparse_add(folder, &cone).map_err(FolderError::Git)?;
            }
            Ok(())
        })?;
        with_folders_lock(git, &common, &key, folders_wait, pids, || {
            make_branch(git, actor, &common, &branch, &tip)
        })?;
        remade.push(remake.folder);
    }
    Ok(())
}

fn prepare(git: &Git, zone: &str, request: &str) -> Result<Vec<Prepared>, FolderError> {
    let refs = git
        .list_refs(&format!("refs/heads/try/{zone}/{request}/"))
        .map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let orphans = orphan_attempts(zone, request, &refs, &worktrees);
    if orphans.is_empty() {
        return Ok(Vec::new());
    }
    let mut snaps = Vec::new();
    let mut authors: Vec<(u32, Person)> = Vec::new();
    for (k, _) in &orphans {
        let snap = match git
            .read_ref(&format!("{TRYSNAP_REF_PREFIX}{zone}/{request}/{k}"))
            .map_err(FolderError::Git)?
        {
            Some(t) => {
                let info = git.commit_info(&t).map_err(FolderError::Git)?;
                let snap = Snap { tree: info.tree.clone(), first_parent: info.parents.first().cloned() };
                authors.push((*k, info.author));
                Some(snap)
            }
            None => None,
        };
        snaps.push((*k, snap));
    }
    let remakes = remake_plan(&orphans, &snaps)?;
    let mut checked = Vec::new();
    for remake in remakes {
        let git_dir = git.git_dir(&remake.folder).map_err(FolderError::Git)?;
        let record = read_folder_record(&git_dir)?.ok_or_else(|| FolderError::NotAFolder {
            path: remake.folder.clone(),
            reason: "a worktree with no Wuji folder record".into(),
        })?;
        folder_cone(git, &remake, &record)?;
        checked.push((remake, git_dir));
    }
    checked.into_iter().map(|(remake, git_dir)| {
        let author = authors.iter().find(|(k, _)| *k == remake.k).map(|(_, author)| author);
        let tip = remade_commit(git, zone, request, &remake, author)?;
        Ok(Prepared { remake, git_dir, tip })
    }).collect()
}

fn folder_cone(git: &Git, remake: &Remake, record: &FolderRecord) -> Result<Vec<String>, FolderError> {
    let folder = &remake.folder;
    let cone = refill_cone(record)?;
    if is_whole(&cone) {
        return Ok(Vec::new());
    }
    git.sparse_list(folder).map_err(FolderError::Git)?;
    git_cone(git, folder, &remake.tree, &cone)
}

fn remade_commit(
    git: &Git,
    zone: &str,
    request: &str,
    remake: &Remake,
    author: Option<&Person>,
) -> Result<Oid, FolderError> {
    let parent = git.commit_info(&remake.parent).map_err(FolderError::Git)?;
    let trailers = remade_trailers(zone, request, read_wuji_trailers(git, &parent.message).ok().as_ref());
    let message =
        write_wuji_trailers(git, &remade_message(request, remake.k), &trailers).map_err(FolderError::Git)?;
    git.commit_tree(
        &remake.tree,
        std::slice::from_ref(&remake.parent),
        &message,
        author,
        author,
    )
    .map_err(FolderError::Git)
}
