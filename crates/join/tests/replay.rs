// codechi:test zit
use git_memory::GitMemory;
use wuji_types::{
    JoinAnswer, OpPhase, OpRecord, OpResult, Oid, Person, RefMove, RefUpdate, UpdateRefsOutcome, ValuedRecord,
    JoinError, JoinRunError, Receipts, ReplayResult,
};
use join::{join_settling, replay_settling};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};

mod overlap;
mod resolution;

const JOIN_ZONE: &str = "it-zone";
const ZONE_REF: &str = "refs/heads/zone/it-zone";
const REQUEST_REF: &str = "refs/heads/request/task";
const JOIN_ACTOR: &str = "join-it-3-caller";
const TOP: &str = "/join-fixture/repo";

type State = (Vec<(Oid, String)>, Oid, Option<Oid>);

#[test]
fn clean_replay_keeps_each_author_message_and_trailer_and_moves_no_ref() {
    let f = Fixture::new();
    let base_tree = f.tree(&[("file", b"base\n")]);
    let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
    let first_message = "first change\n\nbody\n\nWuji-Change-Id: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nWuji-Request: request-1\nWuji-Zone: topic\n";
    let second_message = "second change\n\nsecond body\n\nWuji-Request: request-1\nWuji-Zone: topic\nCustom-Trailer: preserve me\n";
    let first_author = author("Zoë Ångström", "1700000100 -0530");
    let second_author = author("Second Author", "1700000200 +0930");
    let first_tree = f.tree(&[("file", b"topic\n")]);
    let first = f.commit(&first_tree, std::slice::from_ref(&base), first_message, &first_author);
    let second_tree = f.tree(&[("file", b"topic\n"), ("second", b"second payload\n")]);
    let tip = f.commit(&second_tree, &[first], second_message, &second_author);
    let onto_tree = f.tree(&[("file", b"base\n"), ("upstream", b"upstream payload\n")]);
    let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000300 +0000"));
    f.anchor(&onto, &tip);
    let before = f.state();
    let new_tip = match f.replay(&base, "refs/heads/topic", &onto).unwrap() {
        ReplayResult::Clean(id) => id,
        other => panic!("expected clean replay: {other:?}"),
    };
    let second_info = f.git.commit_info(&new_tip).unwrap();
    assert_eq!(second_info.message, second_message);
    assert_eq!(second_info.author, second_author);
    assert_eq!(second_info.parents.len(), 1);
    let first_info = f.git.commit_info(&second_info.parents[0]).unwrap();
    assert_eq!(first_info.message, first_message);
    assert_eq!(first_info.author, first_author);
    assert_eq!(first_info.parents, vec![onto]);
    assert_eq!(first_info.tree, f.tree(&[("file", b"topic\n"), ("upstream", b"upstream payload\n")]));
    assert_eq!(second_info.tree, f.tree(&[("file", b"topic\n"), ("second", b"second payload\n"), ("upstream", b"upstream payload\n")]));
    assert_ne!(new_tip, tip);
    f.assert_state(&before);
}

