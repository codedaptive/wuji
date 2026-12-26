// codechi:test zit
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::{path::{Path, PathBuf}, sync::Arc};
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{recorded_base, BaseJoinAnswer, JoinAnswer, Oid, OpBase, OpPhase, Person, Receipts, RefUpdate, RequestBase, ResolvedBase, UpdateRefsOutcome};

const GRANDPARENT: &str = "refs/heads/grandparent";
const PARENT: &str = "refs/heads/parent";
const CHECKOUT: &str = "refs/heads/checkout";
const SIBLING: &str = "refs/heads/sibling";
const ACTOR: &str = "checkout-test";
const FILE: &str = "shared.txt";

fn top() -> &'static Path {
    Path::new(if cfg!(windows) { r"C:\repo" } else { "/repo" })
}

struct Fixture {
    git: GitMemory,
    files: Arc<Memory>,
    base: Oid,
    checkout: Oid,
    parent: Oid,
}

impl Fixture {
    fn new(moved: bool, conflict: bool) -> Self {
        let files = Arc::new(Memory::new());
        files.create_dir_all(top()).unwrap();
        let git = GitMemory::new(top()).with_files(files.clone());
        let mut f = Self { git, files, base: Oid::parse("0000000000000000000000000000000000000000").unwrap(),
            checkout: Oid::parse("0000000000000000000000000000000000000000").unwrap(),
            parent: Oid::parse("0000000000000000000000000000000000000000").unwrap() };
        let grandparent = f.commit(&[(FILE, b"grandparent\n")], None, "grandparent\n");
        f.base = f.commit(&[(FILE, b"base\n")], Some(&grandparent), "base\n");
        f.checkout = f.commit(&[(FILE, b"checkout\n")], Some(&f.base), "checkout\n");
        f.parent = if !moved { f.base.clone() } else if conflict {
            f.commit(&[(FILE, b"parent\n")], Some(&f.base), "parent\n")
        } else {
            f.commit(&[(FILE, b"base\n"), ("parent.txt", b"parent\n")], Some(&f.base), "parent\n")
        };
        for (name, id) in [(GRANDPARENT, &grandparent), (PARENT, &f.parent), (CHECKOUT, &f.checkout), (SIBLING, &f.base)] {
            assert_eq!(f.git.update_refs(&[RefUpdate { refname: name.into(), old: None, new: id.clone() }]).unwrap(), UpdateRefsOutcome::Updated);
        }
        f
    }

    fn tree(&self, files: &[(&str, &[u8])]) -> Oid {
        let blobs: Vec<_> = files.iter().map(|(path, bytes)| (path.to_string(), self.git.write_blob(bytes).unwrap())).collect();
        self.git.tree_of_files(&blobs).unwrap()
    }

    fn commit(&self, files: &[(&str, &[u8])], parent: Option<&Oid>, message: &str) -> Oid {
        let author = Person { name: "Author".into(), email: "author@example.invalid".into(), date: Some("1700000000 +0000".into()) };
        let committer = Person { name: "Committer".into(), email: "committer@example.invalid".into(), date: Some("1700000999 +0000".into()) };
        self.git.commit_tree(&self.tree(files), &parent.into_iter().cloned().collect::<Vec<_>>(), message, Some(&author), Some(&committer)).unwrap()
    }

    fn join(&self, log: &LogMemory<'_, GitMemory>, base: &Oid) -> BaseJoinAnswer {
        join::Join::new(&self.git, log, &*self.files).join_checkout(top(), PARENT, CHECKOUT, base, ACTOR, &Receipts(&|_: &Path| false)).unwrap().answer
    }

    fn refs(&self) -> Vec<(Oid, String)> {
        let mut refs = self.git.list_refs("refs/").unwrap();
        refs.sort();
        refs
    }

    fn assert_only_moved(&self, mut before: Vec<(Oid, String)>, name: &str, to: &Oid) {
        before.iter_mut().find(|(_, n)| n == name).unwrap().0 = to.clone();
        before.sort();
        assert_eq!(self.refs(), before);
    }

