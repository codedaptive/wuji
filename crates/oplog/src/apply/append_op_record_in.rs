use wuji_api::OplogStore;

use super::append_valued_record_in;
use wuji_types::OpRecord;
use crate::store::OplogError;

pub fn append_op_record_in(store: OplogStore<'_>, r: &OpRecord) -> Result<(), OplogError> {
    append_valued_record_in(store, r, &[])
}
