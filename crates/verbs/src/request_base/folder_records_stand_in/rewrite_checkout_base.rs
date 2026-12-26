use std::path::Path;

use wuji_types::{CheckoutRecord, FolderError, Oid};

use super::unreadable::unreadable;
use super::FolderRecordsStandIn;
use crate::request_base::StoredRecord;

pub(super) fn rewrite_checkout_base(
    records: &FolderRecordsStandIn,
    folder: &Path,
    base: &Oid,
) -> Result<CheckoutRecord, FolderError> {
    if let Some(error) = &records.rewrite_failure {
        return Err(FolderError::Git(error.clone()));
    }
    match &mut *records.stored.borrow_mut() {
        StoredRecord::Checkout(record) => {
            record.base = base.clone();
            Ok(record.clone())
        }
        StoredRecord::Folder(record, _) => {
            Err(FolderError::DifferentFolder { path: folder.to_path_buf(), existing: record.clone() })
        }
        StoredRecord::Missing => Err(FolderError::NotAFolder {
            path: folder.to_path_buf(),
            reason: "a worktree with no Wuji checkout record".into(),
        }),
        StoredRecord::Unreadable { error, .. } => Err(unreadable(&records.git_dir, error)),
    }
}
