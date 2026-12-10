//! PublishRecordedError as a std error: Publish's source is the PublishError; PushNotRecorded has none.

use crate::landing::PublishRecordedError;

impl std::error::Error for PublishRecordedError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PublishRecordedError::Publish(e) => Some(e),
            PublishRecordedError::PushNotRecorded { .. } => None,
        }
    }
}
