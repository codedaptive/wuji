use std::path::Path;

use wuji_api::{FoldersOps, GitHistory};
use wuji_types::{FolderKind, FolderRecord, GitError, Oid};

pub fn fork_point<G, F>(
    git: &G,
    folders: &F,
    folder: Option<(&FolderRecord, &Path)>,
    zone: &str,
    tip: &Oid,
    zone_tip: impl FnOnce() -> Result<Oid, String>,
    no_fork: impl FnOnce(Option<GitError>) -> String,
) -> Result<Oid, String>
where
    G: GitHistory + ?Sized,
    F: FoldersOps + ?Sized,
{
    if let Some((record, git_dir)) = folder {
        if let Some(base) = set_fork_point(git, folders, git_dir, record, zone, tip)? {
            return Ok(base);
        }
    }
    match git.merge_base(tip, &zone_tip()?) {
        Ok(Some(base)) => Ok(base),
        Ok(None) => Err(no_fork(None)),
        Err(error) => Err(no_fork(Some(error))),
    }
}

fn set_fork_point<G, F>(
    git: &G,
    folders: &F,
    git_dir: &Path,
    record: &FolderRecord,
    zone: &str,
    tip: &Oid,
) -> Result<Option<Oid>, String>
where
    G: GitHistory + ?Sized,
    F: FoldersOps + ?Sized,
{
    if record.kind != FolderKind::Request || record.zone != zone {
        return Ok(None);
    }
    let Some(recorded) = folders
        .read_recorded_base(git_dir)
        .map_err(|error| error.to_string())?
        .filter(|recorded| !recorded.partners.is_empty())
    else {
        return Ok(None);
    };
    Ok(git.is_ancestor(&recorded.base, tip).map_err(|error| error.to_string())?.then_some(recorded.base))
}
