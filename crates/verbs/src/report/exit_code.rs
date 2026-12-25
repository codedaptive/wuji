#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitCode {
    Done = 0,
    Conflict = 1,
    Usage = 2,
    Refused = 3,
    Busy = 4,
    Failure = 5,
}
