// codechi:test rit
//! Continued mapped replay against real commits in isolated repositories.
use gitio::{Git, Oid, Person};
use join::{replay_mapped_continued_settling, JoinError, MappedCommit, Receipts, ReplayResult};
use std::{fs, path::{Path, PathBuf}};
use testkit::{raw_git, RawGitOpts, TestRepo};

const TOPIC: &str = "refs/heads/topic";

fn person(name: &str) -> Person {
    Person { name: name.into(), email: "author@example.invalid".into(), date: Some("1700000000 +0000".into()) }
}

fn oid(bytes: &[u8]) -> Oid {
    Oid::parse(std::str::from_utf8(bytes).unwrap().trim()).unwrap()
}

struct Fixture {
    repo: TestRepo,
    git: Git,
    base: Oid,
    onto: Oid,
    source: Vec<Oid>,
}

impl Fixture {
    fn new(second_conflicts: bool) -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        let mut f = Self { repo, git, base: Oid::parse(&"0".repeat(40)).unwrap(), onto: Oid::parse(&"0".repeat(40)).unwrap(), source: Vec::new() };
        f.run(&["config", "user.name", "Committer"]);
        f.run(&["config", "user.email", "committer@example.invalid"]);
        f.base = f.commit(&[("a", "base a\n"), ("b", "base b\n"), ("c", "base c\n")], &[], "base\n", "Base");
        f.source.push(f.commit(&[("a", "topic a\n"), ("b", "base b\n"), ("c", "base c\n")], std::slice::from_ref(&f.base), "first\n", "First"));
        f.source.push(f.commit(&[("a", "topic a\n"), ("b", "base b\n"), ("c", "base c\n"), ("middle", "middle\n")], std::slice::from_ref(&f.source[0]), "middle\n", "Middle"));
        let (b, c) = if second_conflicts { ("topic b\n", "base c\n") } else { ("base b\n", "topic c\n") };
        f.source.push(f.commit(&[("a", "topic a\n"), ("b", b), ("c", c), ("middle", "middle\n")], std::slice::from_ref(&f.source[1]), "second\n", "Second"));
        f.source.push(f.commit(&[("a", "topic a\n"), ("b", b), ("c", c), ("middle", "middle\n"), ("last", "last\n")], std::slice::from_ref(&f.source[2]), "last\n", "Last"));
        f.onto = f.commit(&[("a", "onto a\n"), ("b", "onto b\n"), ("c", "base c\n")], std::slice::from_ref(&f.base), "onto\n", "Onto");
        f.run(&["update-ref", TOPIC, f.source[3].as_str()]);
        f.run(&["update-ref", "refs/heads/main", f.onto.as_str()]);
        f
    }

    fn run(&self, args: &[&str]) -> Vec<u8> {
        raw_git(&self.repo.path, args, &RawGitOpts::default()).stdout
    }

    fn tree(&self, files: &[(&str, &str)]) -> Oid {
        let opts = RawGitOpts { env: vec![("GIT_INDEX_FILE".into(), self.repo.path.join(".git/oracle-index").into_os_string())], ..RawGitOpts::default() };
        raw_git(&self.repo.path, &["read-tree", "--empty"], &opts);
        for (path, bytes) in files {
            let blob = raw_git(&self.repo.path, &["hash-object", "-w", "--stdin"], &RawGitOpts { stdin: Some(bytes.as_bytes().to_vec()), ..RawGitOpts::default() });
            raw_git(&self.repo.path, &["update-index", "--add", "--cacheinfo", "100644", oid(&blob.stdout).as_str(), path], &opts);
        }
        oid(&raw_git(&self.repo.path, &["write-tree"], &opts).stdout)
    }

    fn commit(&self, files: &[(&str, &str)], parents: &[Oid], message: &str, author: &str) -> Oid {
        self.git.commit_tree(&self.tree(files), parents, message, Some(&person(author)), Some(&person("Committer"))).unwrap()
    }

    fn refs(&self) -> Vec<u8> { self.run(&["for-each-ref", "--format=%(refname) %(objectname)"]) }

    fn pause(&self, drop_source: bool) -> (Oid, Oid, Vec<Oid>) {
        let before = self.refs();
        let out = join::replay_mapped(&self.git, &self.base, TOPIC, &self.onto).unwrap();
        assert_eq!(self.refs(), before);
        assert!(out.mapped.is_empty());
        let ReplayResult::Conflicted { commit, replayed_tip, remaining, files, .. } = out.result else { panic!("first replay should conflict") };
        assert_eq!(commit, self.source[0]);
        assert_eq!(replayed_tip, self.onto);
        assert_eq!(remaining, self.source[1..]);
        assert_eq!(files, vec![PathBuf::from("a")]);
        let resolved = self.commit(&[("a", if drop_source { "onto a\n" } else { "resolved a\n" }), ("b", "onto b\n"), ("c", "base c\n")], std::slice::from_ref(&replayed_tip), "first\n", "First");
        (resolved, replayed_tip, remaining)
    }

    fn remember_second(&self) {
        let blob = |rev: &Oid| oid(&self.run(&["rev-parse", &format!("{rev}:b")]));
        let answer = self.tree(&[("b", "remembered b\n")]);
        let dir = self.repo.path.join(".git/wuji/resolutions");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("{}-{}-{}", blob(&self.base), blob(&self.onto), blob(&self.source[2]))), format!("{}\n", blob(&answer))).unwrap();
    }
}

