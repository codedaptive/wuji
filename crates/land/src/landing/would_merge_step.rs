use crate::landing::LandingTarget;
use std::ops::ControlFlow;
use wuji_types::{Oid, WouldMergeWith};

pub(crate) fn would_merge_step(step: usize, commit: &Oid, target: LandingTarget) -> ControlFlow<WouldMergeWith, Oid> {
    match target {
        LandingTarget::Commit(tip) => ControlFlow::Continue(tip),
        LandingTarget::Conflicted { files, .. } => {
            ControlFlow::Break(WouldMergeWith::Conflicted { step, commit: commit.clone(), files })
        }
    }
}
