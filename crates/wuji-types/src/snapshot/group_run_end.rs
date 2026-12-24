use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupRunEnd {
    Exited { code: Option<i32>, stderr: String },
    TimedOut { limit: Duration, stderr: String },
    SpawnFailed { error: String },
}
