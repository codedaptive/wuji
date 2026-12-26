// codechi:test zit
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

#[path = "accept/world/scratch.rs"]
mod scratch;
#[path = "accept/world/scratch_new.rs"]
mod scratch_new;
#[path = "accept/world/scratch_path.rs"]
mod scratch_path;
#[path = "accept/world/scratch_drop.rs"]
mod scratch_drop;
use scratch::Scratch;
use verbs::args::{find_verb, VerbKind};

fn run(program: &str, cwd: &Path, home: &Path, args: &[&str]) -> Output {
    Command::new(program)
        .current_dir(cwd)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .envs(["SystemRoot", "PATHEXT"].into_iter().filter_map(|k| std::env::var_os(k).map(|v| (k, v))))
        .args(args)
        .output()
        .unwrap()
}

fn git(cwd: &Path, home: &Path, args: &[&str]) -> String {
    let output = run("git", cwd, home, args);
    assert!(output.status.success(), "git {args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn ccwuji(cwd: &Path, home: &Path, args: &[&str], exit: i32, outcome: &str) -> serde_json::Value {
    let agent = find_verb(args[0]).is_some_and(|verb| verb.kind == VerbKind::Agent);
    let actor: &[&str] = if agent { &[] } else { &["--actor", "t"] };
    let output = run(env!("CARGO_BIN_EXE_ccwuji"), cwd, home, &[&["--json"][..], actor, args].concat());
    assert_eq!(output.status.code(), Some(exit), "{output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["outcome"], outcome, "{report}");
    report
}

fn ordinary_refs(cwd: &Path, home: &Path) -> Vec<String> {
    git(cwd, home, &["for-each-ref", "--format=%(refname) %(objectname)"])
        .lines()
        .filter(|line| !line.starts_with("refs/wuji/"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn land_in_a_checkout_without_config_refuses_without_moving_refs() {
    let scratch = Scratch::new().unwrap();
    let root = scratch.path();
    let work = root.join("work");
    let child = root.join("c");
    git(root, root, &["init", "-q", "-b", "main", "work"]);
    git(&work, root, &["config", "user.name", "Test"]);
    git(&work, root, &["config", "user.email", "test@example.invalid"]);
    fs::create_dir(work.join("a")).unwrap();
    fs::write(work.join("a/file.txt"), "base\n").unwrap();
    git(&work, root, &["add", "-A"]);
    git(&work, root, &["commit", "-qm", "base"]);
    let base = git(&work, root, &["rev-parse", "HEAD"]);
    git(&work, root, &["switch", "--detach"]);
    ccwuji(&work, root, &["folder", "new", "../c", "--parent", "main", "--branch", "work-c", "--paths", "a"], 0, "made");
    let before = ordinary_refs(&work, root);
    ccwuji(&child, root, &["land", base.trim()], 2, "no-config");
    assert_eq!(ordinary_refs(&work, root), before);
}

#[test]
fn checkout_parent_with_unsaved_changes_refuses_then_follows_join() {
    let mut failed = Vec::new();
    for branch in ["work-p", "topic/p"] {
        let result = std::panic::catch_unwind(|| {
            let scratch = Scratch::new().unwrap();
            let root = scratch.path();
            let work = root.join("work");
            let parent = root.join("p");
            let child = root.join("c");
            git(root, root, &["init", "-q", "-b", "main", "work"]);
            git(&work, root, &["config", "user.name", "Test"]);
            git(&work, root, &["config", "user.email", "test@example.invalid"]);
            fs::create_dir(work.join("a")).unwrap();
            fs::create_dir(work.join("b")).unwrap();
            fs::write(work.join("a/child.txt"), "base child\n").unwrap();
            fs::write(work.join("a/parent.txt"), "base parent\n").unwrap();
            fs::write(work.join("b/other.txt"), "base other\n").unwrap();
            git(&work, root, &["add", "-A"]);
            git(&work, root, &["commit", "-qm", "base"]);
            ccwuji(&work, root, &["init", "--origin", "main", "--integration", "main", "--remote", "origin", "--require-none"], 0, "written");
            git(&work, root, &["switch", "--detach"]);
            ccwuji(&work, root, &["folder", "new", "../p", "--parent", "main", "--branch", branch, "--paths", "a"], 0, "made");
            ccwuji(&work, root, &["folder", "new", "../c", "--parent", branch, "--branch", "work-c", "--paths", "a"], 0, "made");
            fs::write(child.join("a/child.txt"), "child change\n").unwrap();
            ccwuji(&child, root, &["save", "child change"], 0, "saved");
            fs::write(parent.join("a/parent.txt"), "parent change\n").unwrap();

            let before = ordinary_refs(&work, root);
            let refused = ccwuji(&child, root, &["join"], 3, "checked-out");
            assert!(refused["lines"].as_array().unwrap().iter().any(|line| line.as_str().unwrap().contains(parent.to_str().unwrap())), "{branch}: {refused}");
            assert_eq!(ordinary_refs(&work, root), before, "{branch}");

            ccwuji(&parent, root, &["save", "parent change"], 0, "saved");
            let parent_ref = format!("refs/heads/{branch}");
            let parent_before = git(&work, root, &["rev-parse", &parent_ref]);
            ccwuji(&child, root, &["join"], 0, "rebased");
            assert_eq!(git(&work, root, &["rev-parse", &parent_ref]), parent_before, "{branch}");
            let child_tip = git(&work, root, &["rev-parse", "refs/heads/work-c"]);
            ccwuji(&child, root, &["join"], 0, "joined");
            let parent_tip = git(&work, root, &["rev-parse", &parent_ref]);
            assert_ne!(parent_tip, parent_before, "{branch}");
            assert_eq!(parent_tip, child_tip, "{branch}");
            assert_eq!(git(&parent, root, &["rev-parse", "HEAD"]), parent_tip, "{branch}");
            assert!(git(&parent, root, &["status", "--porcelain"]).is_empty(), "{branch}");
        });
        if result.is_err() { failed.push(branch); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn checkout_whose_saved_commits_revert_to_the_base_is_nothing_to_join_and_moves_no_parent() {
    let scratch = Scratch::new().unwrap();
    let root = scratch.path();
    let work = root.join("work");
    let parent = root.join("p");
    let child = root.join("c");
    git(root, root, &["init", "-q", "-b", "main", "work"]);
    git(&work, root, &["config", "user.name", "Test"]);
    git(&work, root, &["config", "user.email", "test@example.invalid"]);
    fs::create_dir(work.join("a")).unwrap();
    fs::create_dir(work.join("b")).unwrap();
    fs::write(work.join("a/child.txt"), "base child\n").unwrap();
    fs::write(work.join("a/parent.txt"), "base parent\n").unwrap();
    fs::write(work.join("b/other.txt"), "base other\n").unwrap();
    git(&work, root, &["add", "-A"]);
    git(&work, root, &["commit", "-qm", "base"]);
    ccwuji(&work, root, &["init", "--origin", "main", "--integration", "main", "--remote", "origin", "--require-none"], 0, "written");
    git(&work, root, &["switch", "--detach"]);
    ccwuji(&work, root, &["folder", "new", "../p", "--parent", "main", "--branch", "work-p", "--paths", "a"], 0, "made");
    ccwuji(&work, root, &["folder", "new", "../c", "--parent", "work-p", "--branch", "work-c", "--paths", "a"], 0, "made");
    fs::write(child.join("a/child.txt"), "child change\n").unwrap();
    ccwuji(&child, root, &["save", "child change"], 0, "saved");
    fs::write(child.join("a/child.txt"), "base child\n").unwrap();
    ccwuji(&child, root, &["save", "child back"], 0, "saved");
    fs::write(parent.join("a/parent.txt"), "parent change\n").unwrap();

    let before = ordinary_refs(&work, root);
    let parent_before = git(&work, root, &["rev-parse", "refs/heads/work-p"]);
    ccwuji(&child, root, &["join"], 3, "nothing-to-join");
    assert_eq!(git(&work, root, &["rev-parse", "refs/heads/work-p"]), parent_before);
    assert_eq!(ordinary_refs(&work, root), before);
}
