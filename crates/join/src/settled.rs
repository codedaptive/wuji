//! Settled: an answer beside the receipt paths settled to reach it. A declaration only; settle_in_tests and
//! replay_commit_tests exercise it.

use std::path::PathBuf;

/// `answer`, and the receipt paths settled to the onto side to reach it, each once, in the order first settled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settled<T> {
    pub answer: T,
    pub settled: Vec<PathBuf>,
}
