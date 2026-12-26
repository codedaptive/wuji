use std::path::PathBuf;
use wuji_types::{
    AbsorbAnswer, BaseJoinAnswer, BaseJoinWith, ContinueLine, GitError, JoinAnswer, JoinError, JoinRunError,
    MappedReplay, MarkedFile, MergeTreeOutcome, Oid, OverlapPair, PartnerMerge, PartnerSide, PausedJoin, ReleaseAnswer,
    ResolutionsPutBack, ResolvedBase, RestoredJoin, Settled,
};

#[derive(Debug)]
pub enum JoinMemoryAnswer {
    ReplayMapped(Result<Settled<MappedReplay>, JoinError>),
    ReplayMappedById(Result<Settled<MappedReplay>, JoinError>),
    ReplayMappedContinued(Result<Settled<MappedReplay>, JoinError>),
    ResolvedCommitOf(Result<Oid, JoinError>),
    ContinueLine(Result<ContinueLine, JoinError>),
    ReplayRangeStartWithOrigin(Result<Option<Oid>, GitError>),
    SettleReceipts(Result<Settled<MergeTreeOutcome>, JoinError>),
    ReadMarkedFiles(Result<Vec<MarkedFile>, JoinRunError>),
    WriteConflictedFiles(Result<(Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>), JoinRunError>),
    Absorb(Result<AbsorbAnswer, JoinRunError>),
    AbsorbCheckout(Result<AbsorbAnswer, JoinRunError>),
    CheckRestoreJoinState(Result<(), JoinRunError>),
    JoinOnBaseWithOrigin(Result<Settled<BaseJoinWith>, JoinRunError>),
    JoinCheckout(Result<Settled<BaseJoinAnswer>, JoinRunError>),
    MakePartnerMerge(Result<Settled<PartnerMerge>, JoinError>),
    Overlap(Result<Vec<OverlapPair>, JoinError>),
    OverlapFor(Result<Vec<OverlapPair>, JoinError>),
    CutPartnerSide(Result<Option<PartnerSide>, JoinRunError>),
    PartnerSide(Result<PartnerSide, JoinRunError>),
    PausedJoin(Result<Option<PausedJoin>, JoinRunError>),
    PutBackResolutions(Result<ResolutionsPutBack, JoinRunError>),
    ReleasePartners(Result<Settled<ReleaseAnswer>, JoinRunError>),
    ResolveOnBase(Result<Settled<(JoinAnswer, Option<ResolvedBase>)>, JoinRunError>),
    RestoreJoinState(Result<RestoredJoin, JoinRunError>),
}
