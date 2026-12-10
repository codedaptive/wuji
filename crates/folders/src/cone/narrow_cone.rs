//! narrow_cone: the paths narrow_waiting sets a folder's cone back to, by the kind of folder its record names.
//! narrow_cone_tests covers it.

use std::path::Path;

use crate::make::{refill_cone, FolderError};
use crate::plan::zone_sparse_paths;
use crate::record::{FolderKind, FolderRecord};

/// For a request record, its work-order and needed paths (refill_cone), the caller's `paths` ignored; for a zone
/// record, the caller's `paths` cleaned by zone_sparse_paths, refused as Plan, where an empty list is git's empty
/// cone (SPEC-folders, "A zone may have no paths"). Either answer holds "." when its paths do. An attempt record is
/// refused as DifferentFolder at `folder`, carrying `record`.
pub(crate) fn narrow_cone(folder: &Path, record: &FolderRecord, paths: &[String]) -> Result<Vec<String>, FolderError> {
    match record.kind {
        FolderKind::Request => refill_cone(record),
        FolderKind::Zone => zone_sparse_paths(paths, &[]).map_err(FolderError::Plan),
        FolderKind::Attempt(_) => Err(FolderError::DifferentFolder {
            path: folder.to_path_buf(),
            existing: record.clone(),
        }),
    }
}
