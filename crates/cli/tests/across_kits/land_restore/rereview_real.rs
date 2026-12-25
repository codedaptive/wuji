// codechi:test rit
use super::support::{git_oid, git_out};
use gitio::Git;
use land::answer_rereview;
use std::path::Path;
use testkit::TestRepo;
use wuji_types::Oid;

const CHANGE_X: &str = "kzlymxnwovpuqtrssrtqupvowxnymlzk";
const CHANGE_Y: &str = "zkzkzkzkzkzkzkzkzkzkzkzkzkzkzkzk";
const REVIEWED_F: &str = "a\nb\nc\nd\ne\nf\ng\nh\n";
const EDITED_F: &str = "a\nB2\nc\nd\ne\nf\ng\nh\n";

fn commit_files(repo: &Path, files: &[(&str, &str)], message: &[&str]) -> Oid {
    for (path, content) in files {
        std::fs::write(repo.join(path), content).unwrap();
        git_out(repo, &["add", path], None);
    }
    let mut args = vec!["commit", "-q"];
    for &paragraph in message {
        args.extend(["-m", paragraph]);
    }
    git_out(repo, &args, None);
    git_oid(repo, &["rev-parse", "HEAD"], None)
}

fn commit_on(repo: &Path, parent: &Oid, files: &[(&str, &str)], subject: &str, change: &str) -> Oid {
    git_out(repo, &["checkout", "-q", "--detach", parent.as_str()], None);
    commit_files(repo, files, &[subject, &format!("Wuji-Change-Id: {change}")])
}

fn base(repo: &TestRepo) -> Oid {
    commit_files(&repo.path, &[("base", "base\n")], &["base"])
}

fn pair_lines(text: &str) -> Vec<&str> {
    text.lines().filter(|line| line.starts_with("1:") || line.starts_with("-:")).collect()
}

#[test]
fn an_edit_after_review_shows_only_the_edit() {
    let repo = TestRepo::new().unwrap();
    let b = base(&repo);
    let reviewed = commit_on(&repo.path, &b, &[("f", REVIEWED_F)], "add f", CHANGE_X);
    let new = commit_on(&repo.path, &b, &[("f", EDITED_F)], "add f", CHANGE_X);

    let answer = answer_rereview(&Git::new(&repo.path), &reviewed, &new).unwrap();
    assert!(!answer.same_patch);
    let text = answer.text;

    let pairs = pair_lines(&text);
    assert_eq!(pairs.len(), 1, "{text}");
    assert!(pairs[0].starts_with("1:") && pairs[0].contains(" ! "), "{text}");
    let nested: Vec<&str> = text.lines().map(str::trim).collect();
    assert!(nested.contains(&"-+b"), "the removed line b is not shown: {text}");
    assert!(nested.contains(&"++B2"), "the added line B2 is not shown: {text}");
    for unchanged in ["-+a", "++a", "-+c", "++c"] {
        assert!(!nested.contains(&unchanged), "{unchanged} shown as changed: {text}");
    }
}

#[test]
fn a_remake_on_a_moved_origin_shows_no_change_of_its_own() {
    let repo = TestRepo::new().unwrap();
    let b = base(&repo);
    let reviewed = commit_on(&repo.path, &b, &[("f", REVIEWED_F)], "add f", CHANGE_X);
    let moved = commit_on(&repo.path, &b, &[("unrelated", "other\n")], "origin moved", CHANGE_Y);
    let new = commit_on(&repo.path, &moved, &[("f", REVIEWED_F)], "add f", CHANGE_X);

    let answer = answer_rereview(&Git::new(&repo.path), &reviewed, &new).unwrap();
    assert!(answer.same_patch);
    let text = answer.text;

    let pairs = pair_lines(&text);
    assert_eq!(pairs.len(), 1, "{text}");
    assert!(pairs[0].starts_with("1:") && pairs[0].contains(" = "), "{text}");
    for mark in [" ! ", " < ", " > "] {
        assert!(!pairs[0].contains(mark), "pair marked {mark:?}: {text}");
    }
}
