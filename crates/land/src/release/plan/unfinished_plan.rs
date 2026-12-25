use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UnfinishedPlan {
    pub op_id: String,
    pub at: u64,
    pub policy_commit: Oid,
    pub remotes: Vec<String>,
    pub starts: Vec<(String, Oid)>,
}
