#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Joined {
    Contained,
    ByContent,
    Merged,
}
