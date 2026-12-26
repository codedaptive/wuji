use crate::{answer_picker::answer_picker, record_then_take::record_then_take};
use crate::replay::Replay;
use crate::replay_range::range;
use crate::{JoinCall, JoinMemory};
use std::path::{Path, PathBuf};
use wuji_api::{GitRefs, JoinOps};
use wuji_types::{
    onto_found, tip_found, AbsorbAnswer, BaseJoinAnswer, BaseJoinWith, ContinueLine, GitError, JoinAnswer, JoinError,
    JoinRunError, Joining, MarkedFile, MergeTreeOutcome, Oid, OpenRequest, OverlapPair, Partner, PartnerMerge,
    PartnerName, PartnerSide, PausedJoin, Receipts, ReleaseAnswer, RequestBase, ResolutionsPutBack, ResolvedBase,
    RestoredJoin, Settled, ValuedRecord,
};

impl<G: ?Sized + GitRefs> JoinOps for JoinMemory<'_, G> {
    fn replay_mapped(&self, base: &Oid, tip: &str, onto: &Oid, _: &Receipts) -> Replay {
        self.lock().calls.push(JoinCall::ReplayMapped { base: base.clone(), tip: tip.to_string(), onto: onto.clone() });
        onto_found(self.git.rev_parse(onto.as_str())?, onto)?;
        let tip_id = tip_found(self.git.read_ref(tip)?, tip)?;
        range(self, base, &tip_id, onto, "replay_mapped", answer_picker!(ReplayMapped))
    }

    fn replay_mapped_by_id(&self, base: &Oid, tip: &Oid, onto: &Oid, _: &Receipts) -> Replay {
        self.lock().calls.push(JoinCall::ReplayMappedById { base: base.clone(), tip: tip.clone(), onto: onto.clone() });
        onto_found(self.git.rev_parse(onto.as_str())?, onto)?;
        tip_found(self.git.rev_parse(tip.as_str())?, tip.as_str())?;
        range(self, base, tip, onto, "replay_mapped_by_id", answer_picker!(ReplayMappedById))
    }

    fn replay_mapped_continued(
        &self, onto: &Oid, commit: &Oid, resolved: &Oid, replayed_tip: &Oid, remaining: &[Oid], _: &Receipts,
    ) -> Replay {
        self.lock().calls.push(JoinCall::ReplayMappedContinued {
            onto: onto.clone(), commit: commit.clone(), resolved: resolved.clone(),
            replayed_tip: replayed_tip.clone(), remaining: remaining.to_vec(),
        });
        onto_found(self.git.rev_parse(onto.as_str())?, onto)?;
        self.take("replay_mapped_continued", answer_picker!(ReplayMappedContinued))
    }

    fn resolved_commit_of(&self, commit: &Oid, replayed_tip: &Oid, resolved_tree: &Oid) -> Result<Oid, JoinError> {
        record_then_take!(self, "resolved_commit_of", ResolvedCommitOf { commit, replayed_tip, resolved_tree })
    }

    fn continue_line(&self, commit: &Oid, remaining: &[Oid], tip: &Oid) -> Result<ContinueLine, JoinError> {
        record_then_take!(self, "continue_line", ContinueLine { commit, remaining, tip })
    }

    fn replay_range_start_with_origin(
        &self, zone_tip: &Oid, origin_tip: Option<&Oid>, request_tip: &Oid, base: Option<&Oid>,
    ) -> Result<Option<Oid>, GitError> {
        record_then_take!(self, "replay_range_start_with_origin", ReplayRangeStartWithOrigin {
            zone_tip, origin_tip: origin_tip.cloned(), request_tip, base: base.cloned(),
        })
    }

    fn settle_receipts(
        &self, onto: &Oid, outcome: MergeTreeOutcome, _: &Receipts,
    ) -> Result<Settled<MergeTreeOutcome>, JoinError> {
        self.lock().calls.push(JoinCall::SettleReceipts { onto: onto.clone(), outcome: outcome.clone() });
        if matches!(outcome, MergeTreeOutcome::Clean(_)) {
            return Ok(Settled { answer: outcome, settled: Vec::new() });
        }
        self.take("settle_receipts", answer_picker!(SettleReceipts))
    }

    fn read_marked_files(&self, folder: &Path, files: &[PathBuf]) -> Result<Vec<MarkedFile>, JoinRunError> {
        record_then_take!(self, "read_marked_files", ReadMarkedFiles { folder, files })
    }

    fn write_conflicted_files(
        &self, folder: &Path, tree: &Oid, files: Vec<PathBuf>,
    ) -> Result<(Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>), JoinRunError> {
        record_then_take!(self, "write_conflicted_files", WriteConflictedFiles { folder, tree, files })
    }

    fn absorb(
        &self, zone: &str, request_ref: &str, base: &Oid, tree: &Oid, paths: &[String], actor: &str,
    ) -> Result<AbsorbAnswer, JoinRunError> {
        record_then_take!(self, "absorb", Absorb { zone, request_ref, base, tree, paths, actor })
    }

    fn absorb_checkout(
        &self, parent_ref: &str, branch_ref: &str, base: &Oid, tree: &Oid, paths: &[String], actor: &str,
    ) -> Result<AbsorbAnswer, JoinRunError> {
        record_then_take!(self, "absorb_checkout", AbsorbCheckout { parent_ref, branch_ref, base, tree, paths, actor })
    }

    fn check_restore_join_state(&self, folder: &Path, op: &ValuedRecord) -> Result<(), JoinRunError> {
        record_then_take!(self, "check_restore_join_state", CheckRestoreJoinState { folder, op })
    }

    #[allow(clippy::too_many_arguments)]
    fn join_on_base_with_origin(
        &self, folder: &Path, zone: &str, request_ref: &str, base: &RequestBase, origin_tip: Option<&Oid>,
        names: &[PartnerName], actor: &str, _: &Receipts,
    ) -> Result<Settled<BaseJoinWith>, JoinRunError> {
        record_then_take!(self, "join_on_base_with_origin", JoinOnBaseWithOrigin {
            folder, zone, request_ref, base, origin_tip: origin_tip.cloned(), names, actor,
        })
    }

    fn join_checkout(
        &self, folder: &Path, parent_ref: &str, branch_ref: &str, base: &Oid, actor: &str, _: &Receipts,
    ) -> Result<Settled<BaseJoinAnswer>, JoinRunError> {
        record_then_take!(self, "join_checkout", JoinCheckout { folder, parent_ref, branch_ref, base, actor })
    }

    fn make_partner_merge(
        &self, zone_tip: &Oid, partners: &[Partner], _: &Receipts,
    ) -> Result<Settled<PartnerMerge>, JoinError> {
        record_then_take!(self, "make_partner_merge", MakePartnerMerge { zone_tip, partners })
    }

    fn overlap(&self, requests: &[OpenRequest]) -> Result<Vec<OverlapPair>, JoinError> {
        record_then_take!(self, "overlap", Overlap { requests })
    }

    fn overlap_for(&self, requests: &[OpenRequest], name: &str) -> Result<Vec<OverlapPair>, JoinError> {
        record_then_take!(self, "overlap_for", OverlapFor { requests, name })
    }

    fn cut_partner_side(&self, name: &PartnerName, pin: Option<&str>) -> Result<Option<PartnerSide>, JoinRunError> {
        record_then_take!(self, "cut_partner_side", CutPartnerSide { name, pin: pin.map(str::to_string) })
    }

    fn partner_side(&self, partner: &PartnerName, joining: Option<&Joining>) -> Result<PartnerSide, JoinRunError> {
        record_then_take!(self, "partner_side", PartnerSide { partner, joining: joining.cloned() })
    }

    fn paused_join(&self, git_dir: &Path) -> Result<Option<PausedJoin>, JoinRunError> {
        record_then_take!(self, "paused_join", PausedJoin { git_dir })
    }

    fn put_back_resolutions(&self, op: &ValuedRecord) -> Result<ResolutionsPutBack, JoinRunError> {
        record_then_take!(self, "put_back_resolutions", PutBackResolutions { op })
    }

    fn release_partners(
        &self, request_ref: &str, base: &RequestBase, actor: &str, _: &Receipts,
    ) -> Result<Settled<ReleaseAnswer>, JoinRunError> {
        record_then_take!(self, "release_partners", ReleasePartners { request_ref, base, actor })
    }

    fn resolve_on_base(
        &self, folder: &Path, tree: &Oid, actor: &str, _: &Receipts,
    ) -> Result<Settled<(JoinAnswer, Option<ResolvedBase>)>, JoinRunError> {
        record_then_take!(self, "resolve_on_base", ResolveOnBase { folder, tree, actor })
    }

    fn restore_join_state(&self, folder: &Path, op: &ValuedRecord) -> Result<RestoredJoin, JoinRunError> {
        record_then_take!(self, "restore_join_state", RestoreJoinState { folder, op })
    }
}
