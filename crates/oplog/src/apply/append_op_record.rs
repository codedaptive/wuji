//! Appends one record, with no values, to the op log and syncs it to disk, under the log's own lock `oplog`, which
//! it takes itself: a held `oplog` is waited for up to the bound, then refused as OplogError::Lock with nothing
//! written; a dead holder is taken over and the takeover logged before the record.
//! No unit test: it takes a real lock file and appends to the log. Covered by the crate's integration tests, in a
//! throwaway repository (tests/oplog/public_appenders.rs): an append while another holder has `oplog` writes
//! nothing until the holder lets go, then writes the one record; a holder past the bound refuses it as
//! OplogError::Lock naming that holder, with no log written; apply and recover still finish with an intent it
//! left open.

use std::path::Path;

use super::append_valued_record;
use crate::store::{OpRecord, OplogError};

/// append_valued_record with no values, one take of `oplog`: the line written is encode_op_record(r). The caller
/// must not hold `oplog`; an in-crate writer that holds it uses append_marked_record.
pub fn append_op_record(common: &Path, r: &OpRecord) -> Result<(), OplogError> {
    append_valued_record(common, r, &[])
}
