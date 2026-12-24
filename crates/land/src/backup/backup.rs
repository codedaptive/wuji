use crate::backup::{
    backup_answer, backup_intent_closes, backup_op, backup_prefix, list_backed_up_refs, opened_backup_intent,
    plan_backup, Backup, BackupError,
};
use crate::squash::LandRefs;
use wuji_api::{GitRefs, GitRemote, LogOps};
use wuji_types::{op_label, IntentClose, PushRef};

pub fn backup<G: ?Sized + GitRefs + GitRemote, L: ?Sized + LogOps>(
    git: &G, log: &L, refs: &LandRefs, actor: &str,
) -> Result<Backup, BackupError> {
    let host = log.host_name().map_err(BackupError::Host)?;
    let prefix = backup_prefix(&host)?;
    let local = list_backed_up_refs(git)?;
    let remote = git.ls_remote(&refs.remote, &[]).map_err(BackupError::Git)?;
    let records = log.read_marked_log().map_err(BackupError::Oplog)?.records;
    for (op_id, close) in backup_intent_closes(&records, &host, &refs.remote, &remote) {
        log.close_intent(&op_id, close).map_err(BackupError::Oplog)?;
    }
    let plan = plan_backup(&prefix, &local, &remote);
    if plan.push.is_empty() {
        return Ok(Backup { pushed: Vec::new(), unchanged: plan.unchanged });
    }
    let push_refs: Vec<PushRef> = plan.push.iter().map(|(_, push_ref)| push_ref.clone()).collect();
    let op = backup_op(&host, log.new_op_id(), actor, log.unix_now(), &push_refs)?;
    opened_backup_intent(log.open_remote_intent(&op, &refs.remote).map_err(BackupError::Oplog)?)?;
    match git.push_labelled(&refs.remote, &push_refs, Some(&op_label(&op.op_id)), false) {
        Ok(outcomes) => {
            log.close_intent(&op.op_id, IntentClose::Done).map_err(BackupError::Oplog)?;
            backup_answer(plan, outcomes)
        }
        Err(e) => {
            log.close_intent(&op.op_id, IntentClose::Failed { refs: Vec::new() }).map_err(BackupError::Oplog)?;
            Err(BackupError::Git(e))
        }
    }
}
