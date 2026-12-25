use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use git_memory::GitMemory;
use wuji_api::{GitHistory, GitObjects, GitRefs, GitRemote};
use wuji_types::{CommitInfo, FetchRefOutcome, GitError, MergeTreeOutcome, Oid, OperationLabel, PatchId, Person, PushLease, PushOutcome, PushRef, PushRefusal, RefUpdate, ReplayOutcome, TreeEntryError, TreeEntryKind, TreeWithPathsAnswerError, UpdateRefsOutcome};

use crate::fixture::{error, DEVELOP};
use crate::step::Step;

pub struct Scripted<'a> {
    pub local: &'a GitMemory,
    pub remote: &'a GitMemory,
    pub steps: RefCell<VecDeque<Step>>,
    pub events: RefCell<Vec<&'static str>>,
    advertised: RefCell<Option<Vec<(Oid, String)>>>,
}

impl<'a> Scripted<'a> {
    pub fn new(local: &'a GitMemory, remote: &'a GitMemory, step: Step) -> Self {
        Self { local, remote, steps: RefCell::new(VecDeque::from([step])), events: RefCell::new(Vec::new()), advertised: RefCell::new(None) }
    }

    fn push_advertised(&self, advertised: &[(Oid, String)], remote: &str, refs: &[PushRef], label: Option<&OperationLabel>, atomic: bool) -> Result<Vec<PushOutcome>, GitError> {
        let up_to_date = |sent: &PushRef| advertised.iter().any(|(id, name)| *name == sent.refname && sent.new.as_ref() == Some(id));
        let forwarded: Vec<PushRef> = refs.iter().filter(|&sent| !up_to_date(sent)).cloned().collect();
        self.events.borrow_mut().push("push");
        let mut answers = self.local.push_labelled(remote, &forwarded, label, atomic)?.into_iter();
        Ok(refs.iter().map(|sent| if up_to_date(sent) { PushOutcome::UpToDate } else { answers.next().unwrap() }).collect())
    }

    fn move_develop(&self, id: &Oid) {
        let old = self.remote.read_ref(DEVELOP).unwrap();
        assert_eq!(self.remote.update_refs(&[RefUpdate { refname: DEVELOP.into(), old, new: id.clone() }]).unwrap(), UpdateRefsOutcome::Updated);
    }
}

impl GitRefs for Scripted<'_> {
    fn read_ref(&self, name: &str) -> Result<Option<Oid>, GitError> { self.local.read_ref(name) }
    fn list_refs(&self, prefix: &str) -> Result<Vec<(Oid, String)>, GitError> { self.local.list_refs(prefix) }
    fn rev_parse(&self, rev: &str) -> Result<Option<Oid>, GitError> { self.local.rev_parse(rev) }
    fn check_ref_format(&self, name: &str) -> Result<bool, GitError> { self.local.check_ref_format(name) }
    fn update_refs(&self, updates: &[RefUpdate]) -> Result<UpdateRefsOutcome, GitError> { self.local.update_refs(updates) }
    fn update_refs_labelled(&self, updates: &[RefUpdate], label: Option<&OperationLabel>) -> Result<UpdateRefsOutcome, GitError> { self.local.update_refs_labelled(updates, label) }
}

impl GitRemote for Scripted<'_> {
    fn fetch_ref(&self, remote: &str, src: &str, dst: &str) -> Result<FetchRefOutcome, GitError> { self.local.fetch_ref(remote, src, dst) }
    fn ls_remote(&self, remote: &str, patterns: &[String]) -> Result<Vec<(Oid, String)>, GitError> {
        let listed = self.local.ls_remote(remote, patterns);
        if remote != "origin" { return listed; }
        self.events.borrow_mut().push("ls_remote");
        let id = match self.steps.borrow().front() {
            Some(Step::DeleteAfterRead(id)) => id.clone(),
            _ => return listed,
        };
        self.steps.borrow_mut().pop_front();
        let listed = listed?;
        let deletion = PushRef { refname: DEVELOP.into(), new: None, lease: PushLease::At(id) };
        self.events.borrow_mut().push("delete");
        assert_eq!(self.local.push_labelled(remote, &[deletion], None, true)?, vec![PushOutcome::Pushed]);
        *self.advertised.borrow_mut() = Some(listed.clone());
        Ok(listed)
    }
    fn remote_push_urls(&self, remote: &str) -> Result<Vec<String>, GitError> { self.local.remote_push_urls(remote) }
    fn push_labelled(&self, remote: &str, refs: &[PushRef], label: Option<&OperationLabel>, atomic: bool) -> Result<Vec<PushOutcome>, GitError> {
        let advertised = if remote == "origin" { self.advertised.take() } else { None };
        if let Some(advertised) = advertised {
            return self.push_advertised(&advertised, remote, refs, label, atomic);
        }
        let step = if remote == "origin" { self.steps.borrow_mut().pop_front() } else { None };
        match step {
            Some(Step::MoveBefore(id)) => {
                self.move_develop(&id);
                self.events.borrow_mut().push("push");
                self.local.push_labelled(remote, refs, label, atomic)
            }
            Some(Step::DeleteAfterRead(_)) => panic!("origin pushed before it was read"),
            Some(Step::ErrorAfter) => {
                self.events.borrow_mut().push("push");
                self.local.push_labelled(remote, refs, label, atomic)?;
                Err(error())
            }
            Some(Step::MoveThenError(id)) => {
                self.move_develop(&id);
                Err(error())
            }
            Some(Step::MoveThenHook(id)) => {
                self.move_develop(&id);
                Ok(refs.iter().map(|_| PushOutcome::Refused(PushRefusal::Hook)).collect())
            }
            Some(Step::AtomicOnly) => Ok(refs.iter().map(|_| PushOutcome::Refused(PushRefusal::Other("atomic push failed".into()))).collect()),
            Some(Step::MoveThenAtomicOnly(id)) => {
                self.move_develop(&id);
                Ok(refs.iter().map(|_| PushOutcome::Refused(PushRefusal::Other("atomic push failed".into()))).collect())
            }
            None => {
                if remote == "origin" { self.events.borrow_mut().push("push"); }
                self.local.push_labelled(remote, refs, label, atomic)
            },
        }
    }
}

