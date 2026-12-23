use wuji_api::OplogStore;



use super::{recoverable_intents, settle_intent, settled_or_first_error};
use crate::apply::hold_oplog;
use wuji_types::OpRecord;
use crate::store::{read_marked_log_in, OplogError};

pub fn recover_in<G: ?Sized + wuji_api::GitRefs>(git: &G, store: OplogStore<'_>) -> Result<Vec<OpRecord>, OplogError> {
    hold_oplog(store, "recover", || {
        let results = recoverable_intents(&read_marked_log_in(store)?.records)
            .iter()
            .map(|intent| settle_intent(git, store, intent))
            .collect();
        settled_or_first_error(results)
    })
}
