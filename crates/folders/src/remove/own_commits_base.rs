use gitio::{Git, Oid};

use crate::make::FolderError;

pub(crate) fn own_commits_base(
    git: &Git,
    record_base: &Oid,
    zone_tip: &Oid,
    tip: &Oid,
) -> Result<Option<Oid>, FolderError> {
    let Some(mb) = git.merge_base(zone_tip, tip).map_err(FolderError::Git)? else {
        return Ok(None);
    };
    if git.is_ancestor(record_base, tip).map_err(FolderError::Git)?
        && !git.is_ancestor(record_base, &mb).map_err(FolderError::Git)?
    {
        return Ok(Some(record_base.clone()));
    }
    Ok(Some(mb))
}
