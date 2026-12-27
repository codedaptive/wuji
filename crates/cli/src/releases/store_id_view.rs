#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoreIdView {
    pub store: String,
    pub id: Option<String>,
}
