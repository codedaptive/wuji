use crate::squash::WouldMerge;
use wuji_types::MergeTreeOutcome;

pub(crate) fn would_merge_from(outcome: MergeTreeOutcome) -> WouldMerge {
    match outcome {
        MergeTreeOutcome::Clean(_) => WouldMerge::Yes,
        MergeTreeOutcome::Conflicted { files, .. } => WouldMerge::No { files },
    }
}
