#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineHunk {
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
}
