use std::time::Duration;

#[derive(Debug)]
pub enum ChildExit {
    Exited { code: Option<i32>, stderr: Vec<u8> },
    TimedOut { limit: Duration, stderr: Vec<u8> },
}
