use super::LineRoleView;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LineView {
    pub version: String,
    pub whole: bool,
    pub roles: Vec<LineRoleView>,
}
