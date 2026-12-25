#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PushVerdict {
    Done { created: Vec<String> },
    Stale { refname: String },
    Refused { refname: String, reason: String },
    AtomicOnly { git_line: String },
    Mismatch,
}
