use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::merge_tree_outcome_from_merge::merge_tree_outcome_from_merge;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{GitError, MergeTreeOutcome, Oid};

impl Git {
    pub fn merge_tree(
        &self,
        attr_source: &Oid,
        merge_base: Option<&Oid>,
        ours: &Oid,
        theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError> {
        let outcome = merge_tree_outcome_from_merge(GitVcs::default().merge_trees(
            &self.repo,
            &Revision(ours.as_str().to_string()),
            &Revision(theirs.as_str().to_string()),
            merge_base.map(|base| Revision(base.as_str().to_string())),
            &Revision(attr_source.as_str().to_string()),
        ).map_err(git_error_from_vcs_error)?)?;
        self.merge.apply(self, merge_base, ours, theirs, outcome)
    }
}