#[test]
fn conflict_names_the_original_commit_replayed_tip_remaining_commits_tree_and_files() {
    let f = Fixture::new();
    let base_tree = f.tree(&[("log.txt", b"base\n")]);
    let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
    let first_tree = f.tree(&[("log.txt", b"base\n"), ("clean", b"first replayed\n")]);
    let first = f.commit(&first_tree, std::slice::from_ref(&base), "clean first\n", &author("First", "1700000100 +0000"));
    let bad_tree = f.tree(&[("log.txt", b"topic\n"), ("clean", b"first replayed\n")]);
    let bad = f.commit(&bad_tree, &[first], "conflict second\n", &author("Second", "1700000200 +0000"));
    let last_tree = f.tree(&[("log.txt", b"topic\n"), ("clean", b"first replayed\n"), ("later", b"must wait\n")]);
    let last = f.commit(&last_tree, std::slice::from_ref(&bad), "remaining third\n", &author("Third", "1700000300 +0000"));
    let onto_tree = f.tree(&[("log.txt", b"onto\n")]);
    let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
    f.anchor(&onto, &last);
    let before = f.state();
    match f.replay(&base, "refs/heads/topic", &onto).unwrap() {
        ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } => {
            assert_eq!(commit, bad);
            assert_eq!(remaining, vec![last]);
            assert_eq!(files, vec![PathBuf::from("log.txt")]);
            let replayed = f.git.commit_info(&replayed_tip).unwrap();
            assert_eq!(replayed.parents, vec![onto]);
            assert_eq!(replayed.message, "clean first\n");
            assert_eq!(replayed.tree, f.tree(&[("log.txt", b"onto\n"), ("clean", b"first replayed\n")]));
            assert_eq!(f.blob(&tree, "clean"), b"first replayed\n");
            assert_eq!(f.names(&tree), vec![PathBuf::from("clean"), PathBuf::from("log.txt")]);
        }
        other => panic!("expected named conflict: {other:?}"),
    }
    f.assert_state(&before);
}

#[test]
fn missing_onto_is_typed_refusal_before_any_replay_or_commit() {
    let f = Fixture::new();
    let contents = f.tree(&[("file", b"base\n")]);
    let base = f.commit(&contents, &[], "base\n", &author("Base", "1700000000 +0000"));
    let tip = f.commit(&contents, std::slice::from_ref(&base), "topic\n", &author("Topic", "1700000100 +0000"));
    f.anchor(&base, &tip);
    let missing = Oid::parse(&"0".repeat(40)).unwrap();
    let before = f.state();
    assert_eq!(f.replay(&base, "refs/heads/topic", &missing).unwrap_err(), JoinError::OntoMissing(missing));
    f.assert_state(&before);
}

#[test]
fn join_fast_forwards_only_the_zone_and_repeat_is_joined_without_another_op() {
    let f = Fixture::new();
    let initial = f.tree(&[("file", b"base\n")]);
    let base = f.commit(&initial, &[], "base\n", &author("Base", "1700000000 +0000"));
    let changed = f.tree(&[("file", b"request\n")]);
    let tip = f.commit(&changed, std::slice::from_ref(&base), "request\n", &author("Topic", "1700000100 -0530"));
    join_refs(&f, &base, &tip);
    let before = f.state();
    assert_eq!(f.join(REQUEST_REF, JOIN_ACTOR).unwrap(),
        JoinAnswer::FastForwarded { zone_ref: ZONE_REF.into(), from: base.clone(), to: tip.clone() });
    let expected = (moved_refs(&before.0, ZONE_REF, &base, &tip), before.1, before.2);
    f.assert_state(&expected);
    let records = f.records();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].phase, OpPhase::Intent);
    assert_eq!(records[1].phase, OpPhase::Done);
    assert_eq!(records[1].kind, "join-fast-forward");
    assert_eq!(records[1].result, Some(OpResult::Moved));
    assert_eq!(records[1].moves, vec![RefMove { refname: ZONE_REF.into(), old: Some(base), new: tip.clone() }]);
    assert_eq!(records[1].actor, JOIN_ACTOR);
    assert_eq!(f.join(REQUEST_REF, JOIN_ACTOR).unwrap(),
        JoinAnswer::Joined { zone_ref: ZONE_REF.into(), request_tip: tip });
    f.assert_state(&expected);
    assert_eq!(f.records(), records);
}

