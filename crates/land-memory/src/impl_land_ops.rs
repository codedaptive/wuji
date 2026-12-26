use crate::{LandCall, LandMemory, LandMemoryAnswer};
use std::path::{Path, PathBuf};
use std::time::Duration;
use wuji_api::LandOps;
use wuji_types::{
    check_backup_host, check_protected_branch, is_evidence_detail, is_evidence_name, AfterPublishError,
    Backup, BackupError, BatchBackOutAnswer, BatchLandAnswer, BatchMember,
    BisectError, BisectReport, BranchPush, ChainError, CommitFilesAnswer, EvidenceChecked, EvidenceEntry, EvidenceError,
    EvidenceFile, EvidenceGap, EvidenceRule, EvidenceStage, GitError, GuardChainState, GuardError, GuardFile,
    GuardHook, GuardRemoved, GuardState, HookedCommitFilesCommitError, HookedCommitSquashError, HooksPathError,
    HotfixJudged, HotfixRule, LandError, LandRefs, LandingRequest, LandingStateError, Oid, OpenRequest,
    PromoteError, Promoted, PublishJudged, PublishRecordedError, PushPlan, Receipts, RecordEvidenceAnswer,
    RefFacts, RereviewAnswer, RereviewError, ResolvedLandAnswer, Restored, Settled, Squash, SquashAnswer,
    SquashError, SquashPart, SquashPartAnswer, SquashPartError, SquashRequestAnswer, SquashRequestError,
    TestCommand, WithdrawAnswer, WithdrawError, WouldMerge, WouldMergeWith, ZoneMove, ZonePauseError,
    ZoneReplayPause, ZoneRequests, ZoneResolveError, ZoneResolved,
};

macro_rules! take {
    ($land:ident, $method:literal, $variant:ident) => {
        $land.take($method, |answer| match answer {
            LandMemoryAnswer::$variant(result) => Ok(result),
            other => Err(other),
        })
    };
}

macro_rules! record_and_take {
    ($land:ident, $method:literal, $variant:ident $($arguments:tt)?) => {{
        $land.lock().calls.push(LandCall::$variant $($arguments)?);
        take!($land, $method, $variant)
    }};
}

