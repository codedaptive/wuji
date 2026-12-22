//! ReplayGit for ReplayGitFake: answers each call from the fake's scripted fields and logs it with its arguments.
//! Test support, declared test-only. A call with no scripted answer panics naming it (read_ref answers None and
//! tree_entry_typed Ok(None), no entry), so a test sees a call it did not expect. An unscripted rev_list range names
//! both endpoints, and an unscripted tree_entry_kind its tree and path.

use crate::fake_call::FakeCall;
use crate::replay_git::ReplayGit;
use crate::replay_git_fake::ReplayGitFake;
use gitio::{
    CommitInfo, GitError, MergeTreeOutcome, Oid, Person, ReplayOutcome, TreeEntryError, TreeEntryKind,
    TreeWithPathsAnswerError,
};
use std::path::{Path, PathBuf};

impl ReplayGit for ReplayGitFake {
    fn replay_available(&self) -> Result<bool, GitError> {
        self.calls.borrow_mut().push(FakeCall::ReplayAvailable);
        Ok(self.available.expect("unscripted replay_available"))
    }

    fn replay(&self, onto: &Oid, base: &Oid, tip_ref: &str) -> Result<ReplayOutcome, GitError> {
        self.calls.borrow_mut().push(FakeCall::Replay {
            onto: onto.clone(),
            base: base.clone(),
            tip_ref: tip_ref.to_string(),
        });
        Ok(self.replay.clone().expect("unscripted replay"))
    }

    fn rev_parse(&self, rev: &str) -> Result<Option<Oid>, GitError> {
        self.calls.borrow_mut().push(FakeCall::RevParse(rev.to_string()));
        self.rev_parse.clone().expect("unscripted rev_parse")
    }

    fn list_refs(&self, prefix: &str) -> Result<Vec<(Oid, String)>, GitError> {
        self.calls.borrow_mut().push(FakeCall::ListRefs(prefix.into()));
        Ok(self.refs.iter().filter(|(r, _)| r.starts_with(prefix)).map(|(r, t)| (t.clone(), r.clone())).collect())
    }

    fn is_ancestor(&self, ancestor: &Oid, tip: &Oid) -> Result<bool, GitError> {
        self.calls.borrow_mut().push(FakeCall::IsAncestor(ancestor.clone(), tip.clone()));
        Ok(ancestor == tip || self.ancestors.contains(&(ancestor.clone(), tip.clone())))
    }

    fn read_ref(&self, refname: &str) -> Result<Option<Oid>, GitError> {
        self.calls.borrow_mut().push(FakeCall::ReadRef(refname.to_string()));
        Ok(self.refs.get(refname).cloned())
    }

    fn rev_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
        self.calls.borrow_mut().push(FakeCall::RevList { base: base.clone(), tip: tip.clone() });
        Ok(self.rev_list.get(&(base.clone(), tip.clone())).unwrap_or_else(|| panic!("unscripted rev_list {base:?}..{tip:?}")).clone())
    }

    fn commit_info(&self, commit: &Oid) -> Result<CommitInfo, GitError> {
        self.calls.borrow_mut().push(FakeCall::CommitInfo(commit.clone()));
        Ok(self.commits.get(commit).cloned().expect("unscripted commit_info"))
    }

    fn merge_tree(
        &self,
        attr_source: &Oid,
        merge_base: Option<&Oid>,
        ours: &Oid,
        theirs: &Oid,
    ) -> Result<MergeTreeOutcome, GitError> {
        self.calls.borrow_mut().push(FakeCall::MergeTree {
            attr_source: attr_source.clone(),
            merge_base: merge_base.cloned(),
            ours: ours.clone(),
            theirs: theirs.clone(),
        });
        Ok(self.merges.get(theirs).cloned().expect("unscripted merge_tree"))
    }

    fn commit_tree(
        &self,
        tree: &Oid,
        parents: &[Oid],
        message: &str,
        author: Option<&Person>,
        committer: Option<&Person>,
    ) -> Result<Oid, GitError> {
        self.calls.borrow_mut().push(FakeCall::CommitTree {
            tree: tree.clone(),
            parents: parents.to_vec(),
            message: message.to_string(),
            author: author.cloned(),
            committer: committer.cloned(),
        });
        Ok(self.new_commits.borrow_mut().pop_front().expect("unscripted commit_tree"))
    }

    fn tree_with_paths_answered(&self, base: &Oid, from: &Oid, paths: &[PathBuf]) -> Result<Oid, TreeWithPathsAnswerError> {
        self.calls.borrow_mut().push(FakeCall::TreeWithPaths {
            base: base.clone(),
            from: from.clone(),
            paths: paths.to_vec(),
        });
        self.tree_with_paths.clone().expect("unscripted tree_with_paths_answered")
    }

    fn tree_entry_typed(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, TreeEntryError> {
        self.calls.borrow_mut().push(FakeCall::TreeEntryTyped { tree: tree.clone(), path: path.to_path_buf() });
        self.tree_entries.get(&(tree.clone(), path.to_path_buf())).cloned().unwrap_or(Ok(None))
    }

    fn tree_entry_kind(&self, tree: &Oid, path: &Path) -> Result<Option<TreeEntryKind>, GitError> {
        self.calls.borrow_mut().push(FakeCall::TreeEntryKind { tree: tree.clone(), path: path.to_path_buf() });
        let kind = self.entry_kinds.get(&(tree.clone(), path.to_path_buf()));
        Ok(Some(*kind.unwrap_or_else(|| panic!("unscripted tree_entry_kind {tree:?} {path:?}"))))
    }

    fn tree_with_blobs(&self, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> {
        self.calls.borrow_mut().push(FakeCall::TreeWithBlobs { base: base.clone(), blobs: blobs.to_vec() });
        self.tree_with_blobs.clone().expect("unscripted tree_with_blobs")
    }

    fn common_dir(&self) -> Result<PathBuf, GitError> {
        self.calls.borrow_mut().push(FakeCall::CommonDir);
        Ok(self.common_dir.clone().expect("unscripted common_dir"))
    }

    fn object_bytes(&self, ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError> {
        self.calls.borrow_mut().push(FakeCall::ObjectBytes(ids.to_vec()));
        self.object_bytes.clone().expect("unscripted object_bytes")
    }
}
