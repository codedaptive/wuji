#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RunEnding {
    Opened,
    AlreadyOpen,
    Refused,
    DryRun,
    Stopped,
}
