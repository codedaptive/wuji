use std::path::{Path, PathBuf};
use wuji_types::{
    GitError, JoinError, JoinRunError, MappedReplay, MarkedFile, MergeTreeOutcome, Oid, Receipts, Settled,
};

pub trait JoinOps {
    fn replay_mapped(
        &self, base: &Oid, tip: &str, onto: &Oid, receipts: &Receipts,
    ) -> Result<Settled<MappedReplay>, JoinError>;
    fn replay_mapped_by_id(
        &self, base: &Oid, tip: &Oid, onto: &Oid, receipts: &Receipts,
    ) -> Result<Settled<MappedReplay>, JoinError>;
    fn replay_mapped_continued(
        &self, onto: &Oid, commit: &Oid, resolved: &Oid, replayed_tip: &Oid, remaining: &[Oid],
        receipts: &Receipts,
    ) -> Result<Settled<MappedReplay>, JoinError>;
    fn resolved_commit_of(&self, commit: &Oid, replayed_tip: &Oid, resolved_tree: &Oid) -> Result<Oid, JoinError>;
    fn replay_range_start_with_origin(
        &self, zone_tip: &Oid, origin_tip: Option<&Oid>, request_tip: &Oid, base: Option<&Oid>,
    ) -> Result<Option<Oid>, GitError>;
    fn settle_receipts(
        &self, onto: &Oid, outcome: MergeTreeOutcome, receipts: &Receipts,
    ) -> Result<Settled<MergeTreeOutcome>, JoinError>;
    fn read_marked_files(&self, folder: &Path, files: &[PathBuf]) -> Result<Vec<MarkedFile>, JoinRunError>;
    fn write_conflicted_files(
        &self, folder: &Path, tree: &Oid, files: Vec<PathBuf>,
    ) -> Result<(Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>), JoinRunError>;
}
