use crate::git_changed_files::git_changed_files;
use crate::git_first_parent_list::git_first_parent_list;
use crate::git_is_ancestor::git_is_ancestor;
use crate::git_merge_base::git_merge_base;
use crate::git_merge_tree::git_merge_tree;
use crate::git_patch_id::git_patch_id;
use crate::git_range_diff_ranges::git_range_diff_ranges;
use crate::git_replay::git_replay;
use crate::git_replay_available::git_replay_available;
use crate::git_rev_list::git_rev_list;
use crate::Git;
use wuji_api::GitHistory;
use std::path::PathBuf;
use wuji_types::{GitError, MergeTreeOutcome, Oid, PatchId, ReplayOutcome};

impl GitHistory for Git {
    fn is_ancestor(&self, a: &Oid, b: &Oid) -> Result<bool, GitError> {
        git_is_ancestor(self, a, b)
    }

    fn merge_base(&self, a: &Oid, b: &Oid) -> Result<Option<Oid>, GitError> {
        git_merge_base(self, a, b)
    }

    fn rev_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
        git_rev_list(self, base, tip)
    }

    fn first_parent_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
        git_first_parent_list(self, base, tip)
    }

    fn changed_files(&self, a: &Oid, b: &Oid) -> Result<Vec<PathBuf>, GitError> {
        git_changed_files(self, a, b)
    }

    fn patch_id(&self, commit: &Oid) -> Result<Option<PatchId>, GitError> {
        git_patch_id(self, commit)
    }

    fn range_diff_ranges(&self, base1: &Oid, tip1: &Oid, base2: &Oid, tip2: &Oid) -> Result<String, GitError> {
        git_range_diff_ranges(self, base1, tip1, base2, tip2)
    }

    fn merge_tree(
        &self, attr_source: &Oid, merge_base: Option<&Oid>, ours: &Oid, theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError> {
        git_merge_tree(self, attr_source, merge_base, ours, theirs)
    }

    fn replay(&self, attr_source: &Oid, onto: &Oid, base: &Oid, tip_ref: &str) -> Result<ReplayOutcome, GitError> {
        git_replay(self, attr_source, onto, base, tip_ref)
    }

    fn replay_available(&self) -> Result<bool, GitError> {
        git_replay_available(self)
    }
}
