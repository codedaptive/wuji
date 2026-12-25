use wuji_types::GitError;

use super::RemoteFailure;

impl RemoteFailure {
    pub(crate) fn from_read(remote: &str, error: GitError) -> Self {
        if error.is_unreachable() {
            return RemoteFailure::Unreachable { remote: remote.to_string() };
        }
        RemoteFailure::Git(error)
    }
}
