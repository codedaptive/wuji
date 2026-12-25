#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderKind {
    Zone,
    Request,
    Attempt(u32),
}
