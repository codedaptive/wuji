#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FormatterEnd {
    Exited,
    ExitedPipeHeld,
    TimedOut,
}
