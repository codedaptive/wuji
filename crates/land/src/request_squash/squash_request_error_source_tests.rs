// codechi:test zut
use super::SquashRequestError;
use crate::squash::{HookedCommitSquashError, SquashError};
use wuji_types::HookedCommitRefusal;
use wuji_types::JoinError;
use std::error::Error;

#[test]
fn squash_request_error_source() {
    let join = SquashRequestError::Join(JoinError::TipMissing("refs/heads/request/docs".to_string()));
    assert_eq!(
        join.source().and_then(|s| s.downcast_ref::<JoinError>()),
        Some(&JoinError::TipMissing("refs/heads/request/docs".to_string()))
    );
    let squash = SquashRequestError::Squash(HookedCommitSquashError::Squash(SquashError::RefMissing {
        refname: "refs/heads/main".to_string(),
    }));
    assert!(matches!(
        squash.source().and_then(|s| s.downcast_ref::<SquashError>()),
        Some(SquashError::RefMissing { refname }) if refname == "refs/heads/main"
    ));
    let refused = SquashRequestError::Squash(HookedCommitSquashError::Refused(HookedCommitRefusal {
        hook: "pre-commit",
        code: 1,
        output: String::new(),
    }));
    assert!(refused.source().is_none());
}
