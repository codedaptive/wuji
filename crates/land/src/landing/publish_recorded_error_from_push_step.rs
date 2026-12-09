//! PublishRecordedError from a PushStepError: the mapping of publish_with_push_judged_recorded.
//! publish_recorded_error_from_push_step_tests covers it.

use crate::landing::{PublishRecordedError, PushStepError};

impl From<PushStepError> for PublishRecordedError {
    /// Publish's error unchanged; a push intent close failing after the push answered is PushNotRecorded with its
    /// op ID and whether the remote took new, the op log's error dropped.
    fn from(error: PushStepError) -> Self {
        match error {
            PushStepError::Publish(error) => PublishRecordedError::Publish(error),
            PushStepError::NotRecorded { op_id, pushed, .. } => PublishRecordedError::PushNotRecorded { op_id, pushed },
        }
    }
}
