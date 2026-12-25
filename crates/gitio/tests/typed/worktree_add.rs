// codechi:test rit
use wuji_api::GitFolder;
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use gitio::Git;
use std::{fs, path::PathBuf};
use testkit::{raw_git, test_child, RawGitOpts};
use wuji_types::{Oid, StatusPaths};

#[test]
fn worktree_add_index_status_remove_and_fill() {
    let r = repo();
    let tree = tree(&r.git, &[("a", b"one\n"), ("sub/b", b"two\n")]);
    let base = commit(&r.git, &tree, &[], "base\n");
    set_ref(&r.git, "refs/heads/main", &base);
    let linked = r.path.join("linked");
    let removable = r.path.join("removable");
    r.git.worktree_add(&linked, &base, Some("topic")).unwrap();
    r.git.worktree_add(&removable, &base, Some("other-topic")).unwrap();
    assert_eq!(r.git.head(&linked).unwrap(), (Some("refs/heads/topic".into()), Some(base)));
    assert_eq!(r.git.index_tree(&linked).unwrap().as_str(), "4b825dc642cb6eb9a060e54bf8d69288fbee4904");
    assert_eq!(raw_git(&linked, &["ls-files"], &raw_opts()).stdout, b"");
    assert_eq!(r.git.status_paths(&linked).unwrap(), StatusPaths {
        changed: vec!["a".into(), "sub/b".into()], untracked: vec![], conflicted: vec![],
    });
    let error = r.git.worktree_remove(&removable, false).unwrap_err();
    assert_eq!(error.code, Some(128));
    assert_eq!(error.stderr, format!(
        "fatal: '{}' contains modified or untracked files, use --force to delete it", removable.display()
    ));
    let error = r.git.worktree_remove(&r.path, true).unwrap_err();
    assert_eq!(error.code, Some(128));
    assert_eq!(error.stderr, format!("fatal: '{}' is a main working tree", r.path.display()));
    r.git.worktree_fill(&linked).unwrap();
    assert_eq!(tree.as_str(), "bdfee6885fd0dcf896a05999b15923f637af4cad");
    assert_eq!(r.git.index_tree(&linked).unwrap(), tree);
    assert_eq!(r.git.status_paths(&linked).unwrap(), StatusPaths::default());
    r.git.worktree_remove(&linked, false).unwrap();
    assert!(!linked.exists());
}

#[test]
fn conversion_worktree_add() {
    let mut failures = Vec::new();
    for case in ["missing_parents", "missing_parents_branch", "relative", "empty", "nonempty"] {
        let r = repo();
        let base = commit(&r.git, &tree(&r.git, &[("file", b"content\n")]), &[], "base\n");
        let other = repo();
        let cwd = other.path.join("empty-cwd");
        fs::create_dir(&cwd).unwrap();
        let output = test_child("worktree_add::worker").unwrap()
            .current_dir(&cwd).env("CASE", case).env("REPO", &r.path).env("BASE", base.as_str())
            .output().unwrap();
        let cwd_empty = fs::read_dir(&cwd).unwrap().next().is_none();
        if !output.status.success() || !cwd_empty
            || !String::from_utf8_lossy(&output.stdout).contains("test result: ok. 1 passed; 0 failed;")
        {
            failures.push(format!("{case}: cwd_empty={cwd_empty}\n{}{}",
                String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let case = std::env::var("CASE").unwrap();
    let repo = PathBuf::from(std::env::var_os("REPO").unwrap());
    let base = Oid::parse(&std::env::var("BASE").unwrap()).unwrap();
    let target = match case.as_str() {
        "missing_parents" | "missing_parents_branch" => repo.join("missing/parent/worktree"),
        "relative" => PathBuf::from("relative-worktree"),
        _ => repo.join("existing"),
    };
    if case == "empty" || case == "nonempty" {
        fs::create_dir(&target).unwrap();
    }
    if case == "nonempty" {
        fs::write(target.join("keep"), b"untouched").unwrap();
    }
    let branch = (case == "missing_parents_branch").then_some("topic");
    let result = Git::new(&repo).worktree_add(&target, &base, branch);
    if case == "nonempty" {
        assert!(result.is_err());
        assert_eq!(fs::read(target.join("keep")).unwrap(), b"untouched");
        return;
    }
    assert!(result.is_ok(), "{result:?}");
    let actual = if case == "relative" { repo.join(target) } else { target };
    assert!(actual.join(".git").is_file());
    let head = raw_git(&actual, &["rev-parse", "HEAD"], &RawGitOpts::default());
    assert_eq!(String::from_utf8(head.stdout).unwrap().trim(), base.as_str());
    if branch.is_some() {
        let topic = raw_git(&repo, &["rev-parse", "refs/heads/topic"], &RawGitOpts::default());
        assert_eq!(String::from_utf8(topic.stdout).unwrap().trim(), base.as_str());
    }
}
