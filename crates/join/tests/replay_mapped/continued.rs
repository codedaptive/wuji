// codechi:test zit
use crate::support::{author, mapped, Fixture, TOPIC};
use join::replay_mapped_continued_settling;
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRepo};
use wuji_types::{JoinError, MappedCommit, MergeTreeOutcome, Oid, Person, Receipts, ReplayResult};

fn person(name: &str) -> Person {
    author(name, "1700000000 +0000")
}

struct Case {
    f: Fixture,
    base: Oid,
    onto: Oid,
    source: Vec<Oid>,
}

impl Case {
    fn new(second_conflicts: bool) -> Self {
        let f = Fixture::new();
        let base = f.commit(&[("a", b"base a\n"), ("b", b"base b\n"), ("c", b"base c\n")], &[], "base\n", &person("Base"));
        let first = f.commit(&[("a", b"topic a\n"), ("b", b"base b\n"), ("c", b"base c\n")], &[&base], "first\n", &person("First"));
        let middle = f.commit(&[("a", b"topic a\n"), ("b", b"base b\n"), ("c", b"base c\n"), ("middle", b"middle\n")], &[&first], "middle\n", &person("Middle"));
        let (b, c): (&[u8], &[u8]) = if second_conflicts { (b"topic b\n", b"base c\n") } else { (b"base b\n", b"topic c\n") };
        let second = f.commit(&[("a", b"topic a\n"), ("b", b), ("c", c), ("middle", b"middle\n")], &[&middle], "second\n", &person("Second"));
        let last = f.commit(&[("a", b"topic a\n"), ("b", b), ("c", c), ("middle", b"middle\n"), ("last", b"last\n")], &[&second], "last\n", &person("Last"));
        let onto = f.commit(&[("a", b"onto a\n"), ("b", b"onto b\n"), ("c", b"base c\n")], &[&base], "onto\n", &person("Onto"));
        f.anchor(&onto, &last);
        Self { f, base, onto, source: vec![first, middle, second, last] }
    }

    fn pause(&self, drop_source: bool) -> (Oid, Oid, Vec<Oid>) {
        let before = self.f.refs();
        let out = mapped(&self.f, &self.base, &self.onto).unwrap();
        assert_eq!(self.f.refs(), before);
        assert!(out.mapped.is_empty());
        let ReplayResult::Conflicted { commit, replayed_tip, remaining, files, .. } = out.result else { panic!("first replay should conflict") };
        assert_eq!(commit, self.source[0]);
        assert_eq!(replayed_tip, self.onto);
        assert_eq!(remaining, self.source[1..]);
        assert_eq!(files, vec![PathBuf::from("a")]);
        let a: &[u8] = if drop_source { b"onto a\n" } else { b"resolved a\n" };
        let resolved = self.f.commit(&[("a", a), ("b", b"onto b\n"), ("c", b"base c\n")], &[&replayed_tip], "first\n", &person("First"));
        (resolved, replayed_tip, remaining)
    }

    fn remember_second(&self) {
        let key = format!("{}-{}-{}", self.f.blob_id(&self.base, "b"), self.f.blob_id(&self.onto, "b"), self.f.blob_id(&self.source[2], "b"));
        let answer = self.f.blob_id(&self.f.tree(&[("b", b"remembered b\n")]), "b");
        let entry = self.f.git.common_dir().unwrap().join("wuji").join("resolutions").join(key);
        self.f.files.write_whole(&entry, format!("{answer}\n").as_bytes()).unwrap();
    }
}

fn entry(source: &Oid, replayed: &Oid) -> MappedCommit {
    MappedCommit { source: source.clone(), replayed: replayed.clone() }
}

fn assert_commit(c: &Case, id: &Oid, parent: &Oid, message: &str, who: &str, files: &[(&str, &[u8])]) {
    let info = c.f.git.commit_info(id).unwrap();
    assert_eq!(info.parents, vec![parent.clone()]);
    assert_eq!(info.message, message);
    assert_eq!(info.author, person(who));
    assert_eq!(info.tree, c.f.tree(files));
}

