use crate::git_check_ref_format::git_check_ref_format;
use crate::git_list_refs::git_list_refs;
use crate::git_read_ref::git_read_ref;
use crate::git_rev_parse::git_rev_parse;
use crate::git_update_refs::git_update_refs;
use crate::git_update_refs_labelled::git_update_refs_labelled;
use crate::Git;
use wuji_api::GitRefs;
use wuji_types::{GitError, Oid, OperationLabel, RefUpdate, UpdateRefsOutcome};

impl GitRefs for Git {
    fn read_ref(&self, refname: &str) -> Result<Option<Oid>, GitError> {
        git_read_ref(self, refname)
    }

    fn list_refs(&self, prefix: &str) -> Result<Vec<(Oid, String)>, GitError> {
        git_list_refs(self, prefix)
    }

    fn rev_parse(&self, rev: &str) -> Result<Option<Oid>, GitError> {
        git_rev_parse(self, rev)
    }

    fn check_ref_format(&self, refname: &str) -> Result<bool, GitError> {
        git_check_ref_format(self, refname)
    }

    fn update_refs(&self, updates: &[RefUpdate]) -> Result<UpdateRefsOutcome, GitError> {
        git_update_refs(self, updates)
    }

    fn update_refs_labelled(
        &self, updates: &[RefUpdate], label: Option<&OperationLabel>,
    ) -> Result<UpdateRefsOutcome, GitError> {
        git_update_refs_labelled(self, updates, label)
    }
}
