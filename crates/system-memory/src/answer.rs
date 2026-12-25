#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Exited { code: Option<i32>, stderr: Vec<u8> },
    TimedOut { stderr: Vec<u8> },
    Signal(i32),
}
