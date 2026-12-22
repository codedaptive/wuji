use gitio::Oid;
use oplog::OpRecord;

use super::refused::refused;
use super::Restarted;
use crate::FolderError;

pub(super) fn restart_done_check(
    done: OpRecord,
    op_id: &str,
    kept_ref: String,
    zone: &str,
    start: &Oid,
    read_ref: impl FnOnce(&str) -> Result<Option<Oid>, FolderError>,
) -> Result<Restarted, FolderError> {
    match done.moves.as_slice() {
        [kept, moved]
            if done.kind == "folder-restart"
                && kept.refname == kept_ref
                && moved.refname == zone
                && moved.new == *start
                && moved.old.as_ref() == Some(&kept.new) =>
        {
            if done.op_id != op_id && read_ref(&kept_ref)?.as_ref() != Some(&kept.new) {
                return Err(refused(format!("{kept_ref} no longer holds the old tip of this restart")));
            }
            Ok(Restarted {
                old_tip: kept.new.clone(),
                kept_ref,
                new_base: moved.new.clone(),
                op_id: done.op_id,
            })
        }
        _ => Err(refused(format!("operation key {} already names another operation", done.key))),
    }
}
