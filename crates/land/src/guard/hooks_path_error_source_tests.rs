// codechi:test rit
//! source(): the inner GitError for Git, None for Relative and Shared.

use std::error::Error;
use std::path::PathBuf;

use gitio::{ConfigScope, GitError};

use super::HooksPathError;

#[test]
fn git_source_is_the_inner_git_error() {
    let inner = GitError { args: vec!["config".to_string()], code: Some(3), stderr: "bad".to_string() };
    let err = HooksPathError::Git(inner.clone());
    assert_eq!(err.source().and_then(|s| s.downcast_ref::<GitError>()), Some(&inner));
}

/// Each refusal that has no source.
#[test]
fn refusals_have_no_source() {
    let rows = [
        HooksPathError::Relative { value: PathBuf::from(".husky") },
        HooksPathError::Shared {
            value: PathBuf::from("/srv/hooks"),
            scope: ConfigScope::Global,
            origin: PathBuf::from("/home/u/.gitconfig"),
            folder: PathBuf::from("/srv/hooks"),
        },
    ];
    let wrong: Vec<String> =
        rows.iter().filter(|err| err.source().is_some()).map(|err| format!("{err:?}: expected no source")).collect();
    assert!(wrong.is_empty(), "rows answered wrong:\n{}", wrong.join("\n"));
}
