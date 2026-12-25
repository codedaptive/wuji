#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockStaleness {
    Stale,
    Held,
}
