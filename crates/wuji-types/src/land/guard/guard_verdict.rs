#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuardVerdict {
    Allow,
    Refuse { why: String, owner: String, next: String },
}
