use crate::GitRefs;
use wuji_types::{GitError, Oid, OLD_BACKUP_REFS, OLD_REFS};

pub fn list_old_refs<G: ?Sized + GitRefs>(git: &G) -> Result<Vec<(Oid, String)>, GitError> {
    let mut refs = git.list_refs(OLD_REFS)?;
    refs.extend(git.list_refs(OLD_BACKUP_REFS)?);
    Ok(refs)
}
