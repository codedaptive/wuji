use wuji_types::{FolderError, FolderRecord, ListedRecord};

use super::FolderContext;

pub fn folder_record_of(context: &FolderContext) -> Result<&FolderRecord, FolderError> {
    match &context.record {
        ListedRecord::Folder(record) => Ok(record),
        ListedRecord::Checkout(_) => Err(FolderError::CheckoutFolder { path: context.toplevel.clone() }),
    }
}
