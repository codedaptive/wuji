use wuji_api::GitHistory;
use wuji_types::Oid;

use crate::make::FolderError;

pub(crate) fn own_commits_base<G: GitHistory + ?Sized>(
    git: &G,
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
