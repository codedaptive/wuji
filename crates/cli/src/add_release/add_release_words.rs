use land::ReleaseAsk;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AddReleaseWords {
    pub ask: ReleaseAsk,
    pub from: Option<String>,
    pub role_froms: Vec<(String, String)>,
    pub policy_at: Option<String>,
    pub dry_run: bool,
}
