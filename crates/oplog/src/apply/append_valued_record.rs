//! Appends one record with its values to the op log and syncs it to disk, with no remote mark, under the log's own
//! lock `oplog`, which it takes itself: a held `oplog` is waited for up to the bound, then refused as
//! OplogError::Lock with nothing written; a dead holder is taken over and the takeover logged before the record.
//! No unit test: it takes a real lock file and appends to the log. Covered by the crate's integration tests, in a
//! throwaway repository (tests/oplog/public_appenders.rs): an append while another holder has `oplog` writes
//! nothing until the holder lets go, then writes the one record with its values and leaves no lock file.

use std::path::Path;

use super::hold_oplog;
use crate::store::{append_marked_record, OpRecord, OplogError};

/// Takes `oplog` for `r.key` and appends `r` with `values` (append_marked_record with no mark: the line has no
/// `remote` key). The caller must not hold `oplog`; an in-crate writer that holds it uses append_marked_record.
pub fn append_valued_record(
    common: &Path,
    r: &OpRecord,
    values: &[(String, String)],
) -> Result<(), OplogError> {
    hold_oplog(common, &r.key, || append_marked_record(common, r, values, None))
}
