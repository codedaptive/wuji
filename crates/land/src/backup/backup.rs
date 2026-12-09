//! backup: this host's in-flight refs mirrored to `refs/wuji-backup/<host>/` on the remote. It takes no lock: the
//! caller holds `land`. Its push runs inside a remote intent, which recover leaves open, so a recover running
//! meanwhile never closes it; the next backup settles one a killed run left open, from the remote.
//! It never touches the remote's origin or integration branch, nor any ref outside the host's backup namespace.
//! No unit test: it runs git and writes the op log; plan_backup_tests, backup_answer_tests, backup_op_tests,
//! backup_intent_closes_tests and opened_backup_intent_tests cover its decisions. tests/backup_zit.rs covers it in a
//! throwaway repository with a bare remote: a_backup_restores_every_ref_into_a_fresh_store,
//! a_second_backup_pushes_nothing, a_ref_deleted_locally_is_deleted_from_the_backup,
//! refs_outside_the_four_prefixes_are_never_backed_up,
//! a_pushing_backup_logs_an_intent_then_done_and_an_idle_one_logs_nothing,
//! leftover_intent_with_deleted_ref_absent_closes_done_before_next_push,
//! leftover_intent_closes_done_when_the_next_backup_has_nothing_to_push,
//! leftover_intent_with_wrong_remote_value_closes_failed_without_repair_push and
//! recover_leaves_backup_intent_open_until_backup_closes_it_done.

use crate::backup::{
    backup_answer, backup_intent_closes, backup_op, backup_prefix, list_backed_up_refs, opened_backup_intent,
    plan_backup, Backup, BackupError,
};
use crate::squash::LandRefs;
use gitio::{Git, PushRef};
use oplog::{close_intent, host_name, new_op_id, op_label, open_remote_intent, read_marked_log, unix_now, IntentClose};

/// Pushes every local ref under BACKUP_PREFIXES to its backup ref under `refs/wuji-backup/<host>/` on `refs.remote`,
/// `host` being this machine's name (Host when it cannot be read, BadHost when it cannot name a namespace). First, on
/// every run (an idle one too), each land-backup intent of this host left open on `refs.remote` is closed through
/// close_intent from what ls-remote lists (backup_intent_closes): Done when the remote holds every ref it named at its
/// new value, else Failed naming the others; nothing is pushed to repair them. Backups already equal are not pushed; a
/// backup whose local ref is gone is deleted; each set or delete is leased at the backup's listed value, so it moves
/// whatever its history, and one moved meanwhile on the remote is refused (Refused, naming the first). Nothing to push:
/// Backup with no intent written and no push run. Otherwise the push runs inside a remote intent of kind land-backup
/// naming each pushed ref (backup_op), opened with open_remote_intent marked with `refs.remote` (an intent already open
/// or done for its key refuses, nothing pushed: opened_backup_intent), with WUJI_OP set to its id; it is closed Done
/// once the push answered (refusals included), or Failed with no refs and the Git error returned when the push itself
/// failed.
pub fn backup(git: &Git, refs: &LandRefs, actor: &str) -> Result<Backup, BackupError> {
    let host = host_name().map_err(BackupError::Host)?;
    let prefix = backup_prefix(&host)?;
    let local = list_backed_up_refs(git)?;
    let remote = git.ls_remote(&refs.remote, &[]).map_err(BackupError::Git)?;
    let common = git.common_dir().map_err(BackupError::Git)?;
    let records = read_marked_log(&common).map_err(BackupError::Oplog)?.records;
    for (op_id, close) in backup_intent_closes(&records, &host, &refs.remote, &remote) {
        close_intent(&common, &op_id, close).map_err(BackupError::Oplog)?;
    }
    let plan = plan_backup(&prefix, &local, &remote);
    if plan.push.is_empty() {
        return Ok(Backup { pushed: Vec::new(), unchanged: plan.unchanged });
    }
    let push_refs: Vec<PushRef> = plan.push.iter().map(|(_, push_ref)| push_ref.clone()).collect();
    let op = backup_op(&host, new_op_id(), actor, unix_now(), &push_refs)?;
    opened_backup_intent(open_remote_intent(git, &common, &op, &refs.remote).map_err(BackupError::Oplog)?)?;
    // Not atomic: each backup ref is leased on its own, and a refused one is reported while the others still move.
    match git.push_labelled(&refs.remote, &push_refs, Some(&op_label(&op.op_id)), false) {
        Ok(outcomes) => {
            close_intent(&common, &op.op_id, IntentClose::Done).map_err(BackupError::Oplog)?;
            backup_answer(plan, outcomes)
        }
        Err(e) => {
            close_intent(&common, &op.op_id, IntentClose::Failed { refs: Vec::new() }).map_err(BackupError::Oplog)?;
            Err(BackupError::Git(e))
        }
    }
}
