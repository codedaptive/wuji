use wuji_api::GitObjects;
use wuji_types::{FolderError, Oid};

pub(crate) fn gone_snapshot_differs<G: GitObjects + ?Sized>(git: &G, gone: bool, snap: Option<&Oid>, tip: &Oid) -> Result<bool, FolderError> {
    let Some(snap) = snap.filter(|_| gone) else {
        return Ok(false);
    };
    Ok(git.tree_of(snap).map_err(FolderError::Git)? != git.tree_of(tip).map_err(FolderError::Git)?)
}
