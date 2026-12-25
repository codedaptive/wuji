use crate::git_fetch_ref::git_fetch_ref;
use crate::git_ls_remote::git_ls_remote;
use crate::git_push_labelled::git_push_labelled;
use crate::git_remote_push_urls::git_remote_push_urls;
use crate::Git;
use wuji_api::GitRemote;
use wuji_types::{FetchRefOutcome, GitError, Oid, OperationLabel, PushOutcome, PushRef};

impl GitRemote for Git {
    fn fetch_ref(&self, remote: &str, src: &str, dst: &str) -> Result<FetchRefOutcome, GitError> {
        git_fetch_ref(self, remote, src, dst)
    }

    fn ls_remote(&self, remote: &str, patterns: &[String]) -> Result<Vec<(Oid, String)>, GitError> {
        git_ls_remote(self, remote, patterns)
    }

    fn push_labelled(
        &self, remote: &str, refs: &[PushRef], label: Option<&OperationLabel>, atomic: bool,
    ) -> Result<Vec<PushOutcome>, GitError> {
        git_push_labelled(self, remote, refs, label, atomic)
    }

    fn remote_push_urls(&self, remote: &str) -> Result<Vec<String>, GitError> {
        git_remote_push_urls(self, remote)
    }
}
