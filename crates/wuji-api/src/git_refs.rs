use wuji_types::{GitError, Oid, OperationLabel, RefUpdate, UpdateRefsOutcome};

pub trait GitRefs {
    fn read_ref(&self, refname: &str) -> Result<Option<Oid>, GitError>;
    fn list_refs(&self, prefix: &str) -> Result<Vec<(Oid, String)>, GitError>;
    fn rev_parse(&self, rev: &str) -> Result<Option<Oid>, GitError>;
    fn check_ref_format(&self, refname: &str) -> Result<bool, GitError>;
    fn update_refs(&self, updates: &[RefUpdate]) -> Result<UpdateRefsOutcome, GitError>;
    fn update_refs_labelled(
        &self, updates: &[RefUpdate], label: Option<&OperationLabel>,
    ) -> Result<UpdateRefsOutcome, GitError>;
}
