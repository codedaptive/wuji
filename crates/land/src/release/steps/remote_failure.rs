use wuji_types::GitError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RemoteFailure {
    Unreachable { remote: String },
    Git(GitError),
}
