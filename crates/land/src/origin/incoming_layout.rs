#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IncomingLayout {
    Named,
    ByCommit,
}
