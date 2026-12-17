// codechi:test rit
//! source(): the inner GitError for Git, None for HooksDir.

use std::error::Error;
use std::path::PathBuf;

use gitio::GitError;

use super::ChainError;

#[test]
fn source_is_the_inner_git_error_or_none() {
    let inner = GitError { args: vec!["rev-parse".to_string()], code: Some(128), stderr: "bad".to_string() };
    let cases = [
        (ChainError::Git(inner.clone()), Some(inner)),
        (ChainError::HooksDir { chain: PathBuf::from("h"), hooks_dir: PathBuf::from("/r/h") }, None),
    ];
    for (err, want) in cases {
        assert_eq!(err.source().and_then(|s| s.downcast_ref::<GitError>()), want.as_ref(), "{err:?}");
    }
}