#[test]
fn join_rebases_a_moved_zone_and_stops_with_only_the_request_ref_moved() {
    let f = Fixture::new();
    let base_tree = f.tree(&[("file", b"base\n")]);
    let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
    let topic_tree = f.tree(&[("file", b"request\n")]);
    let message = "request change\n\nWuji-Request: task\nWuji-Zone: it-zone\n";
    let topic = f.commit(&topic_tree, std::slice::from_ref(&base), message, &author("Zoë", "1700000100 -0530"));
    let zone_tree = f.tree(&[("file", b"base\n"), ("upstream", b"zone change\n")]);
    let zone = f.commit(&zone_tree, &[base], "zone moved\n", &author("Zone", "1700000200 +0000"));
    join_refs(&f, &zone, &topic);
    let before = f.state();
    let new = match f.join(REQUEST_REF, JOIN_ACTOR).unwrap() {
        JoinAnswer::Rebased { request_ref, from, to, folder_tree: None, .. } => {
            assert_eq!(request_ref, REQUEST_REF);
            assert_eq!(from, topic);
            to
        }
        other => panic!("must stop after request rebase: {other:?}"),
    };
    assert_ne!(new, topic);
    let info = f.git.commit_info(&new).unwrap();
    assert_eq!(info.parents, vec![zone.clone()]);
    assert_eq!(info.tree, f.tree(&[("file", b"request\n"), ("upstream", b"zone change\n")]));
    assert_eq!(info.message, message);
    assert_eq!(info.author, author("Zoë", "1700000100 -0530"));
    assert_eq!(f.git.read_ref(ZONE_REF).unwrap(), Some(zone));
    let after = f.state();
    assert_eq!(after.0, moved_refs(&before.0, REQUEST_REF, &topic, &new));
    assert_eq!(after.1, before.1);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(new));
    assert_eq!(f.read("file").unwrap(), b"request\n");
    assert!(f.read("upstream").is_none(), "the caller, not join, checks out the replayed request");
    let records = f.records();
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|record| record.kind == "join-rebase"));
    assert_eq!(records[1].phase, OpPhase::Done);
    assert_eq!(records[1].moves[0].refname, REQUEST_REF);
    assert_eq!(records[1].actor, JOIN_ACTOR);
}

#[test]
fn join_conflict_lists_files_writes_exact_resolve_state_and_moves_no_ref() {
    let f = Fixture::new();
    let base_tree = f.tree(&[("conflict file.txt", b"base\n")]);
    let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
    let bad_tree = f.tree(&[("conflict file.txt", b"request\n")]);
    let bad = f.commit(&bad_tree, std::slice::from_ref(&base), "conflicting change\n", &author("Topic", "1700000100 +0000"));
    let later_tree = f.tree(&[("conflict file.txt", b"request\n"), ("later", b"not replayed yet\n")]);
    let tip = f.commit(&later_tree, std::slice::from_ref(&bad), "remaining\n", &author("Later", "1700000200 +0000"));
    let zone_tree = f.tree(&[("conflict file.txt", b"zone\n")]);
    let zone = f.commit(&zone_tree, std::slice::from_ref(&base), "zone moved\n", &author("Zone", "1700000300 +0000"));
    join_refs(&f, &zone, &tip);
    let conflict_tree = f.tree(&[("conflict file.txt", b"zone\n")]);
    let before = f.state();
    let state = match f.join(REQUEST_REF, JOIN_ACTOR).unwrap() {
        JoinAnswer::Conflicted { commit, files, state, .. } => {
            assert_eq!(commit, bad);
            assert_eq!(files, vec![PathBuf::from("conflict file.txt")]);
            state
        }
        other => panic!("expected paused join: {other:?}"),
    };
    assert_eq!(state, f.git.common_dir().unwrap().join("wuji-join.json"));
    let expected = format!("{{\"request_ref\":\"{REQUEST_REF}\",\"request_tip\":\"{tip}\",\"onto\":\"{zone}\",\"replayed_tip\":\"{zone}\",\"commit\":\"{bad}\",\"tree\":\"{conflict_tree}\",\"remaining\":[\"{tip}\"],\"files\":[\"conflict file.txt\"],\"all_files\":[\"conflict file.txt\"],\"files_written\":false,\"rebased_to\":null,\"folder_tree\":null}}\n");
    assert_eq!(String::from_utf8(f.files.read(&state).unwrap().unwrap()).unwrap(), expected);
    f.assert_state(&before);
    assert!(f.records().is_empty());
}

