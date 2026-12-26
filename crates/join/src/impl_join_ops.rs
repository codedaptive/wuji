use crate::Join;
use std::path::{Path, PathBuf};
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{
    AbsorbAnswer, BaseJoinAnswer, BaseJoinWith, ContinueLine, GitError, JoinAnswer, JoinError, JoinRunError, Joining,
    MappedReplay, MarkedFile, MergeTreeOutcome, Oid, OpenRequest, OverlapPair, Partner, PartnerMerge, PartnerName,
    PartnerSide, PausedJoin, Receipts, ReleaseAnswer, RequestBase, ResolutionsPutBack, ResolvedBase, RestoredJoin,
    Settled, ValuedRecord,
};

impl<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitFolder, L: ?Sized + LogOps> JoinOps
    for Join<'_, G, L>
{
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

    fn continue_line(&self, commit: &Oid, remaining: &[Oid], tip: &Oid) -> Result<ContinueLine, JoinError> {
        crate::continue_line(self.git, commit, remaining, tip)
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

    fn absorb(
        &self, zone: &str, request_ref: &str, base: &Oid, tree: &Oid, paths: &[String], actor: &str,
    ) -> Result<AbsorbAnswer, JoinRunError> {
        crate::absorb(self.git, self.log, zone, request_ref, base, tree, paths, actor)
    }

    fn absorb_checkout(
        &self, parent_ref: &str, branch_ref: &str, base: &Oid, tree: &Oid, paths: &[String], actor: &str,
    ) -> Result<AbsorbAnswer, JoinRunError> {
        crate::absorb_checkout(self.git, self.log, parent_ref, branch_ref, base, tree, paths, actor)
    }

    fn check_restore_join_state(&self, folder: &Path, op: &ValuedRecord) -> Result<(), JoinRunError> {
        crate::check_restore_join_state(self.git, self.fs, folder, op)
    }

    #[allow(clippy::too_many_arguments)]
    fn join_on_base_with_origin(
        &self, folder: &Path, zone: &str, request_ref: &str, base: &RequestBase, origin_tip: Option<&Oid>,
        names: &[PartnerName], actor: &str, receipts: &Receipts,
    ) -> Result<Settled<BaseJoinWith>, JoinRunError> {
        crate::join_on_base_with_origin_settling(
            self.git, self.log, self.fs, folder, zone, request_ref, base, origin_tip, names, actor, receipts,
        )
    }

    fn join_checkout(
        &self, folder: &Path, parent_ref: &str, branch_ref: &str, base: &Oid, actor: &str, receipts: &Receipts,
    ) -> Result<Settled<BaseJoinAnswer>, JoinRunError> {
        crate::join_checkout_settling(
            self.git, self.log, self.fs, folder, parent_ref, branch_ref, base, actor, receipts,
        )
    }

    fn make_partner_merge(
        &self, zone_tip: &Oid, partners: &[Partner], receipts: &Receipts,
    ) -> Result<Settled<PartnerMerge>, JoinError> {
        crate::make_partner_merge_settling(self.git, zone_tip, partners, receipts)
    }

    fn overlap(&self, requests: &[OpenRequest]) -> Result<Vec<OverlapPair>, JoinError> {
        crate::overlap(self.git, requests)
    }

    fn overlap_for(&self, requests: &[OpenRequest], name: &str) -> Result<Vec<OverlapPair>, JoinError> {
        crate::overlap_for(self.git, requests, name)
    }

    fn cut_partner_side(&self, name: &PartnerName, pin: Option<&str>) -> Result<Option<PartnerSide>, JoinRunError> {
        crate::cut_partner_side(self.git, name, pin)
    }

    fn partner_side(&self, partner: &PartnerName, joining: Option<&Joining>) -> Result<PartnerSide, JoinRunError> {
        crate::partner_side(self.git, partner, joining)
    }

    fn paused_join(&self, git_dir: &Path) -> Result<Option<PausedJoin>, JoinRunError> {
        crate::paused_join(self.fs, git_dir)
    }

    fn put_back_resolutions(&self, op: &ValuedRecord) -> Result<ResolutionsPutBack, JoinRunError> {
        crate::put_back_resolutions(self.git, self.fs, op)
    }

    fn release_partners(
        &self, request_ref: &str, base: &RequestBase, actor: &str, receipts: &Receipts,
    ) -> Result<Settled<ReleaseAnswer>, JoinRunError> {
        crate::release_partners_settling(self.git, self.log, self.fs, request_ref, base, actor, receipts)
    }

    fn resolve_on_base(
        &self, folder: &Path, tree: &Oid, actor: &str, receipts: &Receipts,
    ) -> Result<Settled<(JoinAnswer, Option<ResolvedBase>)>, JoinRunError> {
        crate::resolve_on_base_settling(self.git, self.log, self.fs, folder, tree, actor, receipts)
    }

    fn restore_join_state(&self, folder: &Path, op: &ValuedRecord) -> Result<RestoredJoin, JoinRunError> {
        crate::restore_join_state(self.git, self.fs, folder, op)
    }
}
