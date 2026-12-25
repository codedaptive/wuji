use crate::{BatchLandAnswer, ResolvedLandAnswer};

impl From<BatchLandAnswer> for ResolvedLandAnswer {
    fn from(answer: BatchLandAnswer) -> ResolvedLandAnswer {
        ResolvedLandAnswer::Batch(answer)
    }
}
