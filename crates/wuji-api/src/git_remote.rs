use wuji_types::{FetchRefOutcome, GitError, Oid, OperationLabel, PushOutcome, PushRef};

pub trait GitRemote {
    fn fetch_ref(&self, remote: &str, src: &str, dst: &str) -> Result<FetchRefOutcome, GitError>;
    fn ls_remote(&self, remote: &str, patterns: &[String]) -> Result<Vec<(Oid, String)>, GitError>;
    fn push_labelled(
        &self, remote: &str, refs: &[PushRef], label: Option<&OperationLabel>, atomic: bool,
    ) -> Result<Vec<PushOutcome>, GitError>;
    fn remote_push_urls(&self, remote: &str) -> Result<Vec<String>, GitError>;
}
