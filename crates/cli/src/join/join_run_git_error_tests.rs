// codechi:test zut

use std::path::Path;
use wuji_types::{GitError, JoinError, JoinRunError, OplogError};
use super::join_run_git_error;

#[test]
fn join_run_git_error_finds_git_errors_in_join_shapes() {
    let rows = [
        ("git", JoinRunError::Git(GitError::no_folder(Path::new("/w/cli"))), true),
        ("oplog git", JoinRunError::Oplog(OplogError::Git(GitError::no_folder(Path::new("/w/cli")))), true),
        ("replay git", JoinRunError::Replay(JoinError::Git(GitError::no_folder(Path::new("/w/cli")))), true),
        ("other replay", JoinRunError::Replay(JoinError::TipMissing("topic".to_string())), false),
        ("other", JoinRunError::ZoneMissing("cli".to_string()), false),
    ];
    for (case, error, expected) in rows {
        let result = join_run_git_error(&error);
        assert_eq!(result.is_some(), expected, "{case}");
        if let Some(git) = result {
            assert_eq!(git.to_string(), "git: no exit code: no folder at /w/cli", "{case}");
        }
    }
}
