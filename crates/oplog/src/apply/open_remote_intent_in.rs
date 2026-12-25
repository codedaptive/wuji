use wuji_api::OplogStore;
use super::hold_oplog;
use wuji_types::{
    check_ref_names, remote_intent_verdict, MarkedRecord, Op, OplogError, RemoteIntentOutcome,
};
use crate::store::{append_marked_record, intent_record, read_marked_log_in};

pub fn open_remote_intent_in<G: ?Sized + wuji_api::GitRefs>(
    git: &G,
    store: OplogStore<'_>,
    op: &Op,
    remote: &str,
) -> Result<RemoteIntentOutcome, OplogError> {
    hold_oplog(store, &op.key, || {
        if let Some(outcome) = remote_intent_verdict(&read_marked_log_in(store)?.records, &op.key) {
            return Ok(outcome);
        }
        check_ref_names(&op.moves, |r| git.check_ref_format(r))?;
        let intent = intent_record(op);
        append_marked_record(store, &intent, &[], Some(remote))?;
        Ok(RemoteIntentOutcome::Opened(MarkedRecord {
            record: intent,
            values: vec![],
            remote: Some(remote.to_string()),
        }))
    })
}
