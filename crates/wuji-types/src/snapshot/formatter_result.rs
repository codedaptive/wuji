use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormatterResult {
    Formatted,
    Failed { code: Option<i32>, stderr: String },
    SpawnFailed { error: String },
    TimedOut { limit: Duration, stderr: String },
}
