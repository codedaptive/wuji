//! ReplayGit for gitio::Git: each method calls gitio's inherent method of the same name; replay passes onto as
//! gitio's attr_source. No unit test: it only runs git; integration tests of `replay` are to cover it.

use crate::replay_git::ReplayGit;
use gitio::{
    CommitInfo, Git, GitError, MergeTreeOutcome, Oid, Person, ReplayOutcome, TreeEntryError, TreeEntryKind,
    TreeWithPathsAnswerError,
};
use std::path::{Path, PathBuf};

impl ReplayGit for Git {
    fn replay_available(&self) -> Result<bool, GitError> {
        Git::replay_available(self)
    }

    /// Passes `onto` as gitio's `attr_source`: join always reads merge attributes from onto.
    fn replay(&self, onto: &Oid, base: &Oid, tip_ref: &str) -> Result<ReplayOutcome, GitError> {
        Git::replay(self, onto, onto, base, tip_ref)
    }

    fn rev_parse(&self, rev: &str) -> Result<Option<Oid>, GitError> {
        Git::rev_parse(self, rev)
    }

    fn list_refs(&self, prefix: &str) -> Result<Vec<(Oid, String)>, GitError> {
        Git::list_refs(self, prefix)
    }

    fn is_ancestor(&self, ancestor: &Oid, tip: &Oid) -> Result<bool, GitError> {
        Git::is_ancestor(self, ancestor, tip)
    }

    fn read_ref(&self, refname: &str) -> Result<Option<Oid>, GitError> {
        Git::read_ref(self, refname)
    }

    fn rev_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
        Git::rev_list(self, base, tip)
    }

    fn commit_info(&self, commit: &Oid) -> Result<CommitInfo, GitError> {
        Git::commit_info(self, commit)
    }

    fn merge_tree(
        &self,
        attr_source: &Oid,
        merge_base: Option<&Oid>,
        ours: &Oid,
        theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError> {
        Git::merge_tree(self, attr_source, merge_base, ours, theirs)
    }

    fn commit_tree(
        &self,
        tree: &Oid,
        parents: &[Oid],
        message: &str,
        author: Option<&Person>,
        committer: Option<&Person>,
    ) -> Result<Oid, GitError> {
        Git::commit_tree(self, tree, parents, message, author, committer)
    }

    fn tree_with_paths_answered(&self, base: &Oid, from: &Oid, paths: &[PathBuf]) -> Result<Oid, TreeWithPathsAnswerError> {
        Git::tree_with_paths_answered(self, base, from, paths)
    }

    fn tree_entry_typed(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, TreeEntryError> {
        Git::tree_entry_typed(self, tree, path)
    }

    fn tree_entry_kind(&self, tree: &Oid, path: &Path) -> Result<Option<TreeEntryKind>, GitError> {
        Git::tree_entry_kind(self, tree, path)
    }

    fn tree_with_blobs(&self, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
        Git::tree_with_blobs(self, base, blobs)
    }

    fn common_dir(&self) -> Result<PathBuf, GitError> {
        Git::common_dir(self)
    }

    fn object_bytes(&self, ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError> {
        Git::object_bytes(self, ids)
    }
}