    fn assert_op(&self, log: &LogMemory<'_, GitMemory>, kind: &str, bases: Option<(&Oid, &Oid)>) {
        let records = log.read_valued_log().unwrap().records;
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].record.kind, kind);
        assert_eq!(records[1].record.kind, kind);
        assert_eq!(records[0].record.phase, OpPhase::Intent);
        assert_eq!(records[1].record.phase, OpPhase::Done);
        if let Some((before, after)) = bases {
            for record in &records {
                assert_eq!(recorded_base(record), OpBase::Recorded {
                    before: RequestBase { base: before.clone(), partners: vec![] },
                    after: RequestBase { base: after.clone(), partners: vec![] },
                });
            }
        } else {
            assert!(records.iter().all(|r| r.values.is_empty()));
        }
    }
}

#[test]
fn parent_at_base_fast_forwards_and_repeat_is_already_joined() {
    let f = Fixture::new(false, false);
    let log = LogMemory::new(&f.git);
    let before = f.refs();
    assert_eq!(f.join(&log, &f.base), BaseJoinAnswer::Plain(JoinAnswer::FastForwarded {
        zone_ref: PARENT.into(), from: f.base.clone(), to: f.checkout.clone(),
    }));
    f.assert_only_moved(before, PARENT, &f.checkout);
    f.assert_op(&log, "join-fast-forward", None);
    let before = f.refs();
    assert_eq!(f.join(&log, &f.base), BaseJoinAnswer::Plain(JoinAnswer::Joined {
        zone_ref: PARENT.into(), request_tip: f.checkout.clone(),
    }));
    assert_eq!(f.refs(), before);
    f.assert_op(&log, "join-fast-forward", None);
}

#[test]
fn moved_parent_replays_checkout_then_fast_forwards_parent() {
    let f = Fixture::new(true, false);
    let log = LogMemory::new(&f.git);
    let before = f.refs();
    let BaseJoinAnswer::Rebased { request_ref, from, to, base } = f.join(&log, &f.base) else { panic!("expected Rebased") };
    assert_eq!(request_ref, CHECKOUT);
    assert_eq!(from, f.checkout);
    assert_eq!(base, RequestBase { base: f.parent.clone(), partners: vec![] });
    let info = f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![f.parent.clone()]);
    assert_eq!(info.tree, f.tree(&[(FILE, b"checkout\n"), ("parent.txt", b"parent\n")]));
    assert_eq!(info.message, "checkout\n");
    f.assert_only_moved(before, CHECKOUT, &to);
    f.assert_op(&log, "join-rebase", Some((&f.base, &f.parent)));
    let before = f.refs();
    assert_eq!(f.join(&log, &f.parent), BaseJoinAnswer::Plain(JoinAnswer::FastForwarded {
        zone_ref: PARENT.into(), from: f.parent.clone(), to: to.clone(),
    }));
    f.assert_only_moved(before, PARENT, &to);
}

#[test]
fn replay_starts_at_the_later_merge_base() {
    let f = Fixture::new(false, false);
    let common = f.checkout.clone();
    let checkout = f.commit(&[(FILE, b"checkout\n"), ("own.txt", b"own\n")], Some(&common), "own\n");
    let parent = f.commit(&[(FILE, b"checkout\n"), ("parent.txt", b"parent\n")], Some(&common), "parent\n");
    let updates = [
        RefUpdate { refname: CHECKOUT.into(), old: Some(common.clone()), new: checkout.clone() },
        RefUpdate { refname: PARENT.into(), old: Some(f.base.clone()), new: parent.clone() },
    ];
    assert_eq!(f.git.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated);
    let before = f.refs();
    let log = LogMemory::new(&f.git);
    let BaseJoinAnswer::Rebased { request_ref, from, to, base } = f.join(&log, &f.base) else { panic!("expected Rebased") };
    assert_eq!(request_ref, CHECKOUT);
    assert_eq!(from, checkout);
    assert_eq!(base, RequestBase { base: parent.clone(), partners: vec![] });
    let info = f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![parent.clone()]);
    assert_eq!(info.message, "own\n");
    assert_eq!(info.tree, f.tree(&[(FILE, b"checkout\n"), ("own.txt", b"own\n"), ("parent.txt", b"parent\n")]));
    f.assert_only_moved(before, CHECKOUT, &to);
    f.assert_op(&log, "join-rebase", Some((&f.base, &parent)));
}

