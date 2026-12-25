#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreWrite {
    Written,
    NothingToWrite,
    NotReached,
    Stale { refname: String },
    Refused { refname: String, reason: String },
    Failed { git_line: String },
}
