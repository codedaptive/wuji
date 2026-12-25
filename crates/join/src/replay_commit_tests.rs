// codechi:test zut
use crate::remembering::Remembering;
use crate::replay_commit::replay_commit;
use crate::step::Step;
use git_memory::GitMemory;
use std::path::PathBuf;
use system_memory::Memory;
use wuji_api::GitObjects;
use wuji_types::{CommitInfo, GitError, JoinError, Oid, Person, Receipts};

pub(super) fn tree(git: &GitMemory, files: &[(&str, &str)]) -> Oid {
    let entries: Vec<_> = files.iter().map(|(path, text)| {
        (path.to_string(), git.write_blob(text.as_bytes()).unwrap())
    }).collect();
    git.tree_of_files(&entries).unwrap()
}

pub(super) fn commit(git: &GitMemory, parents: &[&Oid], message: &str, files: &[(&str, &str)]) -> Oid {
    let ids: Vec<_> = parents.iter().copied().cloned().collect();
    git.commit_tree(&tree(git, files), &ids, message, None, None).unwrap()
}

pub(super) const MESSAGE: &str = "Fix the parser\n\nWuji-Change-Id: k3x9q2\nWuji-Zone: join\n";

pub(super) fn author(date: &str) -> Person {
    Person { name: "Ana Núñez".into(), email: "ana@example.com".into(), date: Some(date.into()) }
}

fn step(git: &GitMemory, onto: &Oid, running: &Oid, source: &Oid) -> Result<Step, JoinError> {
    replay_commit(git, onto, running, source, Remembering::On(&Memory::new()), &Receipts(&|_| false))
        .map(|result| result.answer)
}

#[test]
fn clean_merges_from_the_parent_and_commits_keeping_message_and_author() {
    let git = GitMemory::new("repo");
    let onto = commit(&git, &[], "onto", &[]);
    let parent = commit(&git, &[&onto], "parent", &[("x", "before")]);
    let running = commit(&git, &[&onto], "running", &[("x", "before"), ("y", "keep")]);
    let ana = author("1700000000 +0530");
    let source = git.commit_tree(&tree(&git, &[("x", "after")]), &[parent], MESSAGE, Some(&ana), None).unwrap();
    let Step::Clean(id) = step(&git, &onto, &running, &source).unwrap() else { panic!() };
    assert_eq!(git.commit_info(&id).unwrap(), CommitInfo {
        tree: tree(&git, &[("x", "after"), ("y", "keep")]), parents: vec![running],
        author: ana, message: MESSAGE.into(),
    });
}

#[test]
fn a_commit_whose_merge_equals_the_running_tree_is_dropped_and_writes_no_commit() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[("x", "same")]);
    let source = commit(&git, &[&base], "source", &[("x", "same")]);
    git.fail_once("commit_tree", GitError::refusal(vec![], "unexpected write"));
    assert_eq!(step(&git, &onto, &onto, &source), Ok(Step::Dropped));
}

#[test]
fn a_commit_already_empty_at_its_source_is_kept_as_a_new_commit() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[("x", "keep")]);
    let source = commit(&git, &[&base], "empty", &[]);
    let Step::Clean(id) = step(&git, &onto, &onto, &source).unwrap() else { panic!() };
    let new = git.commit_info(&id).unwrap();
    assert_eq!(new.parents, [onto]);
    assert_eq!(new.tree, tree(&git, &[("x", "keep")]));
    assert_eq!(new.message, "empty");
}

#[test]
fn emptiness_is_judged_against_the_running_tips_tree_not_ontos() {
    let git = GitMemory::new("repo");
    let onto = commit(&git, &[], "onto", &[]);
    let running = commit(&git, &[&onto], "running", &[("x", "same")]);
    let source = commit(&git, &[&onto], "source", &[("x", "same")]);
    assert_eq!(step(&git, &onto, &running, &source), Ok(Step::Dropped));
}

fn conflict(remembering: Remembering<'_>) {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let ours = [("src/a.rs", "ours"), ("b.txt", "ours")];
    let onto = commit(&git, &[&base], "onto", &ours);
    let source = commit(&git, &[&base], "source", &[("src/a.rs", "theirs"), ("b.txt", "theirs")]);
    if matches!(remembering, Remembering::Off) {
        git.fail_once("tree_entry_typed", GitError::refusal(vec![], "unexpected lookup"));
    }
    git.fail_once("commit_tree", GitError::refusal(vec![], "unexpected write"));
    let result = replay_commit(&git, &onto, &onto, &source, remembering, &Receipts(&|_| false)).unwrap();
    assert_eq!(result.answer, Step::Conflicted {
        tree: tree(&git, &ours), files: vec!["b.txt".into(), "src/a.rs".into()],
    });
}

