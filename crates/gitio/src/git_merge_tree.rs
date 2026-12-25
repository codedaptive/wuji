use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::merge_rules_apply::merge_rules_apply;
use crate::merge_tree_args::merge_tree_args;
use crate::merge_tree_outcome_from_merge::merge_tree_outcome_from_merge;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{GitError, MergeTreeOutcome, Oid};

pub(crate) fn git_merge_tree(
    git: &Git,
    attr_source: &Oid,
    merge_base: Option<&Oid>,
    ours: &Oid,
    theirs: &Oid,
) -> Result<MergeTreeOutcome, GitError> {
    let merged = GitVcs::default().merge_trees(
        &git.repo,
        &Revision(ours.as_str().to_string()),
        &Revision(theirs.as_str().to_string()),
        merge_base.map(|base| Revision(base.as_str().to_string())),
        &Revision(attr_source.as_str().to_string()),
    ).map_err(git_error_from_vcs_error)?;
    let args = merge_tree_args(attr_source, merge_base, ours, theirs);
    let outcome = merge_tree_outcome_from_merge(args, merged)?;
    merge_rules_apply(&git.merge, git, merge_base, ours, theirs, outcome)
}
