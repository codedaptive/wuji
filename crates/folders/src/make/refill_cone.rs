//! The cone a repeat fills an existing folder with, from its record.

use super::FolderError;
use crate::plan::{sparse_paths, zone_sparse_paths};
use crate::record::{FolderKind, FolderRecord};

/// The record's work-order and needed paths as one cone: their union, cleaned, sorted and deduplicated. A zone
/// folder's record goes through zone_sparse_paths, so no paths is the empty cone (the top-level files only); a
/// request or attempt folder's goes through sparse_paths, which refuses an empty list as Plan. A record with a bad
/// path is refused as Plan. A record holding "." keeps it: the folder is whole.
pub(crate) fn refill_cone(record: &FolderRecord) -> Result<Vec<String>, FolderError> {
    let cone = match record.kind {
        FolderKind::Zone => zone_sparse_paths(&record.work_order_paths, &record.needed_paths),
        _ => sparse_paths(&record.work_order_paths, &record.needed_paths),
    };
    cone.map_err(FolderError::Plan)
}
