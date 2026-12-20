use crate::Git;
use wuji_api::GitRefs;
use wuji_types::{GitError, Oid, OperationLabel, RefUpdate, UpdateRefsOutcome};

impl GitRefs for Git {
    fn read_ref(&self, refname: &str) -> Result<Option<Oid>, GitError> {
        Git::read_ref(self, refname)
    }

    fn list_refs(&self, prefix: &str) -> Result<Vec<(Oid, String)>, GitError> {
        Git::list_refs(self, prefix)
    }

    fn rev_parse(&self, rev: &str) -> Result<Option<Oid>, GitError> {
        Git::rev_parse(self, rev)
    }

    fn check_ref_format(&self, refname: &str) -> Result<bool, GitError> {
        Git::check_ref_format(self, refname)
    }

    fn update_refs(&self, updates: &[RefUpdate]) -> Result<UpdateRefsOutcome, GitError> {
        Git::update_refs(self, updates)
    }

    fn update_refs_labelled(
        &self, updates: &[RefUpdate], label: Option<&OperationLabel>,
    ) -> Result<UpdateRefsOutcome, GitError> {
        Git::update_refs_labelled(self, updates, label)
    }
}
