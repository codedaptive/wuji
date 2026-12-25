use std::path::PathBuf;
use wuji_types::{Joining, MergeTreeOutcome, Oid, OpenRequest, Partner, PartnerName, RequestBase, ValuedRecord};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JoinCall {
    ReplayMapped { base: Oid, tip: String, onto: Oid },
    ReplayMappedById { base: Oid, tip: Oid, onto: Oid },
    ReplayMappedContinued { onto: Oid, commit: Oid, resolved: Oid, replayed_tip: Oid, remaining: Vec<Oid> },
    ResolvedCommitOf { commit: Oid, replayed_tip: Oid, resolved_tree: Oid },
    ContinueLine { commit: Oid, remaining: Vec<Oid>, tip: Oid },
    ReplayRangeStartWithOrigin { zone_tip: Oid, origin_tip: Option<Oid>, request_tip: Oid, base: Option<Oid> },
    SettleReceipts { onto: Oid, outcome: MergeTreeOutcome },
    ReadMarkedFiles { folder: PathBuf, files: Vec<PathBuf> },
    WriteConflictedFiles { folder: PathBuf, tree: Oid, files: Vec<PathBuf> },
    Absorb { zone: String, request_ref: String, base: Oid, tree: Oid, paths: Vec<String>, actor: String },
    CheckRestoreJoinState { folder: PathBuf, op: ValuedRecord },
    JoinOnBaseWithOrigin {
        folder: PathBuf,
        zone: String,
        request_ref: String,
        base: RequestBase,
        origin_tip: Option<Oid>,
        names: Vec<PartnerName>,
        actor: String,
    },
    JoinCheckout { folder: PathBuf, parent_ref: String, branch_ref: String, base: Oid, actor: String },
    MakePartnerMerge { zone_tip: Oid, partners: Vec<Partner> },
    Overlap { requests: Vec<OpenRequest> },
    OverlapFor { requests: Vec<OpenRequest>, name: String },
    CutPartnerSide { name: PartnerName, pin: Option<String> },
    PartnerSide { partner: PartnerName, joining: Option<Joining> },
    PausedJoin { git_dir: PathBuf },
    PutBackResolutions { op: ValuedRecord },
    ReleasePartners { request_ref: String, base: RequestBase, actor: String },
    ResolveOnBase { folder: PathBuf, tree: Oid, actor: String },
    RestoreJoinState { folder: PathBuf, op: ValuedRecord },
}
