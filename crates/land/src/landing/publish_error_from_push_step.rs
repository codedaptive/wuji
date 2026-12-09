//! PublishError from a PushStepError: the mapping of the entry points that answer PublishError
//! (publish_with_push_judged, publish_hotfix_checked). publish_error_from_push_step_tests covers it.

use crate::landing::{PublishError, PushStepError};

impl From<PushStepError> for PublishError {
    /// Publish's error unchanged; a push intent close failing after the push answered is that close's Oplog error.
    fn from(error: PushStepError) -> Self {
        match error {
            PushStepError::Publish(error) => error,
            PushStepError::NotRecorded { error, .. } => PublishError::Oplog(error),
        }
    }
}
