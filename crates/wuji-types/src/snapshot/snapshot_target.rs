#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotTarget {
    pub zone: String,
    pub request: String,
    pub attempt: Option<u32>,
    pub actor: String,
}
