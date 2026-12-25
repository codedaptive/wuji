use crate::store::{read_marked_log_in, OplogError};
use wuji_api::OplogStore;
use wuji_types::{MarkedRecord, OpRecord};

pub(crate) fn local_records_in(store: OplogStore<'_>) -> Result<Vec<OpRecord>, OplogError> {
    Ok(read_marked_log_in(store)?
        .records
        .into_iter()
        .filter(|m| !is_remote_marked(m))
        .map(|m| m.record)
        .collect())
}

fn is_remote_marked(record: &MarkedRecord) -> bool {
    record.remote.is_some()
}
