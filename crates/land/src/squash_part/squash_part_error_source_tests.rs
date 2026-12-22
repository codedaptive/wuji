// codechi:test rit
//! source(): the wrapped error for a wrapping variant; none for a hook's refusal.

use super::SquashPartError;
use crate::squash::{HookedCommitSquashError, SquashError};
use gitio::HookedCommitRefusal;
use join::JoinError;
use std::error::Error;

#[test]
fn a_wrapped_error_is_the_source_and_a_refusal_has_none() {
    let join = SquashPartError::Join(JoinError::TipMissing("refs/heads/x".to_string()));
    assert_eq!(join.source().and_then(|s| s.downcast_ref::<JoinError>()), Some(&JoinError::TipMissing("refs/heads/x".to_string())));
    let squash = SquashPartError::Squash(HookedCommitSquashError::Squash(SquashError::RefMissing { refname: "refs/heads/main".to_string() }));
    assert!(matches!(squash.source().and_then(|s| s.downcast_ref::<SquashError>()), Some(SquashError::RefMissing { refname }) if refname == "refs/heads/main"));
    let refused = SquashPartError::Squash(HookedCommitSquashError::Refused(HookedCommitRefusal { hook: "pre-commit", code: 1, output: String::new() }));
    assert!(refused.source().is_none());
}
