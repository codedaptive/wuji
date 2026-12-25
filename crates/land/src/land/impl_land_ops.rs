use crate::Land;
use std::path::{Path, PathBuf};
use std::time::Duration;
use wuji_api::{
    GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, JoinOps, LandOps, LogOps, SnapshotOps,
};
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

impl<G, L, G2, L2, J, S> LandOps for Land<'_, G, L, G2, L2, J, S>
where
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitRemote + GitFolder,
    L: LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects + GitFolder,
    L2: LogOps,
    J: ?Sized + JoinOps,
    S: ?Sized + SnapshotOps,
{
    fn read_squash(&self, commit: &Oid) -> Result<Squash, SquashError> {
        crate::read_squash(self.git, commit)
    }

    fn squash_with_commit_hooks(
        &self, refs: &LandRefs, zone: &str, actor: &str, message: Option<&str>, receipts: &Receipts,
    ) -> Result<Settled<SquashAnswer>, HookedCommitSquashError> {
        crate::squash_with_commit_hooks_settling(
            self.git, self.log, self.join, refs, zone, actor, message, receipts,
        )
    }

    fn squash_part_with_commit_hooks(
        &self, refs: &LandRefs, zone: &str, part: &SquashPart, actor: &str, message: Option<&str>,
        receipts: &Receipts,
    ) -> Result<Settled<SquashPartAnswer>, SquashPartError> {
        crate::squash_part_with_commit_hooks_settling(
            self.git, self.log, self.join, self.fs, refs, zone, part, actor, message, receipts,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn squash_request_with_commit_hooks(
        &self, refs: &LandRefs, zone: &str, request: &str, request_ref: &str, base: Option<&Oid>, actor: &str,
        message: Option<&str>, receipts: &Receipts,
    ) -> Result<Settled<SquashRequestAnswer>, SquashRequestError> {
        crate::squash_request_with_commit_hooks(
            self.git, self.log, self.join, self.fs, refs, zone, request, request_ref, base, actor, message,
            receipts,
        )
    }

    fn would_merge(
        &self, refs: &LandRefs, squash: &Squash, receipts: &Receipts,
    ) -> Result<Settled<WouldMerge>, SquashError> {
        crate::would_merge_settling(self.git, self.join, refs, squash, receipts)
    }

    fn would_merge_with(
        &self, refs: &LandRefs, squash: &Squash, with: &[Squash], receipts: &Receipts,
    ) -> Result<Settled<WouldMergeWith>, LandError> {
        crate::would_merge_with_settling(self.git, self.join, refs, squash, with, receipts)
    }

    fn land_batch_checked(
        &self, refs: &LandRefs, squash: &Squash, actor: &str, rule: Option<&EvidenceRule>, receipts: &Receipts,
    ) -> Result<Settled<EvidenceChecked<BatchLandAnswer>>, LandError> {
        crate::land_batch_checked_settling(
            self.git, self.log, self.join, self.fs, refs, squash, actor, rule, receipts,
        )
    }

    fn land_batch_checked_with_resolution(
        &self, refs: &LandRefs, squash: &Squash, resolution: &Oid, actor: &str, rule: Option<&EvidenceRule>,
        receipts: &Receipts,
    ) -> Result<Settled<EvidenceChecked<ResolvedLandAnswer>>, LandError> {
        crate::land_batch_checked_with_resolution(
            self.git, self.log, self.join, self.fs, refs, squash, resolution, actor, rule, receipts,
        )
    }

    fn back_out_batch(&self, refs: &LandRefs, actor: &str) -> Result<BatchBackOutAnswer, LandError> {
        crate::back_out_batch(self.git, self.log, self.fs, refs, actor)
    }

    fn commit_files_with_commit_hooks(
        &self, refs: &LandRefs, paths: &[PathBuf], message: &str, actor: &str,
    ) -> Result<CommitFilesAnswer, HookedCommitFilesCommitError> {
        crate::commit_files_with_commit_hooks(
            self.git, self.log, self.snapshot, self.fs, refs, paths, message, actor,
        )
    }

    fn read_landing_batch(&self) -> Result<Option<Vec<BatchMember>>, LandingStateError> {
        crate::read_landing_batch(self.git, self.fs)
    }

    fn read_landing_requests(&self) -> Result<Option<Vec<LandingRequest>>, LandingStateError> {
        crate::read_landing_requests(self.git, self.fs)
    }

    fn read_landing_resolutions(&self) -> Result<Option<Vec<(String, Oid)>>, LandingStateError> {
        crate::read_landing_resolutions(self.git, self.fs)
    }

    fn publish_with_push_judged_recorded(
        &self, refs: &LandRefs, actor: &str, push: bool, catch_up: bool, rule: Option<&EvidenceRule>,
    ) -> Result<PublishJudged, PublishRecordedError> {
        crate::publish_with_push_judged_recorded(
            self.git, self.log, self.origin, self.fs, refs, actor, push, catch_up, rule,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn publish_hotfix_recorded(
        &self, refs: &LandRefs, actor: &str, push: bool, catch_up: bool, rule: Option<&EvidenceRule>,
        hotfix_rule: Option<&HotfixRule>, hotfix: &Oid,
    ) -> Result<HotfixJudged, PublishRecordedError> {
        crate::publish_hotfix_recorded(
            self.git, self.log, self.origin, self.fs, refs, actor, push, catch_up, rule, hotfix_rule, hotfix,
        )
    }

    fn after_publish_pausing(
        &self, refs: &LandRefs, published: &ZoneRequests, others: &[ZoneRequests], actor: &str,
        receipts: &Receipts,
    ) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError> {
        crate::after_publish_pausing(self.git, self.log, self.join, refs, published, others, actor, receipts)
    }

    fn after_hotfix_pausing(
        &self, refs: &LandRefs, zones: &[ZoneRequests], actor: &str, receipts: &Receipts,
    ) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError> {
        crate::after_hotfix_pausing(self.git, self.log, self.join, refs, zones, actor, receipts)
    }

    fn pause_zone_replay(&self, folder: &Path, pause: &ZoneReplayPause) -> Result<PathBuf, ZonePauseError> {
        crate::pause_zone_replay(self.git, self.fs, folder, pause)
    }

    fn resolve_zone_replay(
        &self, folder: &Path, tree: &Oid, actor: &str, receipts: &Receipts, open_requests: &[OpenRequest],
    ) -> Result<Settled<ZoneResolved>, ZoneResolveError> {
        crate::resolve_zone_replay(
            self.git, self.log, self.join, self.fs, folder, tree, actor, receipts, open_requests,
        )
    }

    fn published_zone_squash(&self, refs: &LandRefs, zone: &str) -> Result<Option<Oid>, AfterPublishError> {
        crate::published_zone_squash(self.git, refs, zone)
    }

    fn check_hooks_path(&self) -> Result<(), HooksPathError> {
        crate::check_hooks_path(self.git)
    }

    fn check_chain(&self, chain: &str) -> Result<(), ChainError> {
        crate::check_chain(self.git, self.fs, chain)
    }

    fn read_guard_file(&self) -> Result<Option<GuardFile>, GuardError> {
        crate::read_guard_file(self.git, self.fs)
    }

    fn read_guard_chain(&self) -> Result<Option<String>, GuardError> {
        crate::read_guard_chain(self.git, self.fs)
    }

    fn guard_status(&self) -> Result<GuardState, GuardError> {
        crate::guard_status(self.git, self.fs)
    }

    fn guard_chain_status(&self) -> Result<GuardChainState, GuardError> {
        crate::guard_chain_status(self.git, self.fs)
    }

    fn guard_install_chained(
        &self, refs: &LandRefs, chain: Option<&str>, protected: &[String],
    ) -> Result<(), GuardError> {
        crate::guard_install_chained(self.git, self.fs, refs, chain, protected)
    }

    fn guard_uninstall(&self) -> Result<GuardRemoved, GuardError> {
        crate::guard_uninstall(self.git, self.fs)
    }

    fn read_guard_evidence(
        &self, hook: &GuardHook, input: &str, refs: &LandRefs,
    ) -> Result<Vec<OriginEvidence>, GitError> {
        crate::read_guard_evidence(self.git, hook, input, refs)
    }

    fn read_guard_packs(
        &self, hook: &GuardHook, input: &str, refs: &LandRefs, protected: &[String],
    ) -> Result<Vec<RefFacts>, GitError> {
        crate::read_guard_packs(self.git, self.fs, hook, input, refs, protected)
    }

    fn rewrite_old_guard_hooks(&self) -> Result<Vec<PathBuf>, GuardError> {
        crate::rewrite_old_guard_hooks(self.git, self.fs)
    }

    fn record_evidence(
        &self, name: &str, commit: &Oid, actor: &str, detail: &str, file: Option<&EvidenceFile>,
    ) -> Result<RecordEvidenceAnswer, EvidenceError> {
        crate::record_evidence(self.git, self.log, name, commit, actor, detail, file)
    }

    fn evidence_for(&self, commit: &Oid) -> Result<Vec<EvidenceEntry>, GitError> {
        crate::evidence_for(self.git, commit)
    }

    fn missing_evidence(
        &self, rule: &EvidenceRule, stage: EvidenceStage, commits: &[Oid],
    ) -> Result<Vec<EvidenceGap>, GitError> {
        crate::missing_evidence(self.git, rule, stage, commits)
    }

    fn bisect(
        &self, probe_root: &Path, refs: &LandRefs, last_pass: &Oid, failed: &Oid, test_command: &TestCommand,
        timeout: Duration,
    ) -> Result<BisectReport, BisectError> {
        crate::bisect(
            self.git, self.log, self.runner, probe_root, refs, last_pass, failed, test_command, timeout,
        )
    }

    fn culprit_resolution(&self, commit: &Oid) -> Result<Option<Oid>, BisectError> {
        crate::culprit_resolution(self.log, commit)
    }

    fn backup(&self, refs: &LandRefs, actor: &str) -> Result<Backup, BackupError> {
        crate::backup(self.git, self.log, refs, actor)
    }

    fn restore_backup(&self, refs: &LandRefs, host: &str, actor: &str) -> Result<Vec<Restored>, BackupError> {
        crate::restore_backup(self.git, self.log, refs, host, actor)
    }

    fn promote(
        &self, refs: &LandRefs, protected: &[String], branch: &str, commit: &str, actor: &str,
    ) -> Result<Promoted, PromoteError> {
        crate::promote(self.git, self.log, refs, protected, branch, commit, actor)
    }

    fn answer_rereview(&self, reviewed: &Oid, new: &Oid) -> Result<RereviewAnswer, RereviewError> {
        crate::answer_rereview(self.git, reviewed, new)
    }

    fn withdraw(&self, refs: &LandRefs, zone: &str, actor: &str) -> Result<WithdrawAnswer, WithdrawError> {
        crate::withdraw(self.git, self.log, self.fs, refs, zone, actor)
    }

    fn withdraw_request(
        &self, refs: &LandRefs, zone: &str, request: &str, actor: &str,
    ) -> Result<WithdrawAnswer, WithdrawError> {
        crate::withdraw_request(self.git, self.log, self.fs, refs, zone, request, actor)
    }
}
