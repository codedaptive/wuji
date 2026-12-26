use std::path::Path;

use wuji_types::{FolderError, RecordedBase};

use super::unreadable::unreadable;
use super::FolderRecordsStandIn;
use crate::request_base::StoredRecord;

pub(super) fn read_recorded_base(
    records: &FolderRecordsStandIn,
    git_dir: &Path,
) -> Result<Option<RecordedBase>, FolderError> {
    match &*records.stored.borrow() {
        StoredRecord::Folder(record, partners) => {
            Ok(Some(RecordedBase { base: record.base.clone(), partners: partners.clone() }))
        }
        StoredRecord::Missing
        | StoredRecord::Checkout(_)
        | StoredRecord::Unreadable { names_checkout: true, .. } => Ok(None),
        StoredRecord::Unreadable { error, .. } => Err(unreadable(git_dir, error)),
    }
}
