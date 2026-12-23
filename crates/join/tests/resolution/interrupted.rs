// codechi:test zit
use super::*;
use std::io::{Error, ErrorKind};
use system_memory::Method;
use wuji_types::{GitError, OplogError};

#[test]
fn a_refused_final_op_after_rebased_to_is_saved_repeats_without_replaying_or_moving_twice() {
    refuse_and_repeat("before");
}

#[test]
fn a_failed_state_removal_after_the_ref_moved_finishes_on_repeat_without_another_move() {
    refuse_and_repeat("after");
}

fn refuse_and_repeat(mode: &str) {
    let r = Paused::new("none"); r.first();
    r.f.write(&r.path, b"resolved\n");
    let tree = r.caller_tree();
    refuse_final_step(&r, &tree, mode);
    let state = r.state_text();
    let (_, after) = state.split_once("\"rebased_to\":\"").unwrap_or_else(|| panic!("no rebased_to saved: {state}"));
    let saved = Oid::parse(&after[..40]).unwrap();
    let info = r.f.git.commit_info(&saved).unwrap();
    assert_eq!(info.tree, r.f.tree(&[(&r.path, b"resolved\n"), ("outside", b"advanced zone work\n"), ("second", b"base second\n")]));
    assert_eq!(info.parents, vec![r.zone.clone()]);
    assert_eq!(info.message, "conflicted message\n");
    assert_eq!(info.author, author("Zoë", "1700000100 -0530"));
    assert_eq!(r.f.committer(&saved), "git-memory <git-memory@example.invalid>");
    assert_eq!(r.f.git_ref(REQUEST_REF), Some(if mode == "before" { r.tip.clone() } else { saved.clone() }));
    r.f.write(&r.path, b"<<<<<<< unrelated later local edit\n");
    let invalid_tree = Oid::parse(&"f".repeat(40)).unwrap();
    assert_eq!(rebased(r.resolve(&invalid_tree).unwrap(), &r.tip), saved);
    assert_one_rebase(&r, &saved);
    assert_eq!(r.f.read(&r.path).unwrap(), b"<<<<<<< unrelated later local edit\n");
    let log = r.log();
    assert!(matches!(r.resolve(&invalid_tree), Err(JoinRunError::NothingToResolve { .. })));
    assert_eq!(r.log(), log);
}

pub(super) fn refuse_final_step(r: &Paused, tree: &Oid, mode: &str) {
    match mode {
        "before" => r.f.log.fail_once("apply_with_values", OplogError::Git(GitError::refusal(vec![], "op refused"))),
        "after" => r.f.files.fail_once(Method::RemoveFile, Error::from(ErrorKind::PermissionDenied)),
        other => panic!("unknown mode {other}"),
    }
    let error = r.resolve(tree).unwrap_err();
    match mode {
        "before" => assert!(matches!(error, JoinRunError::Oplog(_)), "{error:?}"),
        _ => assert!(matches!(error, JoinRunError::StateRemove { path, .. } if path == r.state_path())),
    }
}
