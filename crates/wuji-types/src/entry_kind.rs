#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Commit,
    Tree,
    Other(String),
}
