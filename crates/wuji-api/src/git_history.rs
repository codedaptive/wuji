use std::path::PathBuf;
use wuji_types::{GitError, MergeTreeOutcome, Oid, PatchId, ReplayOutcome};

pub trait GitHistory {
    fn is_ancestor(&self, a: &Oid, b: &Oid) -> Result<bool, GitError>;
    fn merge_base(&self, a: &Oid, b: &Oid) -> Result<Option<Oid>, GitError>;
    fn rev_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError>;
    fn first_parent_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError>;
    fn changed_files(&self, a: &Oid, b: &Oid) -> Result<Vec<PathBuf>, GitError>;
    fn patch_id(&self, commit: &Oid) -> Result<Option<PatchId>, GitError>;
    fn range_diff_ranges(&self, base1: &Oid, tip1: &Oid, base2: &Oid, tip2: &Oid) -> Result<String, GitError>;
    fn merge_tree(
        &self, attr_source: &Oid, merge_base: Option<&Oid>, ours: &Oid, theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError>;
    fn replay(&self, attr_source: &Oid, onto: &Oid, base: &Oid, tip_ref: &str) -> Result<ReplayOutcome, GitError>;
    fn replay_available(&self) -> Result<bool, GitError>;
}
