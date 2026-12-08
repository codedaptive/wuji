//! squash_part_error_from_read: the one place an AfterPublishError from the reads squash_part shares with
//! after_publish (read_held, read_zone_records) becomes a SquashPartError. squash_part_error_from_read_tests covers it.

use crate::after_publish::AfterPublishError;
use crate::squash::{HookedCommitSquashError, SquashError};
use crate::squash_part::SquashPartError;
use gitio::GitError;

/// Git is `Squash(HookedCommitSquashError::Squash(SquashError::Git))`, as the spec says, so SquashPartError needs no
/// arm of its own for these reads. read_held and read_zone_records fail only with Git; the other variants are mapped
/// anyway so the conversion stays total and cannot panic if a reader ever returns one: Squash and Join as their own
/// arms, and the rest as a git error carrying the variant's text, since they all mean the zone's state could not be
/// read as expected.
pub(crate) fn squash_part_error_from_read(error: AfterPublishError) -> SquashPartError {
    let squash = |e: SquashError| SquashPartError::Squash(HookedCommitSquashError::Squash(e));
    match error {
        AfterPublishError::Git(e) => squash(SquashError::Git(e)),
        AfterPublishError::Squash(e) => squash(e),
        AfterPublishError::Join(e) => SquashPartError::Join(e),
        other => squash(SquashError::Git(GitError { args: vec![], code: None, stderr: other.to_string() })),
    }
}
