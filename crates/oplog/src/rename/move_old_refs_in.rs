use wuji_api::OplogStore;

use wuji_types::{GitError, Oid};

use super::{
    rename_ref_moves, rename_refs_op, RenameError, OLD_BACKUP_REFS, OLD_REFS,
    RENAME_REFS_KIND,
};
use crate::apply::{apply_in, new_op_id_in, with_lock_in, ApplyOutcome, HeldLockError};
use crate::locks::{LockName};
use crate::recover::recover_kind;
use crate::store::{unix_seconds, OplogError};

pub fn move_old_refs_in<G: ?Sized + wuji_api::GitRefs>(
    git: &G,
    store: OplogStore<'_>,
    actor: &str,
    old_folder_left: Option<std::path::PathBuf>,
) -> Result<Option<ApplyOutcome>, RenameError> {
    if list_old_refs(git).map_err(|e| RenameError::Oplog(OplogError::Git(e)))?.is_empty() {
        return Ok(None);
    }
    if let Some(old) = old_folder_left {
        return Err(RenameError::FolderNotMoved { old });
    }
    with_lock_in(git, store, &LockName::Rename, "rename-refs", || {
        recover_kind(git, store, RENAME_REFS_KIND)?;
        let refs = list_old_refs(git).map_err(OplogError::Git)?;
        if refs.is_empty() {
            return Ok(None);
        }
        let op = rename_refs_op(rename_ref_moves(&refs)?, new_op_id_in(store), unix_seconds(store), actor);
        apply_in(git, store, &op).map(Some)
    })
    .map_err(|e| match e {
        HeldLockError::Lock(e) => RenameError::Lock(e),
        HeldLockError::Oplog(e) | HeldLockError::Work(e) => RenameError::Oplog(e),
    })
}

fn list_old_refs<G: ?Sized + wuji_api::GitRefs>(git: &G) -> Result<Vec<(Oid, String)>, GitError> {
    let mut refs = git.list_refs(OLD_REFS)?;
    refs.extend(git.list_refs(OLD_BACKUP_REFS)?);
    Ok(refs)
}
