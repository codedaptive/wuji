use super::{BranchFact, Unfinished, UnsavedFolder};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UninitFacts {
    pub unsaved: Vec<UnsavedFolder>,
    pub folders_left: Vec<folders::FolderLeft>,
    pub requests: Vec<BranchFact>,
    pub attempts: Vec<BranchFact>,
    pub zones: Vec<BranchFact>,
    pub dropped: Vec<BranchFact>,
    pub unfinished: Vec<Unfinished>,
}
