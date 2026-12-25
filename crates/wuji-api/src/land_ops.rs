use std::path::{Path, PathBuf};
use std::time::Duration;
use wuji_types::{
    AfterPublishError, Backup, BackupError, BatchBackOutAnswer, BatchLandAnswer, BatchMember, BisectError,
    BisectReport, ChainError, CommitFilesAnswer, EvidenceChecked, EvidenceEntry, EvidenceError, EvidenceFile,
    EvidenceGap, EvidenceRule, EvidenceStage, GitError, GuardChainState, GuardError, GuardFile, GuardHook,
    GuardRemoved, GuardState, HookedCommitFilesCommitError, HookedCommitSquashError, HooksPathError, HotfixJudged,
    HotfixRule, LandError, LandRefs, LandingRequest, LandingStateError, Oid, OpenRequest, OriginEvidence,
    PromoteError, Promoted, PublishJudged, PublishRecordedError, Receipts, RecordEvidenceAnswer, RefFacts,
    RereviewAnswer, RereviewError, ResolvedLandAnswer, Restored, Settled, Squash, SquashAnswer, SquashError,
    SquashPart, SquashPartAnswer, SquashPartError, SquashRequestAnswer, SquashRequestError, TestCommand,
    WithdrawAnswer, WithdrawError, WouldMerge, WouldMergeWith, ZoneMove, ZonePauseError, ZoneReplayPause,
    ZoneRequests, ZoneResolveError, ZoneResolved,
};

