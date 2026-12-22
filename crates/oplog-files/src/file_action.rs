#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileAction {
    Rename,
    LeaveOld,
    Nothing,
}
