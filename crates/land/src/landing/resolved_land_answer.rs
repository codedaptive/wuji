//! ResolvedLandAnswer: what land_batch_checked_with_resolution did. A bare type with no sibling test; the landing_zit
//! tests in resolution.rs exercise each variant.

use crate::landing::BatchLandAnswer;
use std::path::PathBuf;

/// The answer of a landing on a resolution (SPEC-land 03, "A landing on a resolution").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolvedLandAnswer {
    /// What land_batch_checked_settling would answer but Conflicted: Landed (on the resolution's tree for a new landing), Busy,
    /// ZoneInBatch, or a repeat's Landed.
    Batch(BatchLandAnswer),
    /// The landing is a fast-forward or a clean merge, so it takes no resolution; nothing was written.
    NotConflicted,
    /// The resolution's tree differs from the conflicted merge's at these paths, none of them conflicted; nothing
    /// was written.
    OutsideConflicts { paths: Vec<PathBuf> },
}
