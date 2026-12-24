use std::path::PathBuf;
use wuji_types::{GitError, JoinError, JoinRunError, MappedReplay, MarkedFile, MergeTreeOutcome, Oid, Settled};

#[derive(Debug)]
pub enum JoinMemoryAnswer {
    ReplayMapped(Result<Settled<MappedReplay>, JoinError>),
    ReplayMappedById(Result<Settled<MappedReplay>, JoinError>),
    ReplayMappedContinued(Result<Settled<MappedReplay>, JoinError>),
    ResolvedCommitOf(Result<Oid, JoinError>),
    ReplayRangeStartWithOrigin(Result<Option<Oid>, GitError>),
    SettleReceipts(Result<Settled<MergeTreeOutcome>, JoinError>),
    ReadMarkedFiles(Result<Vec<MarkedFile>, JoinRunError>),
    WriteConflictedFiles(Result<(Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>), JoinRunError>),
}
