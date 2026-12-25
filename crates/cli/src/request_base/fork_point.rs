use wuji_system::System;
use std::path::Path;

use folders::{read_recorded_base, FolderKind, FolderRecord};
use gitio::Git;
use wuji_types::{GitError, Oid};

/// Where the request at `tip` forks from `zone`: set_fork_point's recorded base for its `folder` (its record and git
/// dir) when it gives one, else the merge base of `tip` and the zone tip. `zone_tip` is called only for that merge
/// base, so a caller may read the zone tip lazily; its error is returned as it is. No merge base is
/// `no_fork(None)`, a failed merge base `no_fork(Some(error))`: each caller words both. A failed read of the recorded
/// base is its error text.
pub(crate) fn fork_point(
    git: &Git,
    folder: Option<(&FolderRecord, &Path)>,
    zone: &str,
    tip: &Oid,
    zone_tip: impl FnOnce() -> Result<Oid, String>,
    no_fork: impl FnOnce(Option<GitError>) -> String,
) -> Result<Oid, String> {
    if let Some((record, git_dir)) = folder {
        if let Some(base) = set_fork_point(git, git_dir, record, zone, tip)? {
            return Ok(base);
        }
    }
    match git.merge_base(tip, &zone_tip()?) {
        Ok(Some(base)) => Ok(base),
        Ok(None) => Err(no_fork(None)),
        Err(error) => Err(no_fork(Some(error))),
    }
}

fn set_fork_point(
    git: &Git,
    git_dir: &Path,
    record: &FolderRecord,
    zone: &str,
    tip: &Oid,
) -> Result<Option<Oid>, String> {
    if record.kind != FolderKind::Request || record.zone != zone {
        return Ok(None);
    }
    let Some(recorded) = read_recorded_base(&System, git_dir)
        .map_err(|error| error.to_string())?
        .filter(|recorded| !recorded.partners.is_empty())
    else {
        return Ok(None);
    };
    Ok(git.is_ancestor(&recorded.base, tip).map_err(|error| error.to_string())?.then_some(recorded.base))
}
