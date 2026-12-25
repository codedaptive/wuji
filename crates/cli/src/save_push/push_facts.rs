use wuji_types::Oid;
use wuji_types::SavedPath;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PushFacts {
    pub saved: Vec<SavedPath>,
    pub commit: Option<Oid>,
    pub remote: Option<String>,
    pub refname: Option<String>,
    pub remote_commit: Option<Oid>,
    pub unsaved: Vec<String>,
    pub kept: Option<String>,
    pub reason: Option<String>,
}
