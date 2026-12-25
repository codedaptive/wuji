use crate::PublishRecordedError;

impl std::error::Error for PublishRecordedError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PublishRecordedError::Publish(e) => Some(e),
            PublishRecordedError::PushNotRecorded { .. } => None,
        }
    }
}
