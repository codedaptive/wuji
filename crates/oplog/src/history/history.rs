use std::path::Path;
use wuji_types::OpRecord;
use crate::{OplogError, HistoryFilter};

pub fn history(common: &Path, f: &HistoryFilter) -> Result<Vec<OpRecord>, OplogError> {
    super::history_in(oplog_files::Files::at(common).store(), f)
}