fn entry(source: &Oid, replayed: &Oid) -> MappedCommit {
    MappedCommit { source: source.clone(), replayed: replayed.clone() }
}

fn assert_commit(f: &Fixture, id: &Oid, parent: &Oid, message: &str, author: &str, files: &[(&str, &str)]) {
    let info = f.git.commit_info(id).unwrap();
    assert_eq!(info.parents, vec![parent.clone()]);
    assert_eq!(info.message, message);
    assert_eq!(info.author, person(author));
    assert_eq!(info.tree, f.tree(files));
}

fn clean_case(drop_source: bool, empty_remaining: bool) {
    let f = Fixture::new(false);
    let (resolved, replayed_tip, remaining) = f.pause(drop_source);
    let expected_first = if drop_source { &replayed_tip } else { &resolved };
    let refs = f.refs();
    let remaining = if empty_remaining { &[][..] } else { &remaining[..] };
    let answer = replay_mapped_continued_settling(&f.git, &f.onto, &f.source[0], &resolved, &replayed_tip, remaining, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(f.refs(), refs);
    assert!(answer.settled.is_empty());
    let mapped = &answer.answer.mapped;
    assert_eq!(mapped.len(), if empty_remaining { 1 } else { 4 });
    assert_eq!(mapped[0], entry(&f.source[0], expected_first));
    if empty_remaining {
        assert_eq!(answer.answer.result, ReplayResult::Clean(expected_first.clone()));
        return;
    }
    let a = if drop_source { "onto a\n" } else { "resolved a\n" };
    if !drop_source {
        assert_commit(&f, &mapped[0].replayed, &replayed_tip, "first\n", "First", &[("a", "resolved a\n"), ("b", "onto b\n"), ("c", "base c\n")]);
    }
    assert_eq!(mapped[1].source, f.source[1]);
    assert_eq!(mapped[2].source, f.source[2]);
    assert_eq!(mapped[3].source, f.source[3]);
    assert_commit(&f, &mapped[1].replayed, expected_first, "middle\n", "Middle", &[("a", a), ("b", "onto b\n"), ("c", "base c\n"), ("middle", "middle\n")]);
    assert_commit(&f, &mapped[2].replayed, &mapped[1].replayed, "second\n", "Second", &[("a", a), ("b", "onto b\n"), ("c", "topic c\n"), ("middle", "middle\n")]);
    assert_commit(&f, &mapped[3].replayed, &mapped[2].replayed, "last\n", "Last", &[("a", a), ("b", "onto b\n"), ("c", "topic c\n"), ("middle", "middle\n"), ("last", "last\n")]);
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

fn conflict_case(remember: bool, settle: bool) {
    let f = Fixture::new(true);
    let (resolved, replayed_tip, remaining) = f.pause(false);
    if remember { f.remember_second(); }
    let refs = f.refs();
    let answer = replay_mapped_continued_settling(&f.git, &f.onto, &f.source[0], &resolved, &replayed_tip, &remaining, &Receipts(&|path: &Path| settle && path == Path::new("b"))).unwrap();
    assert_eq!(f.refs(), refs);
    let mapped = &answer.answer.mapped;
    assert_eq!(mapped[0], entry(&f.source[0], &resolved));
    assert_eq!(mapped[1].source, f.source[1]);
    assert_commit(&f, &mapped[1].replayed, &resolved, "middle\n", "Middle", &[("a", "resolved a\n"), ("b", "onto b\n"), ("c", "base c\n"), ("middle", "middle\n")]);
    if settle {
        assert_eq!(answer.settled, vec![PathBuf::from("b")]);
        assert_eq!(mapped.len(), 4);
        assert_eq!(mapped[2], entry(&f.source[2], &mapped[1].replayed));
        assert_eq!(mapped[3].source, f.source[3]);
        assert_commit(&f, &mapped[3].replayed, &mapped[1].replayed, "last\n", "Last", &[("a", "resolved a\n"), ("b", "onto b\n"), ("c", "base c\n"), ("middle", "middle\n"), ("last", "last\n")]);
        assert_eq!(answer.answer.result, ReplayResult::Clean(mapped[3].replayed.clone()));
        return;
    }
    assert!(answer.settled.is_empty());
    assert_eq!(mapped.len(), 2);
    let ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } = &answer.answer.result else { panic!("second replay should conflict") };
    assert_eq!(*commit, f.source[2]);
    assert_eq!(*replayed_tip, mapped[1].replayed);
    assert_eq!(*remaining, vec![f.source[3].clone()]);
    assert_eq!(*files, vec![PathBuf::from("b")]);
    let content = String::from_utf8(f.run(&["show", &format!("{tree}:b")])).unwrap();
    assert!(content.contains("<<<<<<<") && content.contains("onto b\n") && content.contains("topic b\n") && content.contains(">>>>>>>"), "{content}");
}

#[test]
fn second_conflict_reports_unreplayed_commits_and_mapping() { conflict_case(false, false); }

#[test]
fn second_conflict_ignores_remembered_resolution() { conflict_case(true, false); }

#[test]
fn remaining_receipt_settles_to_running_tip() { conflict_case(false, true); }

#[test]
fn resolved_commit_finishes_continued_mapped_replay_cleanly() {
    let mut f = Fixture::new(false);
    let message = "first\n\nWuji-Change-Id: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nWuji-Zone: topic\n";
    let mut parent = f.base.clone();
    for (i, source) in f.source.iter_mut().enumerate() {
        let info = f.git.commit_info(source).unwrap();
        let text = if i == 0 { message } else { &info.message };
        *source = f.git.commit_tree(&info.tree, &[parent], text, Some(&info.author), Some(&person("Committer"))).unwrap();
        parent = source.clone();
    }
    f.run(&["update-ref", TOPIC, f.source[3].as_str()]);
    let refs = f.refs();
    let pause = join::replay_mapped(&f.git, &f.base, TOPIC, &f.onto).unwrap();
    assert!(pause.mapped.is_empty());
    let ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } = pause.result else {
        panic!("first replay should conflict")
    };
    assert_eq!(commit, f.source[0]);
    assert_eq!(replayed_tip, f.onto);
    assert_eq!(remaining, f.source[1..]);
    assert_eq!(files, vec![PathBuf::from("a")]);
    let caller_tree = f.tree(&[("a", "resolved a\n")]);
    let resolved_tree = f.git.tree_with_paths_answered(&tree, &caller_tree, &files).unwrap();
    assert_eq!(resolved_tree, f.tree(&[("a", "resolved a\n"), ("b", "onto b\n"), ("c", "base c\n")]));
    let resolved = join::resolved_commit_of(&f.git, &commit, &replayed_tip, &resolved_tree).unwrap();
    let info = f.git.commit_info(&resolved).unwrap();
    assert_eq!(info.parents, vec![replayed_tip.clone()]);
    assert_eq!(info.message, message);
    assert_eq!(info.author, person("First"));
    assert_eq!(info.tree, resolved_tree);
    let answer = replay_mapped_continued_settling(&f.git, &f.onto, &commit, &resolved, &replayed_tip, &remaining, &Receipts(&|_: &Path| false)).unwrap();
    assert!(answer.settled.is_empty());
    let mapped = &answer.answer.mapped;
    assert_eq!(mapped.len(), 4);
    assert_eq!(mapped[0], entry(&commit, &resolved));
    assert_eq!(mapped[1].source, f.source[1]);
    assert_eq!(mapped[2].source, f.source[2]);
    assert_eq!(mapped[3].source, f.source[3]);
    assert_commit(&f, &mapped[1].replayed, &resolved, "middle\n", "Middle", &[("a", "resolved a\n"), ("b", "onto b\n"), ("c", "base c\n"), ("middle", "middle\n")]);
    assert_commit(&f, &mapped[2].replayed, &mapped[1].replayed, "second\n", "Second", &[("a", "resolved a\n"), ("b", "onto b\n"), ("c", "topic c\n"), ("middle", "middle\n")]);
    assert_commit(&f, &mapped[3].replayed, &mapped[2].replayed, "last\n", "Last", &[("a", "resolved a\n"), ("b", "onto b\n"), ("c", "topic c\n"), ("middle", "middle\n"), ("last", "last\n")]);
    assert_eq!(answer.answer.result, ReplayResult::Clean(mapped[3].replayed.clone()));
    assert_eq!(f.refs(), refs);
}

#[test]
fn missing_onto_is_refused_before_missing_inputs() {
    let f = Fixture::new(false);
    let missing = Oid::parse(&"1".repeat(40)).unwrap();
    let refs = f.refs();
    let answer = replay_mapped_continued_settling(&f.git, &missing, &missing, &missing, &missing, std::slice::from_ref(&missing), &Receipts(&|_: &Path| false));
    assert_eq!(f.refs(), refs);
    assert_eq!(answer.unwrap_err(), JoinError::OntoMissing(missing));
}
