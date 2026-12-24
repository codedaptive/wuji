use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommitFilesAnswer {
    Committed { commit: Oid },
    Same,
}
