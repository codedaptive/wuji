use super::LineView;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReleasesView {
    pub policy_commit: String,
    pub lines: Vec<LineView>,
}
