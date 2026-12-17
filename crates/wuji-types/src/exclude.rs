#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exclude {
    Folder(String),
    Path(String),
}
