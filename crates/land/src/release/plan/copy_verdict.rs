#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CopyVerdict {
    Create,
    Present,
    Stale,
    Divergent,
    Unknown,
}
