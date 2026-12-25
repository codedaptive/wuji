#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum VersionSource {
    Tags { tag: String },
    File { path: String, key: String },
}
