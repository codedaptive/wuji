//! ReplayGit: the git calls replay and its remembered resolutions make, as a trait so its decisions can be unit-tested
//! with a fake (replay_git_fake). A declaration only; git_replay_git implements it for gitio::Git.

use gitio::{
    CommitInfo, GitError, MergeTreeOutcome, Oid, Person, ReplayOutcome, TreeEntryError, TreeEntryKind,
    TreeWithPathsAnswerError,
};
use std::path::{Path, PathBuf};

/// gitio's methods of the same names and signatures, except replay.
pub(crate) trait ReplayGit {
    fn replay_available(&self) -> Result<bool, GitError>;
    /// gitio's replay without its attr_source: join always reads merge attributes from onto.
    fn replay(&self, onto: &Oid, base: &Oid, tip_ref: &str) -> Result<ReplayOutcome, GitError>;
    fn rev_parse(&self, rev: &str) -> Result<Option<Oid>, GitError>;
    fn list_refs(&self, prefix: &str) -> Result<Vec<(Oid, String)>, GitError>;
    fn is_ancestor(&self, ancestor: &Oid, tip: &Oid) -> Result<bool, GitError>;
    fn read_ref(&self, refname: &str) -> Result<Option<Oid>, GitError>;
    fn rev_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError>;
    fn commit_info(&self, commit: &Oid) -> Result<CommitInfo, GitError>;
    fn merge_tree(
        &self,
        attr_source: &Oid,
        merge_base: Option<&Oid>,
        ours: &Oid,
        theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError>;
    fn commit_tree(
        &self,
        tree: &Oid,
        parents: &[Oid],
        message: &str,
        author: Option<&Person>,
        committer: Option<&Person>,
    ) -> Result<Oid, GitError>;
    fn tree_with_paths_answered(&self, base: &Oid, from: &Oid, paths: &[PathBuf]) -> Result<Oid, TreeWithPathsAnswerError>;
    fn tree_entry_typed(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, TreeEntryError>;
    fn tree_entry_kind(&self, tree: &Oid, path: &Path) -> Result<Option<TreeEntryKind>, GitError>;
    fn tree_with_blobs(&self, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError>;
    fn common_dir(&self) -> Result<PathBuf, GitError>;
    fn object_bytes(&self, ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError>;
}
