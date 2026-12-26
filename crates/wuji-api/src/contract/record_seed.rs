use wuji_types::{CheckoutRecord, FolderRecord};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordSeed {
    Missing,
    Folder(FolderRecord),
    Checkout(CheckoutRecord),
    Undecodable,
}