#[test]
fn join_missing_zone_or_request_is_named_without_history() {
    for missing_zone in [true, false] {
        let f = Fixture::new();
        let contents = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&contents, &[], "base\n", &author("Base", "1700000000 +0000"));
        let topic = f.commit(&contents, std::slice::from_ref(&base), "request\n", &author("Topic", "1700000100 +0000"));
        join_refs(&f, &base, &topic);
        f.checkout("refs/heads/main");
        f.delete_ref(if missing_zone { ZONE_REF } else { REQUEST_REF });
        let before = f.state();
        match (missing_zone, f.join(REQUEST_REF, JOIN_ACTOR).unwrap_err()) {
            (true, JoinRunError::ZoneMissing(name)) => assert_eq!(name, ZONE_REF),
            (false, JoinRunError::RequestMissing(name)) => assert_eq!(name, REQUEST_REF),
            (_, other) => panic!("wrong missing-ref refusal: {other:?}"),
        }
        f.assert_state(&before);
        assert!(f.records().is_empty());
    }
}

#[test]
fn fallback_refuses_empty_author_date_naming_the_original_commit() {
    let f = Fixture::new();
    let base_tree = f.tree(&[("x", b"base\n"), ("y", b"base\n")]);
    let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
    let onto_tree = f.tree(&[("x", b"onto\n"), ("y", b"base\n")]);
    let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000100 +0000"));
    let malformed_tree = f.tree(&[("x", b"base\n"), ("y", b"request\n")]);
    let malformed = f.commit(&malformed_tree, std::slice::from_ref(&base), "request with empty date\n",
        &Person { name: "No Date".into(), email: "no-date@example.invalid".into(), date: Some(String::new()) });
    let conflicting_tree = f.tree(&[("x", b"request\n"), ("y", b"request\n")]);
    let conflicting = f.commit(&conflicting_tree, std::slice::from_ref(&malformed), "conflicts with onto\n", &author("Topic", "1700000200 +0000"));
    f.anchor(&onto, &conflicting);
    let before = f.state();
    assert_eq!(f.replay(&base, "refs/heads/topic", &onto).unwrap_err(), JoinError::EmptyAuthorDate(malformed));
    f.assert_state(&before);
}

#[test]
fn emptied_commit_drops_and_already_empty_source_commit_is_kept() {
    for (name, keep_emptied) in [("native", false), ("fall-back", true)] {
        let f = Fixture::new();
        let base_tree = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let emptied = f.commit(&onto_tree, std::slice::from_ref(&base), "emptied by onto\n", &author("First", "1700000100 +0000"));
        let empty_source = f.commit(&onto_tree, &[emptied], "empty at source\n", &author("Second", "1700000200 +0000"));
        let third_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"topic\n")]);
        let third = f.commit(&third_tree, &[empty_source], "real third\n", &author("Third", "1700000300 +0000"));
        f.anchor(&onto, &third);
        if keep_emptied {
            f.git.keep_emptied();
        }
        let before = f.state();
        let tip = match f.replay(&base, "refs/heads/topic", &onto).unwrap() {
            ReplayResult::Clean(id) => id,
            other => panic!("expected clean replay, {name}: {other:?}"),
        };
        let tip_info = f.git.commit_info(&tip).unwrap();
        assert_eq!(tip_info.message, "real third\n", "{name}");
        assert_eq!(tip_info.author, author("Third", "1700000300 +0000"), "{name}");
        assert_eq!(tip_info.tree, third_tree, "{name}");
        assert_eq!(tip_info.parents.len(), 1, "{name}");
        let kept = f.git.commit_info(&tip_info.parents[0]).unwrap();
        assert_eq!(kept.message, "empty at source\n", "{name}");
        assert_eq!(kept.author, author("Second", "1700000200 +0000"), "{name}");
        assert_eq!(kept.tree, onto_tree, "{name}");
        assert_eq!(kept.parents, vec![onto.clone()], "the emptied commit must be dropped, {name}");
        f.assert_state(&before);
    }
}

