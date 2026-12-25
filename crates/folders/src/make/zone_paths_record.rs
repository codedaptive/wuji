use std::path::Path;

use wuji_types::{FolderError, FolderKind, FolderRecord};

/// `existing` with its work-order paths replaced by `cone` (already cleaned by sparse_paths) and its needed paths
/// cleared, since the new list is the zone's whole set; kind, zone, request, base and parent are kept. Refuses
/// any record but a zone folder's as DifferentFolder at `folder`, carrying `existing`.
pub(crate) fn zone_paths_record(
    folder: &Path,
    existing: &FolderRecord,
    cone: &[String],
) -> Result<FolderRecord, FolderError> {
    if existing.kind != FolderKind::Zone {
        return Err(FolderError::DifferentFolder {
            path: folder.to_path_buf(),
            existing: existing.clone(),
        });
    }
    Ok(FolderRecord {
        work_order_paths: cone.to_vec(),
        needed_paths: Vec::new(),
        ..existing.clone()
    })
}
