use super::{author, join_refs, no_receipts, Fixture, REQUEST_REF, ZONE_REF};
use wuji_types::{JoinAnswer, MergeTreeOutcome, OpPhase, OpRecord, Oid, RefMove, JoinError, JoinRunError};
use join::resolve_on_base_settling;
use std::path::PathBuf;
use wuji_api::{GitHistory, GitObjects};

mod continue_line;
mod remembered;
mod put_back;
mod outcomes;
mod unusual_paths;
mod interrupted;
mod folder_trees;

const ACTOR: &str = "resolve-integration-caller";
struct Paused { f: Fixture, path: String, base: Oid, bad: Oid, tip: Oid, zone: Oid, extras: Vec<Oid> }
impl Paused {
    fn new(kind: &str) -> Self { Self::named("conflict", kind) }
    fn named(path: &str, kind: &str) -> Self {
        let f = Fixture::new();
        let base_tree = f.tree(&[(path, b"base\n"), ("outside", b"old outside\n"), ("second", b"base second\n")]);
        let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
        let bad_tree = f.tree(&[(path, b"request\n"), ("outside", b"old outside\n"), ("second", b"base second\n")]);
        let bad = f.commit(&bad_tree, std::slice::from_ref(&base), "conflicted message\n", &author("Zoë", "1700000100 -0530"));
        let mut tip = bad.clone(); let mut extras = Vec::new();
        if kind != "none" {
            let one_tree = f.tree(&[(path, b"request\n"), ("outside", b"old outside\n"), ("second", b"base second\n"), ("one", b"one\n")]);
            let one = f.commit(&one_tree, &[tip], "one message\n", &author("One", "1700000200 +0000"));
            let second: &[u8] = if kind == "conflict" { b"request second\n" } else { b"base second\n" };
            let two_tree = f.tree(&[(path, b"request\n"), ("outside", b"old outside\n"), ("second", second), ("one", b"one\n"), ("two", b"two\n")]);
            tip = f.commit(&two_tree, std::slice::from_ref(&one), "two message\n", &author("Two", "1700000300 +0000"));
            extras = vec![one, tip.clone()];
        }
        let second: &[u8] = if kind == "conflict" { b"zone second\n" } else { b"base second\n" };
        let zone_tree = f.tree(&[(path, b"zone\n"), ("outside", b"advanced zone work\n"), ("second", second)]);
        let zone = f.commit(&zone_tree, std::slice::from_ref(&base), "zone message\n", &author("Zone", "1700000400 +0000"));
        join_refs(&f, &zone, &tip);
        let r = Self { f, path: path.into(), base, bad, tip, zone, extras };
        let answer = r.f.join(REQUEST_REF, ACTOR).unwrap();
        assert!(matches!(answer, JoinAnswer::Conflicted { commit, ref files, .. } if commit == r.bad && files == &vec![PathBuf::from(path)]));
        r
    }
    fn state_path(&self) -> PathBuf { self.f.top.join(".git/wuji-join.json") }
    fn state_text(&self) -> String { String::from_utf8(self.f.files_read(&self.state_path()).unwrap()).unwrap() }
    fn log(&self) -> Vec<OpRecord> { self.f.records() }
    fn resolve(&self, tree: &Oid) -> Result<JoinAnswer, JoinRunError> {
        resolve_on_base_settling(self.f.git, &self.f.log, &*self.f.files, &self.f.top, tree, ACTOR, &no_receipts())
            .map(|settled| settled.answer.0)
    }
    fn caller_tree(&self) -> Oid {
        self.f.tree(&[(&self.path, b"resolved\n"), ("outside", b"unrelated caller edit\n"), ("second", b"caller second\n")])
    }
    fn first(&self) {
        let outside = self.f.read("outside");
        let outside_entry = self.f.index_blob("outside");
        let MergeTreeOutcome::Conflicted { tree, .. } = self.f.git.merge_tree(&self.zone, Some(&self.base), &self.zone, &self.bad).unwrap() else { panic!("fixture must conflict") };
        let expected_bytes = self.f.blob(&tree, &self.path);
        let answer = self.resolve(&self.caller_tree()).unwrap();
        assert!(matches!(answer, JoinAnswer::FilesWritten { commit, files, skipped, gitlinks }
            if commit == self.bad && files == vec![PathBuf::from(&self.path)] && skipped.is_empty() && gitlinks.is_empty()));
        assert_eq!(self.f.read(&self.path).unwrap(), expected_bytes, "write the conflicted tree's version of the path");
        assert_eq!(self.f.read("outside"), outside);
        assert_eq!(self.f.index_blob("outside"), outside_entry);
        assert!(self.state_text().contains("\"files_written\":true"));
    }
    fn replace_state(&self, old: &str, new: &str) {
        let text = self.state_text(); assert_eq!(text.matches(old).count(), 1);
        self.f.files_write(&self.state_path(), text.replacen(old, new, 1).as_bytes());
    }
}
fn rebased(answer: JoinAnswer, from: &Oid) -> Oid {
    match answer { JoinAnswer::Rebased { request_ref, from: actual, to, folder_tree: Some(_), .. } => { assert_eq!(request_ref, REQUEST_REF); assert_eq!(&actual, from); to }, other => panic!("expected resolved rebase with folder_tree: {other:?}") }
}
fn assert_one_rebase(r: &Paused, to: &Oid) {
    let records: Vec<_> = r.log().into_iter().filter(|record| record.kind == "join-rebase").collect();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].phase, OpPhase::Intent); assert_eq!(records[1].phase, OpPhase::Done);
    for record in records {
        assert_eq!(record.actor, ACTOR);
        assert_eq!(record.moves, vec![RefMove { refname: REQUEST_REF.into(), old: Some(r.tip.clone()), new: to.clone() }]);
    }
    assert_eq!(r.f.git_ref(REQUEST_REF), Some(to.clone()));
    assert_eq!(r.f.git_ref(ZONE_REF), Some(r.zone.clone()));
    assert!(r.f.files_read(&r.state_path()).is_none());
}