#[test]
fn range_of_only_an_emptied_commit_replays_to_onto() {
    for (name, keep_emptied) in [("native", false), ("fall-back", true)] {
        let f = Fixture::new();
        let base_tree = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let emptied = f.commit(&onto_tree, std::slice::from_ref(&base), "emptied by onto\n", &author("First", "1700000100 +0000"));
        f.anchor(&onto, &emptied);
        if keep_emptied {
            f.git.keep_emptied();
        }
        let before = f.state();
        assert_eq!(f.replay(&base, "refs/heads/topic", &onto).unwrap(), ReplayResult::Clean(onto.clone()), "{name}");
        f.assert_state(&before);
    }
}

#[test]
fn emptied_last_commit_leaves_the_replayed_previous_commit_as_tip() {
    for (name, keep_emptied) in [("native", false), ("fall-back", true)] {
        let f = Fixture::new();
        let base_tree = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto_tree = f.tree(&[("file", b"base\n"), ("u", b"shared\n")]);
        let onto = f.commit(&onto_tree, std::slice::from_ref(&base), "onto\n", &author("Upstream", "1700000400 +0000"));
        let first_tree = f.tree(&[("file", b"base\n"), ("t", b"topic\n")]);
        let first = f.commit(&first_tree, std::slice::from_ref(&base), "real first\n", &author("First", "1700000100 +0000"));
        let last_tree = f.tree(&[("file", b"base\n"), ("t", b"topic\n"), ("u", b"shared\n")]);
        let last = f.commit(&last_tree, &[first], "emptied last\n", &author("Second", "1700000200 +0000"));
        f.anchor(&onto, &last);
        if keep_emptied {
            f.git.keep_emptied();
        }
        let before = f.state();
        let tip = match f.replay(&base, "refs/heads/topic", &onto).unwrap() {
            ReplayResult::Clean(id) => id,
            other => panic!("expected clean replay, {name}: {other:?}"),
        };
        let info = f.git.commit_info(&tip).unwrap();
        assert_eq!(info.message, "real first\n", "the emptied last commit must be dropped, {name}");
        assert_eq!(info.author, author("First", "1700000100 +0000"), "{name}");
        assert_eq!(info.parents, vec![onto.clone()], "{name}");
        assert_eq!(info.tree, last_tree, "{name}");
        f.assert_state(&before);
    }
}

