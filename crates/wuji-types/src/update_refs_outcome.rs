#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateRefsOutcome {
    Updated,
    Stale { refname: String },
}
