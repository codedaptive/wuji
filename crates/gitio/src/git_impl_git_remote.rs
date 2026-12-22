use crate::Git;
use wuji_api::GitRemote;
use wuji_types::{FetchRefOutcome, GitError, Oid, OperationLabel, PushOutcome, PushRef};

impl GitRemote for Git {
    fn fetch_ref(&self, remote: &str, src: &str, dst: &str) -> Result<FetchRefOutcome, GitError> {
        Git::fetch_ref(self, remote, src, dst)
    }

    fn ls_remote(&self, remote: &str, patterns: &[String]) -> Result<Vec<(Oid, String)>, GitError> {
        Git::ls_remote(self, remote, patterns)
    }

    fn push_labelled(
        &self, remote: &str, refs: &[PushRef], label: Option<&OperationLabel>, atomic: bool,
    ) -> Result<Vec<PushOutcome>, GitError> {
        Git::push_labelled(self, remote, refs, label, atomic)
    }

    fn remote_push_urls(&self, remote: &str) -> Result<Vec<String>, GitError> {
        Git::remote_push_urls(self, remote)
    }
}
