use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedBranch {
    pub role: String,
    pub branch: String,
    pub start: Oid,
}
