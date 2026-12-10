//! From<BatchLandAnswer> for ResolvedLandAnswer: land_batch_with_target's own answers inside Batch. No sibling test;
//! the landing_zit tests in resolution.rs exercise it (a repeat's Landed).

use crate::landing::{BatchLandAnswer, ResolvedLandAnswer};

impl From<BatchLandAnswer> for ResolvedLandAnswer {
    /// Batch(answer).
    fn from(answer: BatchLandAnswer) -> ResolvedLandAnswer {
        ResolvedLandAnswer::Batch(answer)
    }
}
