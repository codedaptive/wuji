#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Relation {
    Same,
    Ahead,
    Behind,
    Diverged,
    Unknown,
}
