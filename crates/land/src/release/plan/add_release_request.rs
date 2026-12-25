use crate::release::policy::ReleaseAsk;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddReleaseRequest {
    pub ask: ReleaseAsk,
    pub from: Option<String>,
    pub from_roles: Vec<(String, String)>,
    pub policy_at: Option<String>,
    pub dry_run: bool,
    pub actor: String,
}
