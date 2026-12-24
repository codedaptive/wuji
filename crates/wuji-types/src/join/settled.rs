use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settled<T> {
    pub answer: T,
    pub settled: Vec<PathBuf>,
}
