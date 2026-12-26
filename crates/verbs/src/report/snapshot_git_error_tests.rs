// codechi:test zut

use std::path::Path;
use wuji_types::{GitError, Oid, SnapshotError, WujiTrailerError};
use super::snapshot_git_error;

#[test]
fn snapshot_git_error_finds_git_errors_in_snapshot_shapes() {
    let rows = [
        ("git", SnapshotError::Git(GitError::no_folder(Path::new("/w/cli"))), true),
        ("trailers", SnapshotError::Trailers(WujiTrailerError::Git(GitError::no_folder(Path::new("/w/cli")))), true),
        ("index", SnapshotError::IndexNotSet { commit: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(), error: GitError::no_folder(Path::new("/w/cli")) }, true),
        ("bad target", SnapshotError::BadTarget { reason: "bad".to_string() }, false),
    ];
    for (case, error, expected) in rows {
        let result = snapshot_git_error(&error);
        assert_eq!(result.is_some(), expected, "{case}");
        if let Some(git) = result {
            assert_eq!(git.to_string(), "git: no exit code: no folder at /w/cli", "{case}");
        }
    }
}
