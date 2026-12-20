// codechi:test zut
use super::PromoteError;
use gitio::GitError;
use oplog::OplogError;
use std::error::Error;

#[test]
fn only_wrapped_errors_have_sources() {
    let git = PromoteError::Git(GitError { args: vec!["push".into()], code: Some(1), stderr: "failed".into() });
    let log = PromoteError::Oplog(OplogError::UnknownOp { op_id: "op-9".into() });
    assert_eq!(git.source().unwrap().downcast_ref::<GitError>().unwrap().stderr, "failed");
    assert!(matches!(log.source().unwrap().downcast_ref::<OplogError>(),
        Some(OplogError::UnknownOp { op_id }) if op_id == "op-9"));
    assert!(PromoteError::NotProtected { branch: "main".into() }.source().is_none());
}
