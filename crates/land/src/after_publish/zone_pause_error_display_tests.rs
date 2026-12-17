// codechi:test rit
//! Display for ZonePauseError: the Unencodable refusal as literal text, and the Git and Write arms with the nested
//! gitio and guard texts they embed.

use super::ZonePauseError;
use crate::guard::GuardError;
use gitio::GitError;
use std::io;
use std::path::PathBuf;

#[test]
fn each_variant_says_why_and_that_the_pause_was_not_written() {
    let git = GitError { args: vec!["rev-parse".into(), "--git-dir".into()], code: Some(128), stderr: "fatal: not a repo\n".into() };
    let write = GuardError::Io {
        path: PathBuf::from("/r/.git/wuji-zone-replay.json"),
        error: io::Error::from(io::ErrorKind::PermissionDenied),
    };
    let rows = [
        (ZonePauseError::Git(git), "zone pause git: git rev-parse --git-dir: exit code 128: fatal: not a repo; the pause was not written"),
        (ZonePauseError::Write(write), "zone pause write: /r/.git/wuji-zone-replay.json: permission denied; the pause was not written"),
        (
            ZonePauseError::Unencodable { path: PathBuf::from("dir/a.txt") },
            "conflicted path dir/a.txt is not UTF-8 and cannot be written without loss; the pause was not written",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "{error:?}");
    }
}
