use wuji_types::{MergeTreeOutcome, WouldMerge};

pub(crate) fn would_merge_from(outcome: MergeTreeOutcome) -> WouldMerge {
    match outcome {
        MergeTreeOutcome::Clean(_) => WouldMerge::Yes,
        MergeTreeOutcome::Conflicted { files, .. } => WouldMerge::No { files },
    }
}
