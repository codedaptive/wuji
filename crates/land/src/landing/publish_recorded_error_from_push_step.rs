use crate::landing::PushStepError;
use wuji_types::PublishRecordedError;

impl From<PushStepError> for PublishRecordedError {
    fn from(error: PushStepError) -> Self {
        match error {
            PushStepError::Publish(error) => PublishRecordedError::Publish(error),
            PushStepError::NotRecorded { op_id, pushed } => PublishRecordedError::PushNotRecorded { op_id, pushed },
        }
    }
}
