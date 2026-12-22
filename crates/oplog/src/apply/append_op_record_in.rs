use wuji_api::OplogStore;

use super::append_valued_record_in;
use crate::store::{OpRecord, OplogError};

pub fn append_op_record_in(store: OplogStore<'_>, r: &OpRecord) -> Result<(), OplogError> {
    append_valued_record_in(store, r, &[])
}
