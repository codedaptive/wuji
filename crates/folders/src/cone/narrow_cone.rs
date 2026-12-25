use std::path::Path;

use crate::make::refill_cone;
use wuji_types::{sparse_paths, FolderError, FolderKind, ListedRecord};
use crate::plan::zone_sparse_paths;

pub(crate) fn narrow_cone(folder: &Path, record: &ListedRecord, paths: &[String]) -> Result<Vec<String>, FolderError> {
    let record = match record {
        ListedRecord::Checkout(checkout) => return sparse_paths(&checkout.paths, &[]).map_err(FolderError::Plan),
        ListedRecord::Folder(record) => record,
    };
    match record.kind {
        FolderKind::Request => refill_cone(record),
        FolderKind::Zone => zone_sparse_paths(paths, &[]).map_err(FolderError::Plan),
        FolderKind::Attempt(_) => Err(FolderError::DifferentFolder {
            path: folder.to_path_buf(),
            existing: record.clone(),
        }),
    }
}
