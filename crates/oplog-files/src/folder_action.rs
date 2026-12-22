#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FolderAction {
    Move,
    BothThere,
    Nothing,
}
