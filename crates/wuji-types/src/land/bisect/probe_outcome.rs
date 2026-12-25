use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeOutcome {
    Passed,
    Failed { code: Option<i32> },
    TimedOut { limit: Duration },
}