struct Fixture {
    git: &'static GitMemory,
    log: LogMemory<'static, GitMemory>,
    files: Arc<Memory>,
    top: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let top = PathBuf::from(TOP);
        let files = Arc::new(Memory::new());
        let git: &'static GitMemory = Box::leak(Box::new(GitMemory::new(&top).with_files(files.clone())));
        Self { git, log: LogMemory::new(git), files, top }
    }
    fn tree(&self, files: &[(&str, &[u8])]) -> Oid {
        let blobs: Vec<(String, Oid)> = files.iter()
            .map(|(path, bytes)| ((*path).to_string(), self.git.write_blob(bytes).unwrap()))
            .collect();
        self.git.tree_of_files(&blobs).unwrap()
    }
    fn commit(&self, tree: &Oid, parents: &[Oid], message: &str, author: &Person) -> Oid {
        self.git.commit_tree(tree, parents, message, Some(author), None).unwrap()
    }
    fn blob_id(&self, commit_or_tree: &Oid, path: &str) -> Option<Oid> {
        self.git.tree_entry(commit_or_tree, Path::new(path)).unwrap()
    }
    fn blob_opt(&self, commit_or_tree: &Oid, path: &str) -> Option<Vec<u8>> {
        self.blob_id(commit_or_tree, path).map(|id| self.git.object_bytes(&[id]).unwrap().remove(0))
    }
    fn blob(&self, commit_or_tree: &Oid, path: &str) -> Vec<u8> {
        self.blob_opt(commit_or_tree, path).unwrap()
    }
    fn names(&self, tree: &Oid) -> Vec<PathBuf> {
        self.git.changed_files(&self.tree(&[]), tree).unwrap()
    }
    fn committer(&self, commit: &Oid) -> String {
        let text = String::from_utf8(self.git.object_bytes(std::slice::from_ref(commit)).unwrap().remove(0)).unwrap();
        let line = text.lines().find_map(|line| line.strip_prefix("committer ")).unwrap();
        line[..=line.rfind('>').unwrap()].to_string()
    }
    fn set_ref(&self, name: &str, new: &Oid) {
        let update = RefUpdate { refname: name.into(), old: self.git.read_ref(name).unwrap(), new: new.clone() };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }
    fn delete_ref(&self, name: &str) {
        let update = RefUpdate { refname: name.into(), old: self.git.read_ref(name).unwrap(), new: Oid::parse(&"0".repeat(40)).unwrap() };
        assert_eq!(self.git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
    }
    fn head_on(&self, refname: &str) {
        self.git.put_on_branch(&self.top, refname, None).unwrap();
    }
    fn checkout(&self, refname: &str) {
        self.head_on(refname);
        self.git.worktree_fill(&self.top).unwrap();
    }
    fn anchor(&self, onto: &Oid, topic: &Oid) {
        self.set_ref("refs/heads/main", onto);
        self.set_ref("refs/heads/topic", topic);
        self.checkout("refs/heads/main");
        self.write("local-only", b"local work must survive\n");
    }
    fn files_read(&self, path: &Path) -> Option<Vec<u8>> {
        self.files.read(path).unwrap()
    }
    fn files_write(&self, path: &Path, bytes: &[u8]) {
        self.files.write_whole(path, bytes).unwrap();
    }
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.files_read(&self.top.join(path))
    }
    fn write(&self, path: &str, bytes: &[u8]) {
        self.files_write(&self.top.join(path), bytes);
    }
    fn git_ref(&self, name: &str) -> Option<Oid> {
        self.git.read_ref(name).unwrap()
    }
    fn index_tree(&self) -> Oid {
        self.git.index_tree(&self.top).unwrap()
    }
    fn set_index(&self, tree: &Oid) {
        self.git.set_index(&self.top, tree).unwrap();
    }
    fn index_blob(&self, path: &str) -> Option<Oid> {
        self.blob_id(&self.index_tree(), path)
    }
    fn state(&self) -> State {
        (self.git.list_refs("").unwrap(), self.index_tree(), self.git.rev_parse("HEAD").unwrap())
    }
    fn assert_state(&self, before: &State) {
        assert_eq!(&self.state(), before);
        assert_eq!(self.read("local-only").unwrap(), b"local work must survive\n");
    }
    fn records(&self) -> Vec<OpRecord> {
        self.log.read_op_log().unwrap().records
    }
    fn valued(&self) -> Vec<ValuedRecord> {
        self.log.read_valued_log().unwrap().records
    }
    fn join(&self, request_ref: &str, actor: &str) -> Result<JoinAnswer, JoinRunError> {
        join_settling(self.git, &self.log, &*self.files, &self.top, JOIN_ZONE, request_ref, actor, &no_receipts())
            .map(|settled| settled.answer)
    }
    fn replay(&self, base: &Oid, refname: &str, onto: &Oid) -> Result<ReplayResult, JoinError> {
        replay_settling(self.git, &*self.files, base, refname, onto, &no_receipts()).map(|settled| settled.answer)
    }
}

fn never(_: &Path) -> bool {
    false
}

fn no_receipts() -> Receipts<'static> {
    Receipts(&never)
}

fn author(name: &str, date: &str) -> Person {
    Person { name: name.into(), email: "author@example.invalid".into(), date: Some(date.into()) }
}

fn join_refs(f: &Fixture, zone: &Oid, topic: &Oid) {
    f.set_ref(ZONE_REF, zone);
    f.set_ref(REQUEST_REF, topic);
    f.anchor(topic, topic);
    f.checkout(REQUEST_REF);
}

fn moved_refs(before: &[(Oid, String)], name: &str, old: &Oid, new: &Oid) -> Vec<(Oid, String)> {
    assert!(before.contains(&(old.clone(), name.to_string())));
    before.iter()
        .map(|(id, refname)| (if refname == name { new.clone() } else { id.clone() }, refname.clone()))
        .collect()
}
