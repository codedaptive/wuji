//! PublishRecordedError: why publish_with_push_judged_recorded or publish_hotfix_recorded was refused. A bare type;
//! publish_recorded_error_display_tests covers its text, publish_recorded_error_source_tests its source.

use crate::landing::PublishError;

/// A publish refusal, with a push the op log did not record told apart. Debug only: PublishError is neither Clone nor
/// Eq.
#[derive(Debug)]
pub enum PublishRecordedError {
    /// Any other refusal or failure, as PublishError carries it.
    Publish(PublishError),
    /// Closing the push intent `op_id` failed after the push answered (a held op log included), a refused push
    /// included: then PushRefused and the judging of a refused push are not answered. `pushed` says whether the
    /// remote took the new commit (a refused push leaves it false unless the remote is found at or past it). The
    /// intent stays open, the local origin has not moved, and the next publish settles the intent from the remote and
    /// finishes (SPEC-land 04 "A push not recorded").
    PushNotRecorded { op_id: String, pushed: bool },
}