pub trait LandOps {
    fn read_squash(&self, commit: &Oid) -> Result<Squash, SquashError>;
    fn squash_with_commit_hooks(
        &self, refs: &LandRefs, zone: &str, actor: &str, message: Option<&str>, receipts: &Receipts,
    ) -> Result<Settled<SquashAnswer>, HookedCommitSquashError>;
    fn squash_part_with_commit_hooks(
        &self, refs: &LandRefs, zone: &str, part: &SquashPart, actor: &str, message: Option<&str>,
        receipts: &Receipts,
    ) -> Result<Settled<SquashPartAnswer>, SquashPartError>;
    #[allow(clippy::too_many_arguments)]
    fn squash_request_with_commit_hooks(
        &self, refs: &LandRefs, zone: &str, request: &str, request_ref: &str, base: Option<&Oid>, actor: &str,
        message: Option<&str>, receipts: &Receipts,
    ) -> Result<Settled<SquashRequestAnswer>, SquashRequestError>;
    fn would_merge(
        &self, refs: &LandRefs, squash: &Squash, receipts: &Receipts,
    ) -> Result<Settled<WouldMerge>, SquashError>;
    fn would_merge_with(
        &self, refs: &LandRefs, squash: &Squash, with: &[Squash], receipts: &Receipts,
    ) -> Result<Settled<WouldMergeWith>, LandError>;
    fn land_batch_checked(
        &self, refs: &LandRefs, squash: &Squash, actor: &str, rule: Option<&EvidenceRule>, receipts: &Receipts,
    ) -> Result<Settled<EvidenceChecked<BatchLandAnswer>>, LandError>;
    fn land_batch_checked_with_resolution(
        &self, refs: &LandRefs, squash: &Squash, resolution: &Oid, actor: &str, rule: Option<&EvidenceRule>,
        receipts: &Receipts,
    ) -> Result<Settled<EvidenceChecked<ResolvedLandAnswer>>, LandError>;
    fn back_out_batch(&self, refs: &LandRefs, actor: &str) -> Result<BatchBackOutAnswer, LandError>;
    fn commit_files_with_commit_hooks(
        &self, refs: &LandRefs, paths: &[PathBuf], message: &str, actor: &str,
    ) -> Result<CommitFilesAnswer, HookedCommitFilesCommitError>;
    fn read_landing_batch(&self) -> Result<Option<Vec<BatchMember>>, LandingStateError>;
    fn read_landing_requests(&self) -> Result<Option<Vec<LandingRequest>>, LandingStateError>;
    fn read_landing_resolutions(&self) -> Result<Option<Vec<(String, Oid)>>, LandingStateError>;
    fn publish_with_push_judged_recorded(
        &self, refs: &LandRefs, actor: &str, push: bool, catch_up: bool, rule: Option<&EvidenceRule>,
    ) -> Result<PublishJudged, PublishRecordedError>;
    #[allow(clippy::too_many_arguments)]
    fn publish_hotfix_recorded(
        &self, refs: &LandRefs, actor: &str, push: bool, catch_up: bool, rule: Option<&EvidenceRule>,
        hotfix_rule: Option<&HotfixRule>, hotfix: &Oid,
    ) -> Result<HotfixJudged, PublishRecordedError>;
    fn after_publish_pausing(
        &self, refs: &LandRefs, published: &ZoneRequests, others: &[ZoneRequests], actor: &str,
        receipts: &Receipts,
    ) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError>;
    fn after_hotfix_pausing(
        &self, refs: &LandRefs, zones: &[ZoneRequests], actor: &str, receipts: &Receipts,
    ) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError>;
    fn pause_zone_replay(&self, folder: &Path, pause: &ZoneReplayPause) -> Result<PathBuf, ZonePauseError>;
    fn resolve_zone_replay(
        &self, folder: &Path, tree: &Oid, actor: &str, receipts: &Receipts, open_requests: &[OpenRequest],
    ) -> Result<Settled<ZoneResolved>, ZoneResolveError>;
    fn published_zone_squash(&self, refs: &LandRefs, zone: &str) -> Result<Option<Oid>, AfterPublishError>;
    fn check_hooks_path(&self) -> Result<(), HooksPathError>;
    fn check_chain(&self, chain: &str) -> Result<(), ChainError>;
    fn read_guard_file(&self) -> Result<Option<GuardFile>, GuardError>;
    fn read_guard_chain(&self) -> Result<Option<String>, GuardError>;
    fn guard_status(&self) -> Result<GuardState, GuardError>;
    fn guard_chain_status(&self) -> Result<GuardChainState, GuardError>;
    fn guard_install_chained(
        &self, refs: &LandRefs, chain: Option<&str>, protected: &[String],
    ) -> Result<(), GuardError>;
    fn guard_uninstall(&self) -> Result<GuardRemoved, GuardError>;
    fn read_guard_evidence(
        &self, hook: &GuardHook, input: &str, refs: &LandRefs,
    ) -> Result<Vec<OriginEvidence>, GitError>;
    fn read_guard_packs(
        &self, hook: &GuardHook, input: &str, refs: &LandRefs, protected: &[String],
    ) -> Result<Vec<RefFacts>, GitError>;
    fn rewrite_old_guard_hooks(&self) -> Result<Vec<PathBuf>, GuardError>;
    fn record_evidence(
        &self, name: &str, commit: &Oid, actor: &str, detail: &str, file: Option<&EvidenceFile>,
    ) -> Result<RecordEvidenceAnswer, EvidenceError>;
    fn evidence_for(&self, commit: &Oid) -> Result<Vec<EvidenceEntry>, GitError>;
    fn missing_evidence(
        &self, rule: &EvidenceRule, stage: EvidenceStage, commits: &[Oid],
    ) -> Result<Vec<EvidenceGap>, GitError>;
    fn bisect(
        &self, probe_root: &Path, refs: &LandRefs, last_pass: &Oid, failed: &Oid, test_command: &TestCommand,
        timeout: Duration,
    ) -> Result<BisectReport, BisectError>;
    fn culprit_resolution(&self, commit: &Oid) -> Result<Option<Oid>, BisectError>;
    fn backup(&self, refs: &LandRefs, actor: &str) -> Result<Backup, BackupError>;
    fn restore_backup(&self, refs: &LandRefs, host: &str, actor: &str) -> Result<Vec<Restored>, BackupError>;
    fn promote(
        &self, refs: &LandRefs, protected: &[String], branch: &str, commit: &str, actor: &str,
    ) -> Result<Promoted, PromoteError>;
    fn answer_rereview(&self, reviewed: &Oid, new: &Oid) -> Result<RereviewAnswer, RereviewError>;
    fn withdraw(&self, refs: &LandRefs, zone: &str, actor: &str) -> Result<WithdrawAnswer, WithdrawError>;
    fn withdraw_request(
        &self, refs: &LandRefs, zone: &str, request: &str, actor: &str,
    ) -> Result<WithdrawAnswer, WithdrawError>;
}
