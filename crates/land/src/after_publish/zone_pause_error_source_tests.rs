// codechi:test zut
//! source(): the wrapped error for Git and Write; none for Unencodable, the refusal pause_zone_replay makes itself.

use super::ZonePauseError;
use crate::guard::GuardError;
use wuji_types::GitError;
use std::error::Error;
use std::io;
use std::path::PathBuf;

#[test]
fn git_source_is_the_inner_git_error() {
    let inner = GitError { args: vec!["rev-parse".to_string()], code: Some(1), stderr: "bad".to_string() };
    let error = ZonePauseError::Git(inner.clone());
    assert_eq!(error.source().and_then(|s| s.downcast_ref::<GitError>()), Some(&inner));
}

#[test]
fn write_source_is_the_inner_guard_error() {
    let error = ZonePauseError::Write(GuardError::Io {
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
fn unencodable_has_no_source() {
    assert!(ZonePauseError::Unencodable { path: PathBuf::from("a.txt") }.source().is_none());
}
