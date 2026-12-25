// codechi:test rit
use std::fs;

use land::{guard_install_chained, guard_status};
use testkit::{raw_git, RawGitOpts};
use wuji_system::System;
use wuji_types::GuardError;

#[cfg(unix)]
use super::guard_install_fixture::hook_mode;
use super::guard_install_fixture::{git, installed, refs, repo, CONFIG, FOREIGN, PRE_PUSH, REFERENCE_TRANSACTION};

#[test]
fn fresh_install_writes_config_and_hooks() {
    let (_repo, root) = repo();
    guard_install_chained(&git(&root), &System, &refs(), None, &[]).unwrap();
    assert_eq!(fs::read_to_string(root.join(".git").join("wuji").join("guard.json")).unwrap(), CONFIG);
    let hooks = root.join(".git").join("hooks");
    assert_eq!(fs::read_to_string(hooks.join("reference-transaction")).unwrap(), REFERENCE_TRANSACTION);
    assert_eq!(fs::read_to_string(hooks.join("pre-push")).unwrap(), PRE_PUSH);
    #[cfg(unix)]
    {
        assert_eq!(hook_mode(&hooks.join("reference-transaction")), 0o755);
        assert_eq!(hook_mode(&hooks.join("pre-push")), 0o755);
    }
    assert_eq!(guard_status(&git(&root), &System).unwrap(), installed(hooks));
}

#[test]
fn repeat_install_changes_nothing() {
    let (_repo, root) = repo();
    guard_install_chained(&git(&root), &System, &refs(), None, &[]).unwrap();
    guard_install_chained(&git(&root), &System, &refs(), None, &[]).unwrap();
    assert_eq!(fs::read_to_string(root.join(".git").join("wuji").join("guard.json")).unwrap(), CONFIG);
    assert_eq!(fs::read_to_string(root.join(".git").join("hooks").join("reference-transaction")).unwrap(), REFERENCE_TRANSACTION);
    assert_eq!(fs::read_to_string(root.join(".git").join("hooks").join("pre-push")).unwrap(), PRE_PUSH);
    assert_eq!(guard_status(&git(&root), &System).unwrap(), installed(root.join(".git").join("hooks")));
}

#[test]
fn a_foreign_pre_push_is_refused_and_nothing_written() {
    let (_repo, root) = repo();
    let foreign = root.join(".git").join("hooks").join("pre-push");
    fs::write(&foreign, FOREIGN).unwrap();
    let result = guard_install_chained(&git(&root), &System, &refs(), None, &[]);
    assert!(matches!(&result, Err(GuardError::ForeignHook { path }) if *path == foreign), "{result:?}");
    assert_eq!(fs::read_to_string(&foreign).unwrap(), FOREIGN);
    assert!(!root.join(".git").join("hooks").join("reference-transaction").exists());
    assert!(!root.join(".git").join("wuji").join("guard.json").exists());
}

#[test]
fn a_foreign_reference_transaction_is_refused_and_nothing_written() {
    let (_repo, root) = repo();
    let foreign = root.join(".git").join("hooks").join("reference-transaction");
    fs::write(&foreign, FOREIGN).unwrap();
    let result = guard_install_chained(&git(&root), &System, &refs(), None, &[]);
    assert!(matches!(&result, Err(GuardError::ForeignHook { path }) if *path == foreign), "{result:?}");
    assert_eq!(fs::read_to_string(&foreign).unwrap(), FOREIGN);
    assert!(!root.join(".git").join("hooks").join("pre-push").exists());
    assert!(!root.join(".git").join("wuji").join("guard.json").exists());
}

#[test]
fn install_from_a_linked_worktree_covers_the_main_repo() {
    let (_repo, root) = repo();
    raw_git(&root, &["commit", "--allow-empty", "-m", "first"], &RawGitOpts::default());
    let linked = root.join("linked");
    raw_git(&root, &["worktree", "add", "-b", "side", linked.to_str().unwrap()], &RawGitOpts::default());
    guard_install_chained(&git(&linked), &System, &refs(), None, &[]).unwrap();
    assert_eq!(fs::read_to_string(root.join(".git").join("hooks").join("pre-push")).unwrap(), PRE_PUSH);
    assert_eq!(guard_status(&git(&root), &System).unwrap(), installed(root.join(".git").join("hooks")));
}
