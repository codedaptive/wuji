use crate::backup::{BackupError, BACKUP_PREFIXES};
use wuji_api::GitRefs;
use wuji_types::Oid;

pub(crate) fn list_backed_up_refs<G: ?Sized + GitRefs>(git: &G) -> Result<Vec<(Oid, String)>, BackupError> {
    let mut refs = Vec::new();
    for prefix in BACKUP_PREFIXES {
        refs.extend(git.list_refs(prefix).map_err(BackupError::Git)?);
    }
    Ok(refs)
}
