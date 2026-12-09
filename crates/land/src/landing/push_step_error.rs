//! PushStepError: what push_moving and the publish steps above it answer, before each entry point maps it to its own
//! error. A bare type; publish_error_from_push_step_tests and publish_recorded_error_from_push_step_tests cover the
//! two mappings.

use crate::landing::PublishError;
use oplog::OplogError;

/// Publish: a refusal or failure as PublishError carries it. NotRecorded: closing the push intent `op_id` failed after
/// the push answered; `pushed` says whether the remote took new (push_landed's answer), `error` is the op log's.
#[derive(Debug)]
pub(crate) enum PushStepError {
    Publish(PublishError),
    NotRecorded { op_id: String, pushed: bool, error: OplogError },
}
