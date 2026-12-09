//! PushStepError: what push_moving and the publish steps above it answer, before the entry points map it to
//! PublishRecordedError. A bare type; publish_recorded_error_from_push_step_tests covers the mapping.

use crate::landing::PublishError;

/// Publish: a refusal or failure as PublishError carries it. NotRecorded: closing the push intent `op_id` failed after
/// the push answered; `pushed` says whether the remote took new (push_landed's answer).
#[derive(Debug)]
pub(crate) enum PushStepError {
    Publish(PublishError),
    NotRecorded { op_id: String, pushed: bool },
}
