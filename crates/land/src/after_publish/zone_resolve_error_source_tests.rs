// codechi:test zut
//! source(): the wrapped error for Git, Join, Oplog, Write and Tree; none for the refusals the zone resolve makes
//! itself, and none for Files, whose JoinRunError is not a std error.

use super::ZoneResolveError;
use crate::guard::GuardError;
use wuji_types::{GitError, Oid, TreeWithPathsAnswerError};
use wuji_types::{JoinError, JoinRunError};
use wuji_types::{OpPhase, OpRecord, OplogError};
use std::error::Error;
use std::io;
use std::path::PathBuf;

fn git_error() -> GitError {
    GitError { args: vec!["rev-parse".to_string()], code: Some(1), stderr: "bad".to_string() }
}

#[test]
fn git_source_is_the_inner_git_error() {
    let error = ZoneResolveError::Git(git_error());
    assert_eq!(error.source().and_then(|s| s.downcast_ref::<GitError>()), Some(&git_error()));
}

#[test]
fn join_source_is_the_inner_join_error() {
    let inner = JoinError::TipMissing("refs/heads/zone/c".to_string());
    let error = ZoneResolveError::Join(inner.clone());
    assert_eq!(error.source().and_then(|s| s.downcast_ref::<JoinError>()), Some(&inner));
}

#[test]
fn oplog_source_is_the_inner_oplog_error() {
    let error = ZoneResolveError::Oplog(OplogError::Malformed { line: Some(3), reason: "bad".to_string() });
    let line = error.source().and_then(|s| s.downcast_ref::<OplogError>()).map(|e| match e {
        OplogError::Malformed { line, .. } => *line,
        _ => None,
    });
    assert_eq!(line, Some(Some(3)));
}

#[test]
fn write_source_is_the_inner_guard_error() {
    let error = ZoneResolveError::Write(GuardError::Io {
        path: PathBuf::from("/r/.git/wuji-zone-replay.json"),
        error: io::Error::from(io::ErrorKind::PermissionDenied),
    });
    let path = error.source().and_then(|s| s.downcast_ref::<GuardError>()).map(|e| match e {
        GuardError::Io { path, .. } => path.clone(),
        _ => PathBuf::from("another variant"),
    });
    assert_eq!(path, Some(PathBuf::from("/r/.git/wuji-zone-replay.json")));
}

#[test]
fn tree_source_is_the_inner_tree_error() {
    let inner = TreeWithPathsAnswerError::Unreadable { message: "no tree".to_string() };
    let error = ZoneResolveError::Tree(inner.clone());
    assert_eq!(error.source().and_then(|s| s.downcast_ref::<TreeWithPathsAnswerError>()), Some(&inner));
}

#[test]
fn refusals_the_zone_resolve_makes_itself_and_files_have_no_source() {
    let oid = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let record = OpRecord {
        op_id: "op-7".to_string(),
        key: "k".to_string(),
        kind: "after-publish".to_string(),
        actor: "a".to_string(),
        reason: "r".to_string(),
        at: 9,
        phase: OpPhase::Failed,
        moves: Vec::new(),
        result: None,
    };
    let refusals = [
        ZoneResolveError::Op(record),
        ZoneResolveError::StillMarked { files: vec![] },
        ZoneResolveError::StateStale {
            state: PathBuf::from("s"),
            refname: "refs/heads/zone/c".to_string(),
            expected: Some(oid),
            actual: None,
        },
        ZoneResolveError::NothingToResolve { state: PathBuf::from("s") },
        ZoneResolveError::NotOurs { path: PathBuf::from("s"), reason: "r".to_string() },
        ZoneResolveError::Files(JoinRunError::Git(git_error())),
        ZoneResolveError::Unencodable { path: PathBuf::from("a.txt") },
    ];
    for refusal in &refusals {
        assert!(refusal.source().is_none(), "{refusal:?}");
    }
}
