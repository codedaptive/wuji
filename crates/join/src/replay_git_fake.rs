//! ReplayGitFake: a scripted ReplayGit for unit tests; replay_git_fake_impl implements the trait. Test support,
//! declared test-only. Each answer is set in a field; every call is logged in `calls`, in order, with its arguments.
//! An unscripted read_ref or tree_entry_typed answers Ok(None); every other unscripted call panics naming it.

use crate::fake_call::FakeCall;
use gitio::{
    CommitInfo, GitError, MergeTreeOutcome, Oid, ReplayOutcome, TreeEntryError, TreeEntryKind, TreeWithPathsAnswerError,
};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;

#[derive(Default)]
pub(crate) struct ReplayGitFake {
    pub(crate) ancestors: Vec<(Oid, Oid)>,
    pub(crate) available: Option<bool>,
    pub(crate) replay: Option<ReplayOutcome>,
    /// rev_parse's answer, whatever the rev.
    pub(crate) rev_parse: Option<Result<Option<Oid>, GitError>>,
    /// read_ref answers None for a ref not in the map.
    pub(crate) refs: HashMap<String, Oid>,
    /// rev_list's answers, keyed by (base, tip); unscripted ranges panic.
    pub(crate) rev_list: HashMap<(Oid, Oid), Vec<Oid>>,
    pub(crate) commits: HashMap<Oid, CommitInfo>,
    /// merge_tree's answer, keyed by `theirs`.
    pub(crate) merges: HashMap<Oid, MergeTreeOutcome>,
    /// commit_tree's answers, one per call, in order.
    pub(crate) new_commits: RefCell<VecDeque<Oid>>,
    /// tree_with_paths_answered's answer, whatever its arguments.
    pub(crate) tree_with_paths: Option<Result<Oid, TreeWithPathsAnswerError>>,
    /// tree_entry_typed's answers, keyed by (tree, path); an unscripted pair answers Ok(None), no entry.
    pub(crate) tree_entries: HashMap<(Oid, PathBuf), Result<Option<Oid>, TreeEntryError>>,
    /// tree_entry_kind's answers, keyed by (tree, path); unscripted pairs panic.
    pub(crate) entry_kinds: HashMap<(Oid, PathBuf), TreeEntryKind>,
    /// tree_with_blobs's answer, whatever its arguments.
    pub(crate) tree_with_blobs: Option<Result<Oid, GitError>>,
    pub(crate) common_dir: Option<PathBuf>,
    /// object_bytes's answer, whatever the ids.
    pub(crate) object_bytes: Option<Result<Vec<Vec<u8>>, GitError>>,
    pub(crate) calls: RefCell<Vec<FakeCall>>,
}