impl GitHistory for Scripted<'_> {
    fn is_ancestor(&self, a: &Oid, b: &Oid) -> Result<bool, GitError> { self.local.is_ancestor(a, b) }
    fn merge_base(&self, a: &Oid, b: &Oid) -> Result<Option<Oid>, GitError> { self.local.merge_base(a, b) }
    fn rev_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> { self.local.rev_list(base, tip) }
    fn first_parent_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> { self.local.first_parent_list(base, tip) }
    fn changed_files(&self, a: &Oid, b: &Oid) -> Result<Vec<PathBuf>, GitError> { self.local.changed_files(a, b) }
    fn patch_id(&self, commit: &Oid) -> Result<Option<PatchId>, GitError> { self.local.patch_id(commit) }
    fn range_diff_ranges(&self, a: &Oid, b: &Oid, c: &Oid, d: &Oid) -> Result<String, GitError> { self.local.range_diff_ranges(a, b, c, d) }
    fn merge_tree(&self, attr: &Oid, base: Option<&Oid>, ours: &Oid, theirs: &Oid) -> Result<MergeTreeOutcome, GitError> { self.local.merge_tree(attr, base, ours, theirs) }
    fn replay(&self, attr: &Oid, onto: &Oid, base: &Oid, tip: &str) -> Result<ReplayOutcome, GitError> { self.local.replay(attr, onto, base, tip) }
    fn replay_available(&self) -> Result<bool, GitError> { self.local.replay_available() }
}

impl GitObjects for Scripted<'_> {
    fn commit_info(&self, commit: &Oid) -> Result<CommitInfo, GitError> { self.local.commit_info(commit) }
    fn object_bytes(&self, ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError> { self.local.object_bytes(ids) }
    fn trailers(&self, message: &str) -> Result<Vec<(String, String)>, GitError> { self.local.trailers(message) }
    fn with_trailers(&self, message: &str, trailers: &[(String, String)]) -> Result<String, GitError> { self.local.with_trailers(message, trailers) }
    fn tree_of(&self, commit: &Oid) -> Result<Oid, GitError> { self.local.tree_of(commit) }
    fn tree_entry(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, GitError> { self.local.tree_entry(tree, path) }
    fn tree_entry_kind(&self, tree: &Oid, path: &Path) -> Result<Option<TreeEntryKind>, GitError> { self.local.tree_entry_kind(tree, path) }
    fn tree_entry_typed(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, TreeEntryError> { self.local.tree_entry_typed(tree, path) }
    fn write_blob(&self, bytes: &[u8]) -> Result<Oid, GitError> { self.local.write_blob(bytes) }
    fn tree_of_files(&self, files: &[(String, Oid)]) -> Result<Oid, GitError> { self.local.tree_of_files(files) }
    fn tree_with_blobs(&self, base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError> { self.local.tree_with_blobs(base, blobs) }
    fn tree_with_paths_answered(&self, base: &Oid, from: &Oid, paths: &[PathBuf]) -> Result<Oid, TreeWithPathsAnswerError> { self.local.tree_with_paths_answered(base, from, paths) }
    fn commit_tree(&self, tree: &Oid, parents: &[Oid], message: &str, author: Option<&Person>, committer: Option<&Person>) -> Result<Oid, GitError> { self.local.commit_tree(tree, parents, message, author, committer) }
    fn disk_usage_only(&self, refs: &[String]) -> Result<u64, GitError> { self.local.disk_usage_only(refs) }
}
