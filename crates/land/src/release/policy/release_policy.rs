use super::{LineBranch, VersionSource};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReleasePolicy {
    pub(crate) version_source: VersionSource,
    pub(crate) base: String,
    pub(crate) branches: Vec<LineBranch>,
    pub(crate) remotes: Vec<String>,
}
