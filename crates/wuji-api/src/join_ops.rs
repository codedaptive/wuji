use std::path::{Path, PathBuf};
use wuji_types::{
    AbsorbAnswer, BaseJoinAnswer, BaseJoinWith, ContinueLine, GitError, JoinAnswer, JoinError, JoinRunError, Joining,
    MappedReplay, MarkedFile, MergeTreeOutcome, Oid, OpenRequest, OverlapPair, Partner, PartnerMerge, PartnerName,
    PartnerSide, PausedJoin, Receipts, ReleaseAnswer, RequestBase, ResolutionsPutBack, ResolvedBase, RestoredJoin,
    Settled, ValuedRecord,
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
    fn continue_line(&self, commit: &Oid, remaining: &[Oid], tip: &Oid) -> Result<ContinueLine, JoinError>;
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
    fn absorb(
        &self, zone: &str, request_ref: &str, base: &Oid, tree: &Oid, paths: &[String], actor: &str,
    ) -> Result<AbsorbAnswer, JoinRunError>;
    fn absorb_checkout(
        &self, parent_ref: &str, branch_ref: &str, base: &Oid, tree: &Oid, paths: &[String], actor: &str,
    ) -> Result<AbsorbAnswer, JoinRunError>;
    fn check_restore_join_state(&self, folder: &Path, op: &ValuedRecord) -> Result<(), JoinRunError>;
    #[allow(clippy::too_many_arguments)]
    fn join_on_base_with_origin(
        &self, folder: &Path, zone: &str, request_ref: &str, base: &RequestBase, origin_tip: Option<&Oid>,
        names: &[PartnerName], actor: &str, receipts: &Receipts,
    ) -> Result<Settled<BaseJoinWith>, JoinRunError>;
    fn join_checkout(
        &self, folder: &Path, parent_ref: &str, branch_ref: &str, base: &Oid, actor: &str, receipts: &Receipts,
    ) -> Result<Settled<BaseJoinAnswer>, JoinRunError>;
    fn make_partner_merge(
        &self, zone_tip: &Oid, partners: &[Partner], receipts: &Receipts,
    ) -> Result<Settled<PartnerMerge>, JoinError>;
    fn overlap(&self, requests: &[OpenRequest]) -> Result<Vec<OverlapPair>, JoinError>;
    fn overlap_for(&self, requests: &[OpenRequest], name: &str) -> Result<Vec<OverlapPair>, JoinError>;
    fn cut_partner_side(&self, name: &PartnerName, pin: Option<&str>) -> Result<Option<PartnerSide>, JoinRunError>;
    fn partner_side(&self, partner: &PartnerName, joining: Option<&Joining>) -> Result<PartnerSide, JoinRunError>;
    fn paused_join(&self, git_dir: &Path) -> Result<Option<PausedJoin>, JoinRunError>;
    fn put_back_resolutions(&self, op: &ValuedRecord) -> Result<ResolutionsPutBack, JoinRunError>;
    fn release_partners(
        &self, request_ref: &str, base: &RequestBase, actor: &str, receipts: &Receipts,
    ) -> Result<Settled<ReleaseAnswer>, JoinRunError>;
    fn resolve_on_base(
        &self, folder: &Path, tree: &Oid, actor: &str, receipts: &Receipts,
    ) -> Result<Settled<(JoinAnswer, Option<ResolvedBase>)>, JoinRunError>;
    fn restore_join_state(&self, folder: &Path, op: &ValuedRecord) -> Result<RestoredJoin, JoinRunError>;
}
