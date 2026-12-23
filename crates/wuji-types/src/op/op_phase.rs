#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpPhase {
    Intent,
    Done,
    Failed,
}
