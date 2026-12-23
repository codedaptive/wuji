use wuji_api::OplogStore;

use super::{filter_history, HistoryFilter};
use wuji_types::OpRecord;
use crate::store::{read_op_log_in, OplogError};

pub fn history_in(store: OplogStore<'_>, f: &HistoryFilter) -> Result<Vec<OpRecord>, OplogError> {
    let log = read_op_log_in(store)?;
    Ok(filter_history(&log.records, f).into_iter().cloned().collect())
}