#[test]
fn conflicted_with_no_remembered_key_gives_tree_and_files_and_writes_no_commit() {
    conflict(Remembering::On(&Memory::new()));
}

#[test]
fn conflicted_with_remembering_off_asks_no_key() {
    conflict(Remembering::Off);
}

#[test]
fn root_commit_is_refused_before_any_merge() {
    let git = GitMemory::new("repo");
    let root = commit(&git, &[], "root", &[]);
    let onto = commit(&git, &[], "onto", &[]);
    git.fail_once("commit_tree", GitError::refusal(vec![], "unexpected write"));
    git.fail_once("merge_tree", GitError::refusal(vec![], "unexpected merge"));
    assert_eq!(step(&git, &onto, &onto, &root), Err(JoinError::RootCommit(root)));
}

#[test]
fn bridge_merge_keeps_ancestry_and_metadata_without_merging_or_settling() {
    let git = GitMemory::new("repo");
    let first = commit(&git, &[], "first", &[]);
    let partner = commit(&git, &[], "partner", &[]);
    let running = commit(&git, &[&first], "running", &[("x", "keep")]);
    let ana = author("1700000000 +0530");
    let source = git.commit_tree(&tree(&git, &[]), &[first.clone(), partner.clone()], MESSAGE, Some(&ana), None).unwrap();
    git.fail_once("merge_tree", GitError::refusal(vec![], "unexpected merge"));
    let result = replay_commit(&git, &first, &running, &source, Remembering::Off, &Receipts(&|_| true)).unwrap();
    assert!(result.settled.is_empty());
    let Step::Clean(id) = result.answer else { panic!() };
    assert_eq!(git.commit_info(&id).unwrap(), CommitInfo {
        tree: tree(&git, &[("x", "keep")]), parents: vec![running, partner], author: ana, message: MESSAGE.into(),
    });
}

#[test]
fn merge_commit_is_refused_before_any_merge() {
    let git = GitMemory::new("repo");
    let onto = commit(&git, &[], "onto", &[]);
    let other = commit(&git, &[], "other", &[]);
    let merge = commit(&git, &[&onto, &other], "merge", &[("x", "changed")]);
    git.fail_once("commit_tree", GitError::refusal(vec![], "unexpected write"));
    git.fail_once("merge_tree", GitError::refusal(vec![], "unexpected merge"));
    assert_eq!(step(&git, &onto, &onto, &merge), Err(JoinError::MergeCommit(merge)));
}

#[test]
fn empty_author_date_is_refused_before_any_merge_and_writes_no_commit() {
    let git = GitMemory::new("repo");
    let onto = commit(&git, &[], "onto", &[]);
    let source = git.commit_tree(&tree(&git, &[]), &[onto.clone()], MESSAGE, Some(&author("")), None).unwrap();
    git.fail_once("merge_tree", GitError::refusal(vec![], "unexpected merge"));
    assert_eq!(step(&git, &onto, &onto, &source), Err(JoinError::EmptyAuthorDate(source)));
}

#[test]
fn receipt_paths_settle_to_the_running_tip_before_remembered_resolutions() {
    let fs = Memory::new();
    let receipt = "receipts/one.json";
    for (case, mode, others) in [
        ("Off", Remembering::Off, vec![]),
        ("On", Remembering::On(&fs), vec!["b.txt", "src/a.rs"]),
    ] {
        let git = GitMemory::new("repo");
        let onto = commit(&git, &[], "onto", &[]);
        let mut ours = vec![(receipt, "running")];
        let mut theirs = vec![(receipt, "incoming"), ("added", "new")];
        for path in &others {
            ours.push((*path, "ours"));
            theirs.push((*path, "theirs"));
        }
        let running = commit(&git, &[&onto], "running", &ours);
        let source = commit(&git, &[&onto], "source", &theirs);
        let receipts = Receipts(&|path| path.starts_with("receipts"));
        let result = replay_commit(&git, &onto, &running, &source, mode, &receipts).unwrap();
        assert_eq!(result.settled, [PathBuf::from(receipt)], "{case}");
        ours.push(("added", "new"));
        let expected = if others.is_empty() {
            Step::Clean(commit(&git, &[&running], "source", &ours))
        } else {
            Step::Conflicted { tree: tree(&git, &ours), files: others.iter().map(PathBuf::from).collect() }
        };
        assert_eq!(result.answer, expected, "{case}");
    }
}
