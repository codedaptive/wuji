//! PushStepError from a PublishError, so `?` carries a step's PublishError up through push_moving and the steps above
//! it. No sibling unit test: it wraps the error unchanged.

use crate::landing::{PublishError, PushStepError};

impl From<PublishError> for PushStepError {
    /// The error unchanged, as Publish.
    fn from(error: PublishError) -> Self {
        PushStepError::Publish(error)
    }
}
