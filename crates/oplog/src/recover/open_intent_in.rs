use super::open_intent_in_lines;
use crate::{OplogError, RefMove};
use wuji_api::OplogStore;

pub fn open_intent_in(store: OplogStore<'_>, op_id: &str) -> Result<Option<Vec<RefMove>>, OplogError> {
    open_intent_in_lines(|visit| store.log.read_back(visit), op_id)
}