impl LandOps for LandMemory {
    fn read_squash(&self, commit: &Oid) -> Result<Squash, SquashError> {
        record_and_take!(self, "read_squash", ReadSquash { commit: commit.clone() })
    }
    fn squash_with_commit_hooks(
        &self, refs: &LandRefs, zone: &str, actor: &str, message: Option<&str>, _: &Receipts,
    ) -> Result<Settled<SquashAnswer>, HookedCommitSquashError> {
        record_and_take!(self, "squash_with_commit_hooks", SquashWithCommitHooks {
            refs: refs.clone(), zone: zone.to_string(), actor: actor.to_string(), message: message.map(str::to_string),
        })
    }
    fn squash_part_with_commit_hooks(
        &self, refs: &LandRefs, zone: &str, part: &SquashPart, actor: &str, message: Option<&str>, _: &Receipts,
    ) -> Result<Settled<SquashPartAnswer>, SquashPartError> {
        record_and_take!(self, "squash_part_with_commit_hooks", SquashPartWithCommitHooks {
            refs: refs.clone(), zone: zone.to_string(), part: part.clone(), actor: actor.to_string(),
            message: message.map(str::to_string),
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn squash_request_with_commit_hooks(
        &self, refs: &LandRefs, zone: &str, request: &str, request_ref: &str, base: Option<&Oid>, actor: &str,
        message: Option<&str>, _: &Receipts,
    ) -> Result<Settled<SquashRequestAnswer>, SquashRequestError> {
        record_and_take!(self, "squash_request_with_commit_hooks", SquashRequestWithCommitHooks {
            refs: refs.clone(), zone: zone.to_string(), request: request.to_string(),
            request_ref: request_ref.to_string(), base: base.cloned(), actor: actor.to_string(),
            message: message.map(str::to_string),
        })
    }
    fn would_merge(&self, refs: &LandRefs, squash: &Squash, _: &Receipts) -> Result<Settled<WouldMerge>, SquashError> {
        record_and_take!(self, "would_merge", WouldMerge { refs: refs.clone(), squash: squash.clone() })
    }
    fn would_merge_with(
        &self, refs: &LandRefs, squash: &Squash, with: &[Squash], _: &Receipts,
    ) -> Result<Settled<WouldMergeWith>, LandError> {
        record_and_take!(self, "would_merge_with", WouldMergeWith {
            refs: refs.clone(), squash: squash.clone(), with: with.to_vec(),
        })
    }
    fn land_batch_checked(
        &self, refs: &LandRefs, squash: &Squash, actor: &str, rule: Option<&EvidenceRule>, _: &Receipts,
    ) -> Result<Settled<EvidenceChecked<BatchLandAnswer>>, LandError> {
        record_and_take!(self, "land_batch_checked", LandBatchChecked {
            refs: refs.clone(), squash: squash.clone(), actor: actor.to_string(), rule: rule.cloned(),
        })
    }
    fn land_batch_checked_with_resolution(
        &self, refs: &LandRefs, squash: &Squash, resolution: &Oid, actor: &str, rule: Option<&EvidenceRule>,
        _: &Receipts,
    ) -> Result<Settled<EvidenceChecked<ResolvedLandAnswer>>, LandError> {
        record_and_take!(self, "land_batch_checked_with_resolution", LandBatchCheckedWithResolution {
            refs: refs.clone(), squash: squash.clone(), resolution: resolution.clone(), actor: actor.to_string(),
            rule: rule.cloned(),
        })
    }
    fn back_out_batch(&self, refs: &LandRefs, actor: &str) -> Result<BatchBackOutAnswer, LandError> {
        record_and_take!(self, "back_out_batch", BackOutBatch { refs: refs.clone(), actor: actor.to_string() })
    }
    fn commit_files_with_commit_hooks(
        &self, refs: &LandRefs, paths: &[PathBuf], message: &str, actor: &str,
    ) -> Result<CommitFilesAnswer, HookedCommitFilesCommitError> {
        record_and_take!(self, "commit_files_with_commit_hooks", CommitFilesWithCommitHooks {
            refs: refs.clone(), paths: paths.to_vec(), message: message.to_string(), actor: actor.to_string(),
        })
    }
    fn read_landing_batch(&self) -> Result<Option<Vec<BatchMember>>, LandingStateError> {
        record_and_take!(self, "read_landing_batch", ReadLandingBatch)
    }
    fn read_landing_requests(&self) -> Result<Option<Vec<LandingRequest>>, LandingStateError> {
        record_and_take!(self, "read_landing_requests", ReadLandingRequests)
    }
    fn read_landing_resolutions(&self) -> Result<Option<Vec<(String, Oid)>>, LandingStateError> {
        record_and_take!(self, "read_landing_resolutions", ReadLandingResolutions)
    }
    fn publish_with_push_judged_recorded(
        &self, refs: &LandRefs, actor: &str, push: bool, catch_up: bool, rule: Option<&EvidenceRule>,
    ) -> Result<PublishJudged, PublishRecordedError> {
        record_and_take!(self, "publish_with_push_judged_recorded", PublishWithPushJudgedRecorded {
            refs: refs.clone(), actor: actor.to_string(), push, catch_up, rule: rule.cloned(),
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn publish_hotfix_recorded(
        &self, refs: &LandRefs, actor: &str, push: bool, catch_up: bool, rule: Option<&EvidenceRule>,
        hotfix_rule: Option<&HotfixRule>, hotfix: &Oid,
    ) -> Result<HotfixJudged, PublishRecordedError> {
        record_and_take!(self, "publish_hotfix_recorded", PublishHotfixRecorded {
            refs: refs.clone(), actor: actor.to_string(), push, catch_up, rule: rule.cloned(),
            hotfix_rule: hotfix_rule.cloned(), hotfix: hotfix.clone(),
        })
    }
    fn after_publish_pausing(
        &self, refs: &LandRefs, published: &ZoneRequests, others: &[ZoneRequests], actor: &str, _: &Receipts,
    ) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError> {
        record_and_take!(self, "after_publish_pausing", AfterPublishPausing {
            refs: refs.clone(), published: published.clone(), others: others.to_vec(), actor: actor.to_string(),
        })
    }
    fn after_hotfix_pausing(
        &self, refs: &LandRefs, zones: &[ZoneRequests], actor: &str, _: &Receipts,
    ) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError> {
        record_and_take!(self, "after_hotfix_pausing", AfterHotfixPausing {
            refs: refs.clone(), zones: zones.to_vec(), actor: actor.to_string(),
        })
    }
    fn pause_zone_replay(&self, folder: &Path, pause: &ZoneReplayPause) -> Result<PathBuf, ZonePauseError> {
        record_and_take!(self, "pause_zone_replay", PauseZoneReplay {
            folder: folder.to_path_buf(), pause: pause.clone(),
        })
    }
    fn resolve_zone_replay(
        &self, folder: &Path, tree: &Oid, actor: &str, _: &Receipts, open_requests: &[OpenRequest],
    ) -> Result<Settled<ZoneResolved>, ZoneResolveError> {
        record_and_take!(self, "resolve_zone_replay", ResolveZoneReplay {
            folder: folder.to_path_buf(), tree: tree.clone(), actor: actor.to_string(),
            open_requests: open_requests.to_vec(),
        })
    }
    fn published_zone_squash(&self, refs: &LandRefs, zone: &str) -> Result<Option<Oid>, AfterPublishError> {
        record_and_take!(self, "published_zone_squash", PublishedZoneSquash {
            refs: refs.clone(), zone: zone.to_string(),
        })
    }
    fn check_hooks_path(&self) -> Result<(), HooksPathError> {
        record_and_take!(self, "check_hooks_path", CheckHooksPath)
    }
    fn check_chain(&self, chain: &str) -> Result<(), ChainError> {
        record_and_take!(self, "check_chain", CheckChain { chain: chain.to_string() })
    }
    fn read_guard_file(&self) -> Result<Option<GuardFile>, GuardError> {
        record_and_take!(self, "read_guard_file", ReadGuardFile)
    }
    fn read_guard_chain(&self) -> Result<Option<String>, GuardError> {
        record_and_take!(self, "read_guard_chain", ReadGuardChain)
    }
    fn guard_status(&self) -> Result<GuardState, GuardError> {
        record_and_take!(self, "guard_status", GuardStatus)
    }
    fn guard_chain_status(&self) -> Result<GuardChainState, GuardError> {
        record_and_take!(self, "guard_chain_status", GuardChainStatus)
    }
    fn guard_install_chained(
        &self, refs: &LandRefs, chain: Option<&str>, protected: &[String],
    ) -> Result<(), GuardError> {
        record_and_take!(self, "guard_install_chained", GuardInstallChained {
            refs: refs.clone(), chain: chain.map(str::to_string), protected: protected.to_vec(),
        })
    }
    fn guard_uninstall(&self) -> Result<GuardRemoved, GuardError> {
        record_and_take!(self, "guard_uninstall", GuardUninstall)
    }
    fn read_guard_packs(
        &self, hook: &GuardHook, input: &str, refs: &LandRefs, protected: &[String],
    ) -> Result<Vec<RefFacts>, GitError> {
        record_and_take!(self, "read_guard_packs", ReadGuardPacks {
            hook: hook.clone(), input: input.to_string(), refs: refs.clone(), protected: protected.to_vec(),
        })
    }
    fn rewrite_old_guard_hooks(&self) -> Result<Vec<PathBuf>, GuardError> {
        record_and_take!(self, "rewrite_old_guard_hooks", RewriteOldGuardHooks)
    }
    fn record_evidence(
        &self, name: &str, commit: &Oid, actor: &str, detail: &str, file: Option<&EvidenceFile>,
    ) -> Result<RecordEvidenceAnswer, EvidenceError> {
        self.lock().calls.push(LandCall::RecordEvidence {
            name: name.to_string(), commit: commit.clone(), actor: actor.to_string(), detail: detail.to_string(),
            file: file.cloned(),
        });
        if !is_evidence_name(name) {
            return Err(EvidenceError::BadName { name: name.to_string() });
        }
        if !is_evidence_detail(detail) {
            return Err(EvidenceError::BadDetail { detail: detail.to_string() });
        }
        take!(self, "record_evidence", RecordEvidence)
    }
    fn evidence_for(&self, commit: &Oid) -> Result<Vec<EvidenceEntry>, GitError> {
        record_and_take!(self, "evidence_for", EvidenceFor { commit: commit.clone() })
    }
    fn missing_evidence(
        &self, rule: &EvidenceRule, stage: EvidenceStage, commits: &[Oid],
    ) -> Result<Vec<EvidenceGap>, GitError> {
        record_and_take!(self, "missing_evidence", MissingEvidence {
            rule: rule.clone(), stage, commits: commits.to_vec(),
        })
    }
    fn bisect(
        &self, probe_root: &Path, refs: &LandRefs, last_pass: &Oid, failed: &Oid, test_command: &TestCommand,
        timeout: Duration,
    ) -> Result<BisectReport, BisectError> {
        record_and_take!(self, "bisect", Bisect {
            probe_root: probe_root.to_path_buf(), refs: refs.clone(), last_pass: last_pass.clone(),
            failed: failed.clone(), test_command: test_command.clone(), timeout,
        })
    }
    fn culprit_resolution(&self, commit: &Oid) -> Result<Option<Oid>, BisectError> {
        record_and_take!(self, "culprit_resolution", CulpritResolution { commit: commit.clone() })
    }
    fn backup(&self, refs: &LandRefs, actor: &str) -> Result<Backup, BackupError> {
        record_and_take!(self, "backup", Backup { refs: refs.clone(), actor: actor.to_string() })
    }
    fn restore_backup(&self, refs: &LandRefs, host: &str, actor: &str) -> Result<Vec<Restored>, BackupError> {
        self.lock().calls.push(LandCall::RestoreBackup {
            refs: refs.clone(), host: host.to_string(), actor: actor.to_string(),
        });
        check_backup_host(host)?;
        take!(self, "restore_backup", RestoreBackup)
    }
    fn push_branch(&self, remote: &str, plan: PushPlan, actor: &str) -> BranchPush {
        record_and_take!(self, "push_branch", PushBranch {
            remote: remote.to_string(), plan, actor: actor.to_string(),
        })
    }
    fn promote(
        &self, refs: &LandRefs, protected: &[String], branch: &str, commit: &str, actor: &str,
    ) -> Result<Promoted, PromoteError> {
        self.lock().calls.push(LandCall::Promote {
            refs: refs.clone(), protected: protected.to_vec(), branch: branch.to_string(), commit: commit.to_string(),
            actor: actor.to_string(),
        });
        check_protected_branch(protected, branch)?;
        take!(self, "promote", Promote)
    }
    fn answer_rereview(&self, reviewed: &Oid, new: &Oid) -> Result<RereviewAnswer, RereviewError> {
        record_and_take!(self, "answer_rereview", AnswerRereview { reviewed: reviewed.clone(), new: new.clone() })
    }
    fn withdraw(&self, refs: &LandRefs, zone: &str, actor: &str) -> Result<WithdrawAnswer, WithdrawError> {
        record_and_take!(self, "withdraw", Withdraw {
            refs: refs.clone(), zone: zone.to_string(), actor: actor.to_string(),
        })
    }
    fn withdraw_request(
        &self, refs: &LandRefs, zone: &str, request: &str, actor: &str,
    ) -> Result<WithdrawAnswer, WithdrawError> {
        record_and_take!(self, "withdraw_request", WithdrawRequest {
            refs: refs.clone(), zone: zone.to_string(), request: request.to_string(), actor: actor.to_string(),
        })
    }
}
