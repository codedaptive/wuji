use wuji_api::OplogStore;
use wuji_types::{OpRecord, OplogError};
use crate::store::encode_marked_record;

pub(crate) fn append_marked_record(
    store: OplogStore<'_>,
    r: &OpRecord,
    values: &[(String, String)],
    remote: Option<&str>,
) -> Result<(), OplogError> {
    store.log.append(encode_marked_record(r, values, remote).as_bytes())
}
