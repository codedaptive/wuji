use crate::{SquashPartError, SquashRequestError};

impl From<SquashPartError> for SquashRequestError {
    fn from(error: SquashPartError) -> Self {
        match error {
            SquashPartError::Squash(e) => SquashRequestError::Squash(e),
            SquashPartError::State(e) => SquashRequestError::State(e),
            SquashPartError::Join(e) => SquashRequestError::Join(e),
            SquashPartError::OpFailed(record) => SquashRequestError::OpFailed(record),
            SquashPartError::OpRepeated(record) => SquashRequestError::OpRepeated(record),
        }
    }
}
