// codechi:test zit
use crate::fixture::{commit, hook, repo, tree};
use crate::support::raw_opts;
use gitio::{PushLease, PushRef};
use testkit::{raw_git, raw_git_output};

#[test]
fn push_labelled_to_a_missing_path_is_unreachable() {
    let local = repo();
    let first = commit(&local.git, &tree(&local.git, &[("a", b"1\n")]), &[], "first\n");
    let path = local.path.join("no-such-remote.git");
    let refs = [PushRef { refname: "refs/heads/a".into(), new: Some(first), lease: PushLease::Unleased }];
    let err = local.git.push_labelled(path.to_str().unwrap(), &refs, None, false).unwrap_err();
    eprintln!("observed: {err:?}");
    assert_eq!(err.code, Some(128));
    assert!(err.is_unreachable());
    assert!(!err.is_pre_push_refusal());
}

#[test]
fn push_labelled_with_a_refusing_pre_push_hook_is_a_pre_push_refusal() {
    let local = repo();
    let path = local.path.join("remote.git");
    raw_git(&local.git.repo, &["init", "-q", "--bare", path.to_str().unwrap()], &raw_opts());
    let first = commit(&local.git, &tree(&local.git, &[("a", b"1\n")]), &[], "first\n");
    hook(&local.path.join(".git/hooks"), "pre-push", "exit 1\n");
    let refs = [PushRef { refname: "refs/heads/a".into(), new: Some(first), lease: PushLease::Unleased }];
    let err = local.git.push_labelled(path.to_str().unwrap(), &refs, None, false).unwrap_err();
    eprintln!("observed: {err:?}");
    assert_eq!(err.code, Some(1));
    assert!(err.is_pre_push_refusal());
    assert!(!err.is_unreachable());
    let out = raw_git_output(&path, &["rev-parse", "--verify", "--quiet", "refs/heads/a"], &raw_opts());
    assert_eq!(out.status.code(), Some(1));
}
