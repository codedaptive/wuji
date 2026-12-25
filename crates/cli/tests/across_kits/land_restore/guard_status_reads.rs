// codechi:test rit
use std::fs;

use land::{guard_install_chained, guard_status, read_guard_config};
use wuji_system::System;
use wuji_types::{GuardError, GuardState, HookState};

use super::guard_install_fixture::{git, refs, repo, FOREIGN, PRE_PUSH, REFERENCE_TRANSACTION};

#[test]
fn status_of_an_untouched_repo_and_of_a_foreign_hook() {
    let (_repo, root) = repo();
    let hooks_dir = root.join(".git").join("hooks");
    let untouched = GuardState {
        refs: None,
        protected: vec![],
        hooks_dir: hooks_dir.clone(),
        reference_transaction: HookState::Missing,
        pre_push: HookState::Missing,
        shared: None,
        relative: None,
    };
    assert_eq!(guard_status(&git(&root), &System).unwrap(), untouched);
    fs::write(hooks_dir.join("pre-push"), FOREIGN).unwrap();
    let foreign = GuardState { pre_push: HookState::Foreign, ..untouched };
    assert_eq!(guard_status(&git(&root), &System).unwrap(), foreign);
}

#[test]
fn read_guard_config_missing_or_bad() {
    let (_repo, root) = repo();
    assert!(matches!(read_guard_config(&git(&root), &System), Ok(None)));
    let config = root.join(".git").join("wuji").join("guard.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "{\"remote\":\"origin\"}").unwrap();
    let result = read_guard_config(&git(&root), &System);
    assert!(matches!(&result, Err(GuardError::BadConfig { path, .. }) if *path == config), "{result:?}");
}

fn foreign_pre_push_is_reported_and_refused(content: &[u8]) {
    let (_repo, root) = repo();
    let hooks_dir = root.join(".git").join("hooks");
    let pre_push = hooks_dir.join("pre-push");
    fs::write(&pre_push, content).unwrap();
    let expected = GuardState {
        refs: None,
        protected: vec![],
        hooks_dir,
        reference_transaction: HookState::Missing,
        pre_push: HookState::Foreign,
        shared: None,
        relative: None,
    };
    assert_eq!(guard_status(&git(&root), &System).unwrap(), expected);
    let result = guard_install_chained(&git(&root), &System, &refs(), None, &[]);
    assert!(matches!(&result, Err(GuardError::ForeignHook { path }) if *path == pre_push), "{result:?}");
    assert_eq!(fs::read(&pre_push).unwrap(), content);
    assert!(!root.join(".git").join("hooks").join("reference-transaction").exists());
    assert!(!root.join(".git").join("wuji").join("guard.json").exists());
}

#[test]
fn foreign_pre_push_holding_the_reference_transaction_script() {
    foreign_pre_push_is_reported_and_refused(REFERENCE_TRANSACTION.as_bytes());
}

#[test]
fn foreign_pre_push_of_the_exact_script_plus_one_byte() {
    foreign_pre_push_is_reported_and_refused(format!("{PRE_PUSH}\n").as_bytes());
}

#[test]
fn foreign_pre_push_that_is_empty() {
    foreign_pre_push_is_reported_and_refused(b"");
}
