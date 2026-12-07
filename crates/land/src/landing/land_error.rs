//! LandError: why land_batch_with, back_out, commit_files_with_commit_hooks or one of publish_with_gate's ops was
//! refused; publish_with_gate wraps it as PublishError::Land and commit_files_with_commit_hooks as CommitFilesError::Land. A bare
//! type; land_error_display_tests exercises the OpFailed, OpRepeated, NoZone, NoLandingState,
//! IntegrationElsewhere and State texts, land_error_source_tests its source,
//! landing_applied_tests the op variants.

use crate::landing::LandingStateError;
use crate::squash::SquashError;
use gitio::{GitError, Oid};
use oplog::{OpRecord, OplogError, WujiTrailerError};

/// A land_batch_with, back_out, commit_files_with_commit_hooks or publish_with_gate op refusal. Debug only: SquashError, OplogError,
/// WujiTrailerError and LandingStateError are neither Clone nor Eq.
#[derive(Debug)]
pub enum LandError {
    /// Reading the origin or integration tip, or checking the merge's attribute source, failed.
    Squash(SquashError),
    /// A git run failed.
    Git(GitError),
    /// Reading or writing the op log failed, or git failed inside apply.
    Oplog(OplogError),
    /// The squash commit's Wuji trailers could not be read.
    Trailers(WujiTrailerError),
    /// The landing state could not be read, written or removed.
    State(LandingStateError),
    /// The squash commit carries no Wuji-Zone trailer, so its landing message cannot name the zone.
    NoZone { commit: Oid },
    /// Integration is not at origin and no landing state names a landing in flight.
    NoLandingState { origin: Oid, integration: Oid },
    /// back_out (or publish backing out): integration is at neither origin, nor the batch's tip, nor the point before
    /// its newest member.
    IntegrationElsewhere { expected: Oid, actual: Oid },
    /// The ref (integration, the origin or the squash ref) was not at its expected value,
    /// so the op moved nothing; its `failed` record.
    OpFailed(OpRecord),
    /// The log already held a done op with this attempt's key, so this attempt moved nothing; that done record.
    OpRepeated(OpRecord),
}
