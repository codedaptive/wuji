// codechi:test zit
use git_memory::GitMemory;
use wuji_types::{JoinAnswer, PausedJoin, Oid, OpPhase, Person, Receipts, RefUpdate, UpdateRefsOutcome};
use oplog_memory::LogMemory;
use std::{path::{Path, PathBuf}, sync::Arc};
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo, LogOps};

const ZONE: &str = "zit-zone";
const ZONE_REF: &str = "refs/heads/zone/zit-zone";
const REQUEST_REF: &str = "refs/heads/request/zit";
const ACTOR: &str = "real-join-caller";
const P: &str = "shared.txt";

struct Fixture {
    git: GitMemory,
    files: Arc<Memory>,
}

impl Fixture {
    fn new() -> Self {
        let files = Arc::new(Memory::new());
        files.create_dir_all(top()).unwrap();
        Self { git: GitMemory::new(top()).with_files(files.clone()), files }
    }

    fn tree(&self, files: &[(&str, &[u8])]) -> Oid {
        let blobs: Vec<(String, Oid)> =
            files.iter().map(|(path, bytes)| (path.to_string(), self.git.write_blob(bytes).unwrap())).collect();
        self.git.tree_of_files(&blobs).unwrap()
    }

    fn blob(&self, bytes: &[u8]) -> Oid {
        self.git.write_blob(bytes).unwrap()
    }

    fn commit(&self, files: &[(&str, &[u8])], parent: Option<&Oid>, message: &str) -> Oid {
        let parents: Vec<Oid> = parent.into_iter().cloned().collect();
        let author = Person { name: "Author".into(), email: "author@example.invalid".into(), date: Some("1700000000 +0000".into()) };
        let committer = Person { name: "Committer".into(), email: "committer@example.invalid".into(), date: Some("1700000999 +0000".into()) };
        self.git.commit_tree(&self.tree(files), &parents, message, Some(&author), Some(&committer)).unwrap()
    }

    fn set_ref(&self, name: &str, id: &Oid) {
        let update = RefUpdate { refname: name.into(), old: None, new: id.clone() };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }

    fn refs(&self, zone: &Oid, request: &Oid) {
        self.set_ref(ZONE_REF, zone);
        self.set_ref(REQUEST_REF, request);
    }

    fn join(&self, log: &LogMemory<'_, GitMemory>) -> JoinAnswer {
        join::join_settling(&self.git, log, &*self.files, top(), ZONE, REQUEST_REF, ACTOR, &Receipts(&|_: &Path| false)).unwrap().answer
    }

    fn resolve(&self, log: &LogMemory<'_, GitMemory>, tree: &Oid) -> JoinAnswer {
        join::resolve_on_base_settling(&self.git, log, &*self.files, top(), tree, ACTOR, &Receipts(&|_: &Path| false)).unwrap().answer.0
    }

    fn git_dir(&self) -> PathBuf {
        self.git.git_dir(top()).unwrap()
    }

    fn rebase_records(&self, log: &LogMemory<'_, GitMemory>) -> Vec<(OpPhase, Vec<(String, String)>)> {
        let records = log.read_valued_log().unwrap().records;
        records.into_iter().filter(|r| r.record.kind == "join-rebase").map(|r| (r.record.phase, r.values)).collect()
    }
}

fn top() -> &'static Path {
    Path::new(if cfg!(windows) { r"C:\repo" } else { "/repo" })
}

fn paused() -> (Fixture, Oid) {
    let f = Fixture::new();
    let base = f.commit(&[(P, b"base\n"), ("keep", b"keep\n")], None, "base\n");
    let request = f.commit(&[(P, b"request\n"), ("keep", b"keep\n")], Some(&base), "request change\n");
    let zone = f.commit(&[(P, b"zone\n"), ("keep", b"keep\n")], Some(&base), "zone change\n");
    f.refs(&zone, &request);
    (f, request)
}

fn paused_below_tip() -> (Fixture, Oid, Oid) {
    let f = Fixture::new();
    let base = f.commit(&[(P, b"base\n"), ("keep", b"keep\n")], None, "base\n");
    let c1 = f.commit(&[(P, b"request\n"), ("keep", b"keep\n")], Some(&base), "request change\n");
    let c2 = f.commit(&[(P, b"request\n"), ("keep", b"later\n")], Some(&c1), "later change\n");
    let zone = f.commit(&[(P, b"zone\n"), ("keep", b"keep\n")], Some(&base), "zone change\n");
    f.refs(&zone, &c2);
    (f, c1, c2)
}

