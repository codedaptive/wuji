use crate::{GitError, Oid, PatchId};

impl PatchId {
    pub fn parse(s: &str) -> Result<PatchId, GitError> {
        Oid::parse(s).map(|oid| PatchId(oid.0)).map_err(|_| {
            GitError::refusal(Vec::new(), format!("not a patch id (40 or 64 lowercase hex chars): {s:?}"))
        })
    }
}
