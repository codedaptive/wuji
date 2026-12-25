use wuji_types::{CheckoutRecord, FolderRecord};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ListedRecord {
    Folder(FolderRecord),
    Checkout(CheckoutRecord),
}
