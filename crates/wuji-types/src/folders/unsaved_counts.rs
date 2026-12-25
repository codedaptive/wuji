#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UnsavedCounts {
    pub tracked: u64,
    pub untracked: u64,
}
