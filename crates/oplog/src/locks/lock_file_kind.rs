#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LockFileKind {
    Lock,
    Takeover,
    Reap,
    Ticket,
}
