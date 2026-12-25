use crate::landing::PushStepError;
use wuji_types::PublishError;

impl From<PublishError> for PushStepError {
    fn from(error: PublishError) -> Self {
        PushStepError::Publish(error)
    }
}
