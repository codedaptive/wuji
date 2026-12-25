use std::path::PathBuf;
use std::time::Duration;
use wuji_types::{
    EvidenceFile, EvidenceRule, EvidenceStage, GuardHook, HotfixRule, LandRefs, Oid, OpenRequest, PushPlan, Squash, SquashPart,
    TestCommand, ZoneReplayPause, ZoneRequests,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LandCall {
    ReadSquash { commit: Oid },
    SquashWithCommitHooks { refs: LandRefs, zone: String, actor: String, message: Option<String> },
    SquashPartWithCommitHooks {
        refs: LandRefs, zone: String, part: SquashPart, actor: String, message: Option<String>,
    },
    SquashRequestWithCommitHooks {
        refs: LandRefs, zone: String, request: String, request_ref: String, base: Option<Oid>, actor: String,
        message: Option<String>,
    },
    WouldMerge { refs: LandRefs, squash: Squash },
    WouldMergeWith { refs: LandRefs, squash: Squash, with: Vec<Squash> },
    LandBatchChecked { refs: LandRefs, squash: Squash, actor: String, rule: Option<EvidenceRule> },
    LandBatchCheckedWithResolution {
        refs: LandRefs, squash: Squash, resolution: Oid, actor: String, rule: Option<EvidenceRule>,
    },
    BackOutBatch { refs: LandRefs, actor: String },
    CommitFilesWithCommitHooks { refs: LandRefs, paths: Vec<PathBuf>, message: String, actor: String },
    ReadLandingBatch,
    ReadLandingRequests,
    ReadLandingResolutions,
    PublishWithPushJudgedRecorded {
        refs: LandRefs, actor: String, push: bool, catch_up: bool, rule: Option<EvidenceRule>,
    },
    PublishHotfixRecorded {
        refs: LandRefs, actor: String, push: bool, catch_up: bool, rule: Option<EvidenceRule>,
        hotfix_rule: Option<HotfixRule>, hotfix: Oid,
    },
    AfterPublishPausing { refs: LandRefs, published: ZoneRequests, others: Vec<ZoneRequests>, actor: String },
    AfterHotfixPausing { refs: LandRefs, zones: Vec<ZoneRequests>, actor: String },
    PauseZoneReplay { folder: PathBuf, pause: ZoneReplayPause },
    ResolveZoneReplay { folder: PathBuf, tree: Oid, actor: String, open_requests: Vec<OpenRequest> },
    PublishedZoneSquash { refs: LandRefs, zone: String },
    CheckHooksPath,
    CheckChain { chain: String },
    ReadGuardFile,
    ReadGuardChain,
    GuardStatus,
    GuardChainStatus,
    GuardInstallChained { refs: LandRefs, chain: Option<String>, protected: Vec<String> },
    GuardUninstall,
    ReadGuardPacks { hook: GuardHook, input: String, refs: LandRefs, protected: Vec<String> },
    RewriteOldGuardHooks,
    RecordEvidence { name: String, commit: Oid, actor: String, detail: String, file: Option<EvidenceFile> },
    EvidenceFor { commit: Oid },
    MissingEvidence { rule: EvidenceRule, stage: EvidenceStage, commits: Vec<Oid> },
    Bisect {
        probe_root: PathBuf, refs: LandRefs, last_pass: Oid, failed: Oid, test_command: TestCommand,
        timeout: Duration,
    },
    CulpritResolution { commit: Oid },
    Backup { refs: LandRefs, actor: String },
    RestoreBackup { refs: LandRefs, host: String, actor: String },
    PushBranch { remote: String, plan: PushPlan, actor: String },
    Promote { refs: LandRefs, protected: Vec<String>, branch: String, commit: String, actor: String },
    AnswerRereview { reviewed: Oid, new: Oid },
    Withdraw { refs: LandRefs, zone: String, actor: String },
    WithdrawRequest { refs: LandRefs, zone: String, request: String, actor: String },
}
