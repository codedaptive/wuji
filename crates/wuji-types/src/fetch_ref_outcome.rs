#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FetchRefOutcome {
    Fetched,
    MissingSource,
}
