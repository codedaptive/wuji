use super::FolderRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Needed {
    pub record: FolderRecord,
    pub added: Vec<String>,
}
