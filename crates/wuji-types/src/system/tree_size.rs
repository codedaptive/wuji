#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeSize {
    pub bytes: u64,
    pub newest: Option<u64>,
}