#[test]
fn conflict_resolves_on_parent_then_fast_forwards_parent() {
    let f = Fixture::new(true, true);
    let log = LogMemory::new(&f.git);
    let before = f.refs();
    let BaseJoinAnswer::Plain(JoinAnswer::Conflicted { commit, files, state, .. }) = f.join(&log, &f.base) else { panic!("expected Conflicted") };
    assert_eq!(commit, f.checkout);
    assert_eq!(files, vec![PathBuf::from(FILE)]);
    assert_eq!(state, f.git.git_dir(top()).unwrap().join("wuji-join.json"));
    assert!(f.files.read(&state).unwrap().is_some());
    assert_eq!(f.refs(), before);
    let tree = f.tree(&[(FILE, b"resolved\n")]);
    let resolve = || join::resolve_on_base_settling(&f.git, &log, &*f.files, top(), &tree, ACTOR, &Receipts(&|_: &Path| false)).unwrap().answer;
    assert!(matches!(resolve(), (JoinAnswer::FilesWritten { .. }, None)));
    assert_eq!(f.refs(), before);
    f.files.write_whole(&top().join(FILE), b"resolved\n").unwrap();
    let (answer, base) = resolve();
    let records = log.read_valued_log().unwrap().records;
    let record = records.last().unwrap();
    assert_eq!(record.record.kind, "join-rebase");
    assert_eq!(record.record.phase, OpPhase::Done);
    assert_eq!(recorded_base(record), OpBase::Recorded {
        before: RequestBase { base: f.base.clone(), partners: vec![] },
        after: RequestBase { base: f.parent.clone(), partners: vec![] },
    });
    let JoinAnswer::Rebased { request_ref, from, to, .. } = answer else { panic!("expected Rebased") };
    assert_eq!(request_ref, CHECKOUT);
    assert_eq!(from, f.checkout);
    assert_eq!(base, Some(ResolvedBase { base: RequestBase { base: f.parent.clone(), partners: vec![] }, left_partners: vec![] }));
    let info = f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![f.parent.clone()]);
    assert_eq!(info.tree, tree);
    f.assert_only_moved(before, CHECKOUT, &to);
    let before = f.refs();
    assert_eq!(f.join(&log, &f.parent), BaseJoinAnswer::Plain(JoinAnswer::FastForwarded {
        zone_ref: PARENT.into(), from: f.parent.clone(), to: to.clone(),
    }));
    f.assert_only_moved(before, PARENT, &to);
}

#[test]
fn replay_starts_at_a_base_later_than_the_merge_base() {
    let f = Fixture::new(true, false);
    let checkout = f.commit(&[(FILE, b"checkout\n"), ("own.txt", b"own\n")], Some(&f.checkout), "own\n");
    assert_eq!(f.git.update_refs(&[RefUpdate {
        refname: CHECKOUT.into(), old: Some(f.checkout.clone()), new: checkout.clone(),
    }]).unwrap(), UpdateRefsOutcome::Updated);
    let before = f.refs();
    let log = LogMemory::new(&f.git);
    let BaseJoinAnswer::Rebased { request_ref, from, to, base } = f.join(&log, &f.checkout) else { panic!("expected Rebased") };
    assert_eq!(request_ref, CHECKOUT);
    assert_eq!(from, checkout);
    assert_eq!(base, RequestBase { base: f.parent.clone(), partners: vec![] });
    let info = f.git.commit_info(&to).unwrap();
    assert_eq!(info.parents, vec![f.parent.clone()]);
    assert_eq!(info.message, "own\n");
    assert_eq!(info.tree, f.tree(&[(FILE, b"base\n"), ("parent.txt", b"parent\n"), ("own.txt", b"own\n")]));
    f.assert_only_moved(before, CHECKOUT, &to);
    f.assert_op(&log, "join-rebase", Some((&f.checkout, &f.parent)));
}