#[test]
fn paused_join_answers_the_paused_commit_and_the_later_request_tip() {
    let (f, c1, c2) = paused_below_tip();
    let log = LogMemory::new(&f.git);
    assert!(matches!(f.join(&log), JoinAnswer::Conflicted { commit, .. } if commit == c1));
    assert_eq!(join::paused_join(&*f.files, &f.git_dir()).unwrap(), Some(PausedJoin {
        commit: c1, request_tip: c2, files: vec![PathBuf::from(P)],
    }));
}

#[test]
fn a_join_paused_on_a_conflict_is_answered_by_paused_join() {
    let (f, request) = paused();
    let log = LogMemory::new(&f.git);
    assert!(matches!(f.join(&log), JoinAnswer::Conflicted { .. }));
    let expected = PausedJoin { commit: request.clone(), request_tip: request, files: vec![PathBuf::from(P)] };
    assert_eq!(join::paused_join(&*f.files, &f.git_dir()).unwrap(), Some(expected));
}

#[test]
fn a_completed_resolve_records_folder_tree_on_its_final_op() {
    let (f, _) = paused();
    let log = LogMemory::new(&f.git);
    assert!(matches!(f.join(&log), JoinAnswer::Conflicted { .. }));
    let caller_tree = f.tree(&[(P, b"resolved\n"), ("keep", b"caller edit outside the conflict\n")]);
    assert!(matches!(f.resolve(&log, &caller_tree), JoinAnswer::FilesWritten { .. }));
    f.files.write_whole(&top().join(P), b"resolved\n").unwrap();
    let state = String::from_utf8(f.files.read(&f.git_dir().join("wuji-join.json")).unwrap().unwrap()).unwrap();
    let state = state.strip_suffix('\n').unwrap_or(&state).to_string();
    let JoinAnswer::Rebased { folder_tree: Some(t), .. } = f.resolve(&log, &caller_tree) else { panic!("expected Rebased with a folder_tree") };
    assert_eq!(t, f.tree(&[(P, b"resolved\n"), ("keep", b"keep\n")]));
    let key = format!("{}-{}-{}", f.blob(b"base\n"), f.blob(b"zone\n"), f.blob(b"request\n"));
    let values = vec![("folder_tree".to_string(), t.to_string()), ("join_state".to_string(), state),
        (format!("resolution {key}"), format!("none {}", f.blob(b"resolved\n")))];
    assert_eq!(f.rebase_records(&log), vec![(OpPhase::Intent, values.clone()), (OpPhase::Done, values)]);
}

#[test]
fn linked_join_conflict_is_saved_in_the_linked_git_dir() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let base = f.commit(&[("CHANGELOG.md", b"base\n")], None, "base\n");
    let request = f.commit(&[("CHANGELOG.md", b"base\nrequest\n")], Some(&base), "request\n");
    let zone = f.commit(&[("CHANGELOG.md", b"base\nzone\n")], Some(&base), "zone\n");
    f.set_ref(ZONE_REF, &zone);
    let linked = top().join("linked");
    f.git.worktree_add(&linked, &request, Some("request/zit")).unwrap();
    let answer = join::join_settling(&f.git, &log, &*f.files, &linked, ZONE, REQUEST_REF, ACTOR, &Receipts(&|_: &Path| false)).unwrap().answer;
    let JoinAnswer::Conflicted { commit, files, state, .. } = answer else { panic!("expected Conflicted, got {answer:?}") };
    assert_eq!(commit, request);
    assert_eq!(files, vec![PathBuf::from("CHANGELOG.md")]);
    assert!(state.ends_with("worktrees/linked/wuji-join.json"), "{state:?}");
    assert!(f.files.read(&state).unwrap().is_some());
    assert_eq!(f.files.read(&f.git.common_dir().unwrap().join("wuji-join.json")).unwrap(), None);
}

#[test]
fn a_plain_join_rebase_op_carries_no_values() {
    let f = Fixture::new();
    let log = LogMemory::new(&f.git);
    let base = f.commit(&[(P, b"base\n")], None, "base\n");
    let request = f.commit(&[(P, b"request\n")], Some(&base), "request change\n");
    let zone = f.commit(&[(P, b"base\n"), ("zone-only", b"zone\n")], Some(&base), "zone change\n");
    f.refs(&zone, &request);
    assert!(matches!(f.join(&log), JoinAnswer::Rebased { folder_tree: None, .. }));
    assert_eq!(f.rebase_records(&log), vec![(OpPhase::Intent, vec![]), (OpPhase::Done, vec![])]);
}