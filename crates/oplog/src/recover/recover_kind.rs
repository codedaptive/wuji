use wuji_api::OplogStore;



use super::{intents_of_kind, recoverable_intents, settle_intent, settled_or_first_error};
use crate::apply::hold_oplog;
use wuji_types::{OpRecord, OplogError};
use crate::store::read_marked_log_in;

pub(crate) fn recover_kind<G: ?Sized + wuji_api::GitRefs>(git: &G, store: OplogStore<'_>, kind: &str) -> Result<Vec<OpRecord>, OplogError> {
    hold_oplog(store, &format!("recover-{kind}"), || {
        let results = intents_of_kind(recoverable_intents(&read_marked_log_in(store)?.records), kind)
            .iter()
            .map(|intent| settle_intent(git, store, intent))
            .collect();
        settled_or_first_error(results)
    })
}
