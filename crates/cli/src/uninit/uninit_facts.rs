use super::{BranchFact, Unfinished, UnsavedFolder};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UninitFacts {
    pub unsaved: Vec<UnsavedFolder>,
    pub folders_left: Vec<wuji_types::FolderLeft>,
    pub requests: Vec<BranchFact>,
    pub attempts: Vec<BranchFact>,
    pub zones: Vec<BranchFact>,
    pub dropped: Vec<BranchFact>,
    pub kept_checkouts: Vec<BranchFact>,
    pub unfinished: Vec<Unfinished>,
}
