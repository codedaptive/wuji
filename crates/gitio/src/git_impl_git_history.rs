use crate::Git;
use wuji_api::GitHistory;
use std::path::PathBuf;
use wuji_types::{GitError, MergeTreeOutcome, Oid, PatchId, ReplayOutcome};

impl GitHistory for Git {
    fn is_ancestor(&self, a: &Oid, b: &Oid) -> Result<bool, GitError> {
        Git::is_ancestor(self, a, b)
    }

    fn merge_base(&self, a: &Oid, b: &Oid) -> Result<Option<Oid>, GitError> {
        Git::merge_base(self, a, b)
    }

    fn rev_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
        Git::rev_list(self, base, tip)
    }

    fn first_parent_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
        Git::first_parent_list(self, base, tip)
    }

    fn changed_files(&self, a: &Oid, b: &Oid) -> Result<Vec<PathBuf>, GitError> {
        Git::changed_files(self, a, b)
    }

    fn patch_id(&self, commit: &Oid) -> Result<Option<PatchId>, GitError> {
        Git::patch_id(self, commit)
    }

    fn range_diff_ranges(&self, base1: &Oid, tip1: &Oid, base2: &Oid, tip2: &Oid) -> Result<String, GitError> {
        Git::range_diff_ranges(self, base1, tip1, base2, tip2)
    }

    fn merge_tree(
        &self, attr_source: &Oid, merge_base: Option<&Oid>, ours: &Oid, theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError> {
        Git::merge_tree(self, attr_source, merge_base, ours, theirs)
    }

    fn replay(&self, attr_source: &Oid, onto: &Oid, base: &Oid, tip_ref: &str) -> Result<ReplayOutcome, GitError> {
        Git::replay(self, attr_source, onto, base, tip_ref)
    }

    fn replay_available(&self) -> Result<bool, GitError> {
        Git::replay_available(self)
    }
}
