use std::path::Path;
use wuji_types::{HistoryFilter, OpRecord, OplogError};

pub fn history(common: &Path, f: &HistoryFilter) -> Result<Vec<OpRecord>, OplogError> {
    super::history_in(oplog_files::Files::at(common).store(), f)
}
