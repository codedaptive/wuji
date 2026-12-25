use crate::{apply_core::apply_core, recover::recover, LogMemory};
use wuji_api::{GitHistory, GitRefs, LogOps};
use wuji_types::{
    rename_ref_moves, rename_refs_op, ApplyOutcome, GitError, HeldLockError, LockName, Oid,
    OplogError, RenameError, OLD_BACKUP_REFS, OLD_REFS, RENAME_REFS_KIND,
};

pub(crate) fn move_old_refs<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, actor: &str,
) -> Result<Option<ApplyOutcome>, RenameError> {
    if list_old_refs(log.git).map_err(|e| RenameError::Oplog(OplogError::Git(e)))?.is_empty() {
        return Ok(None);
    }
    if let Some(old) = log.lock().old_folder.clone() {
        return Err(RenameError::FolderNotMoved { old });
    }
    log.with_lock(&LockName::Rename, "rename-refs", || {
        recover(log, Some(RENAME_REFS_KIND)).map_err(|stop| stop.error)?;
        let refs = list_old_refs(log.git).map_err(OplogError::Git)?;
        if refs.is_empty() {
            return Ok(None);
        }
        let op = rename_refs_op(rename_ref_moves(&refs)?, log.new_op_id(), log.unix_now(), actor);
        apply_core(log, "move_old_refs", &op, &[], &[], || Ok(())).map(|v| Some(v.outcome))
    })
    .map_err(|e| match e {
        HeldLockError::Lock(e) => RenameError::Lock(e),
        HeldLockError::Oplog(e) | HeldLockError::Work(e) => RenameError::Oplog(e),
    })
}

fn list_old_refs<G: ?Sized + GitRefs>(git: &G) -> Result<Vec<(Oid, String)>, GitError> {
    let mut refs = git.list_refs(OLD_REFS)?;
    refs.extend(git.list_refs(OLD_BACKUP_REFS)?);
    Ok(refs)
}
