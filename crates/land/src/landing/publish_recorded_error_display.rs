//! Display for PublishRecordedError: Publish shows the PublishError's text; PushNotRecorded says whether the push
//! went through (the words SPEC-land 04 gives cli) and names the push intent left open.

use crate::landing::PublishRecordedError;
use std::fmt;

impl fmt::Display for PublishRecordedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PublishRecordedError::Publish(e) => write!(f, "{e}"),
            PublishRecordedError::PushNotRecorded { op_id, pushed } => write!(
                f,
                "the push ran ({}) but the op log did not record it; push intent {op_id} is still open",
                if *pushed { "pushed" } else { "refused" }
            ),
        }
    }
}
