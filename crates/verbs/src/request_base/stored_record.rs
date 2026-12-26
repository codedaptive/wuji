use wuji_types::{CheckoutRecord, FolderRecord, RecordError, RequestPartner};

#[derive(Debug, Clone)]
pub enum StoredRecord {
    Missing,
    Folder(FolderRecord, Vec<RequestPartner>),
    Checkout(CheckoutRecord),
    Unreadable { error: RecordError, names_checkout: bool },
}
