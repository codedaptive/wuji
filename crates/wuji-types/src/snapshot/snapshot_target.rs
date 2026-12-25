#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SnapshotTarget {
    Request { zone: String, request: String, attempt: Option<u32>, actor: String },
    Checkout { branch: String, actor: String },
}
