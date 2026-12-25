use super::{recoverable_intents, settle_intent};
use crate::apply::hold_oplog;
use crate::store::read_marked_log_in;
use wuji_api::OplogStore;
use wuji_types::{OpRecord, RecoverStopped, ValuedRecord};

pub(crate) fn recover_fold<G: ?Sized + wuji_api::GitRefs>(
    git: &G,
    store: OplogStore<'_>,
    hold_key: &str,
    keep: impl FnOnce(Vec<ValuedRecord>) -> Vec<ValuedRecord>,
) -> Result<Vec<OpRecord>, RecoverStopped> {
    let mut settled = Vec::new();
    let held = hold_oplog(store, hold_key, || {
        let intents = keep(recoverable_intents(&read_marked_log_in(store)?.records));
        settled.extend(intents.iter().map(|intent| settle_intent(git, store, intent)));
        Ok(())
    });
    let mut closed = Vec::new();
    let mut first_error = None;
    for result in settled {
        match result {
            Ok(record) => closed.push(record),
            Err(error) => {
                first_error.get_or_insert(error);
            }
        }
    }
    match first_error.or(held.err()) {
        None => Ok(closed),
        Some(error) => Err(RecoverStopped { closed, error }),
    }
}
