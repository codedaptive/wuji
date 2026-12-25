#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseStore {
    Local,
    Remote(String),
}