fn clean_case(drop_source: bool, empty_remaining: bool) {
    let c = Case::new(false);
    let (resolved, replayed_tip, remaining) = c.pause(drop_source);
    let expected_first = if drop_source { &replayed_tip } else { &resolved };
    let refs = c.f.refs();
    let remaining = if empty_remaining { &[][..] } else { &remaining[..] };
    let answer = replay_mapped_continued_settling(&c.f.git, &c.onto, &c.source[0], &resolved, &replayed_tip, remaining, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(c.f.refs(), refs);
    assert!(answer.settled.is_empty());
    let mapped = &answer.answer.mapped;
    assert_eq!(mapped.len(), if empty_remaining { 1 } else { 4 });
    assert_eq!(mapped[0], entry(&c.source[0], expected_first));
    if empty_remaining {
        assert_eq!(answer.answer.result, ReplayResult::Clean(expected_first.clone()));
        return;
    }
    let a: &[u8] = if drop_source { b"onto a\n" } else { b"resolved a\n" };
    if !drop_source {
        assert_commit(&c, &mapped[0].replayed, &replayed_tip, "first\n", "First", &[("a", b"resolved a\n"), ("b", b"onto b\n"), ("c", b"base c\n")]);
    }
    assert_eq!(mapped[1].source, c.source[1]);
    assert_eq!(mapped[2].source, c.source[2]);
    assert_eq!(mapped[3].source, c.source[3]);
    assert_commit(&c, &mapped[1].replayed, expected_first, "middle\n", "Middle", &[("a", a), ("b", b"onto b\n"), ("c", b"base c\n"), ("middle", b"middle\n")]);
    assert_commit(&c, &mapped[2].replayed, &mapped[1].replayed, "second\n", "Second", &[("a", a), ("b", b"onto b\n"), ("c", b"topic c\n"), ("middle", b"middle\n")]);
    assert_commit(&c, &mapped[3].replayed, &mapped[2].replayed, "last\n", "Last", &[("a", a), ("b", b"onto b\n"), ("c", b"topic c\n"), ("middle", b"middle\n"), ("last", b"last\n")]);
    assert_eq!(answer.answer.result, ReplayResult::Clean(mapped[3].replayed.clone()));
}

macro_rules! clean_row {
    ($name:ident, $drop:expr, $empty:expr) => {
        #[test]
        fn $name() { clean_case($drop, $empty); }
    };
}
clean_row!(continues_clean_and_maps_each_commit, false, false);
clean_row!(drops_emptied_resolution_before_continuing, true, false);
clean_row!(empty_remaining_keeps_resolution, false, true);
clean_row!(empty_remaining_drops_emptied_resolution, true, true);

#[test]
fn continues_across_bridge_after_resolution() {
    let f = Fixture::new();
    let partner = f.commit(&[("a", b"base\n")], &[], "partner\n", &person("Partner"));
    let base = f.commit(&[("a", b"base\n")], &[&partner], "base\n", &person("Base"));
    let first = f.commit(&[("a", b"topic\n")], &[&base], "first\n", &person("First"));
    let bridge = f.commit(&[("a", b"topic\n")], &[&first, &partner], "bridge\n", &person("Bridge"));
    let onto = f.commit(&[("a", b"onto\n"), ("z", b"keep\n")], &[&base], "onto\n", &person("Onto"));
    f.anchor(&onto, &bridge);
    let paused = mapped(&f, &base, &onto).unwrap();
    assert!(paused.mapped.is_empty());
    let ReplayResult::Conflicted { commit, replayed_tip, remaining, files, .. } = paused.result else { panic!("replay should conflict") };
    assert_eq!(commit, first);
    assert_eq!(replayed_tip, onto);
    assert_eq!(remaining, vec![bridge.clone()]);
    assert_eq!(files, vec![PathBuf::from("a")]);
    let resolved = f.commit(&[("a", b"resolved\n"), ("z", b"keep\n")], &[&onto], "first\n", &person("First"));
    let continued = replay_mapped_continued_settling(&f.git, &onto, &commit, &resolved, &replayed_tip, &remaining, &Receipts(&|_: &Path| false)).unwrap();
    assert!(continued.settled.is_empty());
    assert_eq!(continued.answer.mapped.len(), 2);
    assert_eq!(continued.answer.mapped[0], entry(&first, &resolved));
    let remade = &continued.answer.mapped[1].replayed;
    assert_eq!(continued.answer.mapped[1], entry(&bridge, remade));
    assert_ne!(*remade, bridge);
    let info = f.git.commit_info(remade).unwrap();
    assert_eq!(info.parents, vec![resolved, partner]);
    assert_eq!(info.tree, f.tree(&[("a", b"resolved\n"), ("z", b"keep\n")]));
    assert_eq!(info.message, "bridge\n");
    assert_eq!(info.author, person("Bridge"));
    assert_eq!(continued.answer.result, ReplayResult::Clean(remade.clone()));
}

fn conflict_case(remember: bool, settle: bool) {
    let c = Case::new(true);
    let (resolved, replayed_tip, remaining) = c.pause(false);
    if remember { c.remember_second(); }
    let refs = c.f.refs();
    let answer = replay_mapped_continued_settling(&c.f.git, &c.onto, &c.source[0], &resolved, &replayed_tip, &remaining, &Receipts(&|path: &Path| settle && path == Path::new("b"))).unwrap();
    assert_eq!(c.f.refs(), refs);
    let mapped = &answer.answer.mapped;
    assert_eq!(mapped[0], entry(&c.source[0], &resolved));
    assert_eq!(mapped[1].source, c.source[1]);
    assert_commit(&c, &mapped[1].replayed, &resolved, "middle\n", "Middle", &[("a", b"resolved a\n"), ("b", b"onto b\n"), ("c", b"base c\n"), ("middle", b"middle\n")]);
    if settle {
        assert_eq!(answer.settled, vec![PathBuf::from("b")]);
        assert_eq!(mapped.len(), 4);
        assert_eq!(mapped[2], entry(&c.source[2], &mapped[1].replayed));
        assert_eq!(mapped[3].source, c.source[3]);
        assert_commit(&c, &mapped[3].replayed, &mapped[1].replayed, "last\n", "Last", &[("a", b"resolved a\n"), ("b", b"onto b\n"), ("c", b"base c\n"), ("middle", b"middle\n"), ("last", b"last\n")]);
        assert_eq!(answer.answer.result, ReplayResult::Clean(mapped[3].replayed.clone()));
        return;
    }
    assert!(answer.settled.is_empty());
    assert_eq!(mapped.len(), 2);
    let ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } = &answer.answer.result else { panic!("second replay should conflict") };
    assert_eq!(*commit, c.source[2]);
    assert_eq!(*replayed_tip, mapped[1].replayed);
    assert_eq!(*remaining, vec![c.source[3].clone()]);
    assert_eq!(*files, vec![PathBuf::from("b")]);
    let merged = c.f.git.merge_tree(&c.onto, Some(&c.source[1]), &mapped[1].replayed, &c.source[2]).unwrap();
    assert_eq!(merged, MergeTreeOutcome::Conflicted { tree: tree.clone(), files: files.clone() });
}

