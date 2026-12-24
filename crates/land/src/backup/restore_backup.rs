use crate::backup::{
    backup_prefix, list_backed_up_refs, restore_applied, restore_op, restore_plan, restored_after_fetch,
    BackupError, Restored,
};
use crate::squash::LandRefs;
use wuji_api::{GitRefs, GitRemote, LogOps};
use wuji_types::{FetchRefOutcome, Oid};

pub fn restore_backup<G: ?Sized + GitRefs + GitRemote, L: ?Sized + LogOps>(
    git: &G, log: &L, refs: &LandRefs, host: &str, actor: &str,
) -> Result<Vec<Restored>, BackupError> {
    let prefix = backup_prefix(host)?;
    let remote = git.ls_remote(&refs.remote, &[]).map_err(BackupError::Git)?;
    let mut created: Vec<(String, Oid)> = Vec::new();
    let mut restored = Vec::new();
    for (backup, entry) in restore_plan(&prefix, &remote, &list_backed_up_refs(git)?) {
        restored.push(match entry {
            Restored::Created { refname, .. } => fetched(git, &refs.remote, &backup, refname)?,
            other => other,
        });
        if let Some(Restored::Created { refname, oid }) = restored.last() {
            created.push((refname.clone(), oid.clone()));
        }
    }
    if !created.is_empty() {
        restore_applied(log.apply(&restore_op(host, &created, log.new_op_id(), actor, log.unix_now())))?;
    }
    Ok(restored)
}

fn fetched<G: ?Sized + GitRefs + GitRemote>(
    git: &G, remote: &str, backup: &str, refname: String,
) -> Result<Restored, BackupError> {
    let outcome = git.fetch_ref(remote, backup, backup).map_err(BackupError::Git)?;
    let copy = match outcome {
        FetchRefOutcome::Fetched => git.read_ref(backup).map_err(BackupError::Git)?,
        FetchRefOutcome::MissingSource => None,
    };
    Ok(restored_after_fetch(refname, outcome, copy))
}
