use super::FsEntryKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryFacts {
    pub kind: FsEntryKind,
    pub len: u64,
    pub target: Option<std::path::PathBuf>,
}
