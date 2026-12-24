use crate::Join;
use std::path::{Path, PathBuf};
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, JoinOps};
use wuji_types::{
    GitError, JoinError, JoinRunError, MappedReplay, MarkedFile, MergeTreeOutcome, Oid, Receipts, Settled,
};

impl<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitFolder> JoinOps for Join<'_, G> {
    fn replay_mapped(
        &self, base: &Oid, tip: &str, onto: &Oid, receipts: &Receipts,
    ) -> Result<Settled<MappedReplay>, JoinError> {
        crate::replay_mapped_settling(self.git, base, tip, onto, receipts)
    }

    fn replay_mapped_by_id(
        &self, base: &Oid, tip: &Oid, onto: &Oid, receipts: &Receipts,
    ) -> Result<Settled<MappedReplay>, JoinError> {
        crate::replay_mapped_by_id_settling(self.git, base, tip, onto, receipts)
    }

    fn replay_mapped_continued(
        &self, onto: &Oid, commit: &Oid, resolved: &Oid, replayed_tip: &Oid, remaining: &[Oid],
        receipts: &Receipts,
    ) -> Result<Settled<MappedReplay>, JoinError> {
        crate::replay_mapped_continued_settling(self.git, onto, commit, resolved, replayed_tip, remaining, receipts)
    }

    fn resolved_commit_of(&self, commit: &Oid, replayed_tip: &Oid, resolved_tree: &Oid) -> Result<Oid, JoinError> {
        crate::resolved_commit_of(self.git, commit, replayed_tip, resolved_tree)
    }

    fn replay_range_start_with_origin(
        &self, zone_tip: &Oid, origin_tip: Option<&Oid>, request_tip: &Oid, base: Option<&Oid>,
    ) -> Result<Option<Oid>, GitError> {
        crate::replay_range_start_with_origin(self.git, zone_tip, origin_tip, request_tip, base)
    }

    fn settle_receipts(
        &self, onto: &Oid, outcome: MergeTreeOutcome, receipts: &Receipts,
    ) -> Result<Settled<MergeTreeOutcome>, JoinError> {
        crate::settle_receipts(self.git, onto, outcome, receipts)
    }

    fn read_marked_files(&self, folder: &Path, files: &[PathBuf]) -> Result<Vec<MarkedFile>, JoinRunError> {
        crate::read_marked_files(self.fs, folder, files)
    }

    fn write_conflicted_files(
        &self, folder: &Path, tree: &Oid, files: Vec<PathBuf>,
    ) -> Result<(Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>), JoinRunError> {
        crate::write_conflicted_files(self.git, folder, tree, files)
    }
}
