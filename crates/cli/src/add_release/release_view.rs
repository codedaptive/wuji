use super::{CreatedView, ReleaseOutcome, RoleView, StoreView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReleaseView {
    pub actor: String,
    pub outcome: ReleaseOutcome,
    pub version: Option<String>,
    pub policy_commit: Option<String>,
    pub roles: Vec<RoleView>,
    pub stores: Vec<StoreView>,
    pub created: Vec<CreatedView>,
    pub line_whole_at_read: bool,
    pub guarded_on: Vec<String>,
    pub reason: Option<String>,
    pub said: Vec<String>,
    pub other_pushes: Vec<(ReleaseOutcome, [String; 2])>,
    pub next: Option<String>,
    pub policy_note: Option<String>,
}
