#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FullVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}
