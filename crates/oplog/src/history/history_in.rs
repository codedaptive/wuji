use wuji_api::OplogStore;

use super::filter_history;
use wuji_types::{HistoryFilter, OpRecord, OplogError};
use crate::store::read_op_log_in;

pub fn history_in(store: OplogStore<'_>, f: &HistoryFilter) -> Result<Vec<OpRecord>, OplogError> {
    let log = read_op_log_in(store)?;
    Ok(filter_history(&log.records, f).into_iter().cloned().collect())
}
