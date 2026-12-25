#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderSub {
    New,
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
