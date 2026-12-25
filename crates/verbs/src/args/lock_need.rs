#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockNeed {
    NoLock,
    Join,
    Land,
    Folders,
    FromRefs,
    FromFolder,
    Branch,
}
