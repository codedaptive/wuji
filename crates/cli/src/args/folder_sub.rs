#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderSub {
    Zone,
    Restart,
    Request,
    Remove,
    Refresh,
    Attempts,
    Keep,
    Drop,
    Release,
    Widen,
    Narrow,
}
