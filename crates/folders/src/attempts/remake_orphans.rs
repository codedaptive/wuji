use std::path::PathBuf;

use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{pick_wuji_trailers, wuji_trailer_pairs, Oid, Person};

use super::{orphan_attempts, remade_message, remade_trailers, remake_plan, Remake, RemakeStopped, Snap};
use crate::make::{
    git_cone_at, make_branch, not_a_folder, read_folder_record, refill_cone, with_folder_record, with_folders_lock,
    FolderError, LockWait,
};
use crate::plan::{attempt_branch, is_whole, request_branch, TRYSNAP_REF_PREFIX};
use crate::record::FolderRecord;

struct Prepared {
    remake: Remake,
    git_dir: PathBuf,
    tip: Oid,
}

pub fn remake_orphans<G: GitRepo + GitRefs + GitFolder + GitObjects + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    zone: &str,
    request: &str,
    actor: &str,
    wait: LockWait<'_>,
) -> Result<Vec<PathBuf>, RemakeStopped> {
    let mut remade = Vec::new();
    match remake_each(git, log, fs, zone, request, actor, wait, &mut remade) {
        Ok(()) => Ok(remade),
        Err(error) => Err(RemakeStopped { remade, error }),
    }
}

#[allow(clippy::too_many_arguments)]
fn remake_each<G: GitRepo + GitRefs + GitFolder + GitObjects + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    zone: &str,
    request: &str,
    actor: &str,
    wait: LockWait<'_>,
    remade: &mut Vec<PathBuf>,
) -> Result<(), FolderError> {
    let branch = request_branch(zone, request).map_err(FolderError::Plan)?;
    let key = format!("folders:remake:{branch}");
    let prepared = with_folders_lock(log, &key, wait, || {
        prepare(git, fs, zone, request)
    })?;
    remade.reserve(prepared.len());
    for Prepared { remake, git_dir, tip } in prepared {
        let branch = attempt_branch(zone, request, remake.k).map_err(FolderError::Plan)?;
        let folder = &remake.folder;
        let folder_key = format!("folder:remake:{}", git_dir.display());
        with_folder_record(log, fs, folder, &git_dir, &folder_key, wait, |read| {
            let cone = folder_cone(git, &remake, &read.record)?;
            git.set_index(folder, &remake.tree).map_err(FolderError::Git)?;
            if !cone.is_empty() {
                git.sparse_add(folder, &cone).map_err(FolderError::Git)?;
            }
            Ok(())
        })?;
        with_folders_lock(log, &key, wait, || {
            make_branch(git, log, actor, &branch, &tip)
        })?;
        remade.push(remake.folder);
    }
    Ok(())
}

fn prepare<G: GitRepo + GitRefs + GitFolder + GitObjects + ?Sized>(git: &G, fs: &dyn FileSystem, zone: &str, request: &str) -> Result<Vec<Prepared>, FolderError> {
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
        let record = read_folder_record(fs, &git_dir)?
            .ok_or_else(|| not_a_folder(&remake.folder, "a worktree with no Wuji folder record"))?;
        folder_cone(git, &remake, &record)?;
        checked.push((remake, git_dir));
    }
    checked.into_iter().map(|(remake, git_dir)| {
        let author = authors.iter().find(|(k, _)| *k == remake.k).map(|(_, author)| author);
        let tip = remade_commit(git, zone, request, &remake, author)?;
        Ok(Prepared { remake, git_dir, tip })
    }).collect()
}

fn folder_cone<G: GitFolder + ?Sized>(git: &G, remake: &Remake, record: &FolderRecord) -> Result<Vec<String>, FolderError> {
    let folder = &remake.folder;
    let cone = refill_cone(record)?;
    if is_whole(&cone) {
        return Ok(Vec::new());
    }
    git.sparse_list(folder).map_err(FolderError::Git)?;
    git_cone_at(git, &remake.tree, &cone)
}

fn remade_commit<G: GitObjects + ?Sized>(
    git: &G,
    zone: &str,
    request: &str,
    remake: &Remake,
    author: Option<&Person>,
) -> Result<Oid, FolderError> {
    let parent = git.commit_info(&remake.parent).map_err(FolderError::Git)?;
    let parent_trailers = git
        .trailers(&parent.message)
        .ok()
        .and_then(|pairs| pick_wuji_trailers(&pairs).ok());
    let trailers = remade_trailers(zone, request, parent_trailers.as_ref());
    let message = git
        .with_trailers(&remade_message(request, remake.k), &wuji_trailer_pairs(&trailers))
        .map_err(FolderError::Git)?;
    git.commit_tree(
        &remake.tree,
        std::slice::from_ref(&remake.parent),
        &message,
        author,
        author,
    )
    .map_err(FolderError::Git)
}
