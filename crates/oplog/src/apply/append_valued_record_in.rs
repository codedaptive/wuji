use wuji_api::OplogStore;

use super::hold_oplog;
use wuji_types::OpRecord;
use crate::store::{append_marked_record, OplogError};

pub fn append_valued_record_in(
    store: OplogStore<'_>,
    r: &OpRecord,
    values: &[(String, String)],
) -> Result<(), OplogError> {
    hold_oplog(store, &r.key, || append_marked_record(store, r, values, None))
}
