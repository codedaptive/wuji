use std::path::PathBuf;
use wuji_types::{MergeTreeOutcome, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JoinCall {
    ReplayMapped { base: Oid, tip: String, onto: Oid },
    ReplayMappedById { base: Oid, tip: Oid, onto: Oid },
    ReplayMappedContinued { onto: Oid, commit: Oid, resolved: Oid, replayed_tip: Oid, remaining: Vec<Oid> },
    ResolvedCommitOf { commit: Oid, replayed_tip: Oid, resolved_tree: Oid },
    ReplayRangeStartWithOrigin { zone_tip: Oid, origin_tip: Option<Oid>, request_tip: Oid, base: Option<Oid> },
    SettleReceipts { onto: Oid, outcome: MergeTreeOutcome },
    ReadMarkedFiles { folder: PathBuf, files: Vec<PathBuf> },
    WriteConflictedFiles { folder: PathBuf, tree: Oid, files: Vec<PathBuf> },
}