#[test]
fn second_conflict_reports_unreplayed_commits_and_mapping() { conflict_case(false, false); }

#[test]
fn second_conflict_ignores_remembered_resolution() { conflict_case(true, false); }

#[test]
fn remaining_receipt_settles_to_running_tip() { conflict_case(false, true); }

#[test]
fn resolved_commit_finishes_continued_mapped_replay_cleanly() {
    let mut c = Case::new(false);
    let message = "first\n\nWuji-Change-Id: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nWuji-Zone: topic\n";
    let mut parent = c.base.clone();
    for (i, source) in c.source.iter_mut().enumerate() {
        let info = c.f.git.commit_info(source).unwrap();
        let text = if i == 0 { message } else { &info.message };
        *source = c.f.git.commit_tree(&info.tree, &[parent], text, Some(&info.author), Some(&person("Committer"))).unwrap();
        parent = source.clone();
    }
    c.f.set_ref(TOPIC, &c.source[3]);
    let refs = c.f.refs();
    let pause = mapped(&c.f, &c.base, &c.onto).unwrap();
    assert!(pause.mapped.is_empty());
    let ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } = pause.result else {
        panic!("first replay should conflict")
    };
    assert_eq!(commit, c.source[0]);
    assert_eq!(replayed_tip, c.onto);
    assert_eq!(remaining, c.source[1..]);
    assert_eq!(files, vec![PathBuf::from("a")]);
    let caller_tree = c.f.tree(&[("a", b"resolved a\n")]);
    let resolved_tree = c.f.git.tree_with_paths_answered(&tree, &caller_tree, &files).unwrap();
    assert_eq!(resolved_tree, c.f.tree(&[("a", b"resolved a\n"), ("b", b"onto b\n"), ("c", b"base c\n")]));
    let resolved = join::resolved_commit_of(&c.f.git, &commit, &replayed_tip, &resolved_tree).unwrap();
    let info = c.f.git.commit_info(&resolved).unwrap();
    assert_eq!(info.parents, vec![replayed_tip.clone()]);
    assert_eq!(info.message, message);
    assert_eq!(info.author, person("First"));
    assert_eq!(info.tree, resolved_tree);
    let answer = replay_mapped_continued_settling(&c.f.git, &c.onto, &commit, &resolved, &replayed_tip, &remaining, &Receipts(&|_: &Path| false)).unwrap();
    assert!(answer.settled.is_empty());
    let mapped = &answer.answer.mapped;
    assert_eq!(mapped.len(), 4);
    assert_eq!(mapped[0], entry(&commit, &resolved));
    assert_eq!(mapped[1].source, c.source[1]);
    assert_eq!(mapped[2].source, c.source[2]);
    assert_eq!(mapped[3].source, c.source[3]);
    assert_commit(&c, &mapped[1].replayed, &resolved, "middle\n", "Middle", &[("a", b"resolved a\n"), ("b", b"onto b\n"), ("c", b"base c\n"), ("middle", b"middle\n")]);
    assert_commit(&c, &mapped[2].replayed, &mapped[1].replayed, "second\n", "Second", &[("a", b"resolved a\n"), ("b", b"onto b\n"), ("c", b"topic c\n"), ("middle", b"middle\n")]);
    assert_commit(&c, &mapped[3].replayed, &mapped[2].replayed, "last\n", "Last", &[("a", b"resolved a\n"), ("b", b"onto b\n"), ("c", b"topic c\n"), ("middle", b"middle\n"), ("last", b"last\n")]);
    assert_eq!(answer.answer.result, ReplayResult::Clean(mapped[3].replayed.clone()));
    assert_eq!(c.f.refs(), refs);
}

#[test]
fn missing_onto_is_refused_before_missing_inputs() {
    let c = Case::new(false);
    let missing = Oid::parse(&"1".repeat(40)).unwrap();
    let refs = c.f.refs();
    let answer = replay_mapped_continued_settling(&c.f.git, &missing, &missing, &missing, &missing, std::slice::from_ref(&missing), &Receipts(&|_: &Path| false));
    assert_eq!(c.f.refs(), refs);
    assert_eq!(answer.unwrap_err(), JoinError::OntoMissing(missing));
}