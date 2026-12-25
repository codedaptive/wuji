use super::{CheckoutRecord, FolderRecord};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListedRecord {
    Folder(FolderRecord),
    Checkout(CheckoutRecord),
}
