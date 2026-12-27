use super::StoreIdView;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LineRoleView {
    pub role: String,
    pub name: String,
    pub stores: Vec<StoreIdView>,
}
