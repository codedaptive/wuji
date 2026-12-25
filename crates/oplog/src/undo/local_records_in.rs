use crate::store::read_marked_log_in;
use wuji_api::OplogStore;
use wuji_types::{OpRecord, OplogError};

pub(crate) fn local_records_in(store: OplogStore<'_>) -> Result<Vec<OpRecord>, OplogError> {
    Ok(read_marked_log_in(store)?
        .records
        .into_iter()
        .filter(|m| !m.is_remote_marked())
        .map(|m| m.record)
        .collect())
}
