use std::path::Path;

use wuji_types::{CheckoutRecord, FolderError};

use super::unreadable::unreadable;
use super::FolderRecordsStandIn;
use crate::request_base::StoredRecord;

pub(super) fn read_checkout_record(
    records: &FolderRecordsStandIn,
    git_dir: &Path,
) -> Result<Option<CheckoutRecord>, FolderError> {
    match &*records.stored.borrow() {
        StoredRecord::Checkout(record) => Ok(Some(record.clone())),
        StoredRecord::Missing
        | StoredRecord::Folder(..)
        | StoredRecord::Unreadable { names_checkout: false, .. } => Ok(None),
        StoredRecord::Unreadable { error, .. } => Err(unreadable(git_dir, error)),
    }
}
