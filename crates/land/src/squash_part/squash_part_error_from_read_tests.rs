// codechi:test zut

use super::{squash_part_error_from_read, SquashPartError};
use crate::after_publish::AfterPublishError;
use crate::squash::{HookedCommitSquashError, SquashError};
use wuji_types::GitError;

#[test]
fn a_read_failure_becomes_the_squash_git_refusal() {
    let git = GitError { args: vec!["for-each-ref".to_string()], code: Some(128), stderr: "bad".to_string() };
    let mapped = squash_part_error_from_read(AfterPublishError::Git(git.clone()));
    assert!(matches!(mapped, SquashPartError::Squash(HookedCommitSquashError::Squash(SquashError::Git(e))) if e == git));
    let other = squash_part_error_from_read(AfterPublishError::NoSquashOf { zone: "land".to_string() });
    assert!(matches!(other, SquashPartError::Squash(HookedCommitSquashError::Squash(SquashError::Git(e))) if e.args.is_empty() && e.code.is_none() && e.stderr.contains("land")));
}
