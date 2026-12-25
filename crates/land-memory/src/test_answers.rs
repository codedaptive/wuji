use crate::test_values::{change_id, oid, pause, refs, settled, squash};
use crate::LandMemoryAnswer::{self, *};
use wuji_types::{
    self as types, BatchBackOutAnswer, BatchLandAnswer, BatchMember, BisectAnswer, BisectNotFound, BisectReport,
    CommitFilesAnswer, EvidenceChecked, EvidenceEntry, EvidenceGap, GuardChainState, GuardFile, GuardRemoved,
    GuardState, HookState, HotfixJudged, OriginEvidence, Promoted, PublishJudged, RecordEvidenceAnswer, RefFacts,
    RereviewAnswer, ResolvedLandAnswer, Restored, SquashAnswer, SquashPartAnswer, SquashRequestAnswer,
    WithdrawAnswer, ZoneMove, ZoneResolved,
};

pub(crate) fn every_answer() -> Vec<LandMemoryAnswer> {
    vec![
        ReadSquash(Ok(squash("1"))),
        SquashWithCommitHooks(Ok(settled(SquashAnswer::Made(squash("2"))))),
        SquashPartWithCommitHooks(Ok(settled(SquashPartAnswer::NoSquashOut))),
        SquashRequestWithCommitHooks(Ok(settled(SquashRequestAnswer::MergeInRequest { commit: oid("4") }))),
        WouldMerge(Ok(settled(types::WouldMerge::Yes))),
        WouldMergeWith(Ok(settled(types::WouldMergeWith::Clean))),
        LandBatchChecked(Ok(settled(EvidenceChecked::Done(BatchLandAnswer::Landed { integration: oid("7") })))),
        LandBatchCheckedWithResolution(Ok(settled(EvidenceChecked::Done(ResolvedLandAnswer::NotConflicted)))),
        BackOutBatch(Ok(BatchBackOutAnswer::NothingToBackOut)),
        CommitFilesWithCommitHooks(Ok(CommitFilesAnswer::Committed { commit: oid("a") })),
        ReadLandingBatch(Ok(Some(vec![BatchMember { change_id: change_id("l"), zone: "land".into() }]))),
        ReadLandingRequests(Ok(Some(vec![("x".into(), "y".into(), "z".into())]))),
        ReadLandingResolutions(Ok(Some(vec![("w".into(), oid("d"))]))),
        PublishWithPushJudgedRecorded(Ok(PublishJudged::RemoteBehind { found: None, expected: oid("e") })),
        PublishHotfixRecorded(Ok(HotfixJudged::RemoteDiverged { found: oid("f"), expected: oid("1") })),
        AfterPublishPausing(Ok((vec![settled(ZoneMove::Current { zone: "join".into(), tip: oid("2") })], vec![]))),
        AfterHotfixPausing(Ok((vec![], vec![pause("cli")]))),
        PauseZoneReplay(Ok("paused.json".into())),
        ResolveZoneReplay(Ok(settled(ZoneResolved::FilesWritten {
            written: vec!["w.txt".into()], skipped: vec!["k.txt".into()], gitlinks: vec![],
        }))),
        PublishedZoneSquash(Ok(Some(oid("3")))),
        CheckHooksPath(Ok(())),
        CheckChain(Ok(())),
        ReadGuardFile(Ok(Some(GuardFile { refs: refs(), chain: None, protected: vec!["stable".into()] }))),
        ReadGuardChain(Ok(Some("hooks/chain".into()))),
        GuardStatus(Ok(GuardState {
            refs: None, protected: vec!["release".into()], hooks_dir: "hooks".into(),
            reference_transaction: HookState::Wuji, pre_push: HookState::Foreign, shared: None, relative: None,
        })),
        GuardChainStatus(Ok(GuardChainState { chain: None, unrun: vec!["pre-push".into()] })),
        GuardInstallChained(Ok(())),
        GuardUninstall(Ok(GuardRemoved {
            removed: vec!["pre-push".into()], chain: None, hooks_path: None, shared: None,
        })),
        ReadGuardEvidence(Ok(vec![OriginEvidence {
            old: None, new: oid("4"), backward: true, names: vec!["unit".into()],
        }])),
        ReadGuardPacks(Ok(vec![RefFacts { refname: "refs/heads/main".into(), resolved: None, packed: Some(oid("5")) }])),
        RewriteOldGuardHooks(Ok(vec!["hooks/pre-push".into()])),
        RecordEvidence(Ok(RecordEvidenceAnswer::Recorded { refname: "refs/evidence/unit".into() })),
        EvidenceFor(Ok(vec![EvidenceEntry::Unreadable {
            name: "unit".into(), refname: "refs/evidence/unit".into(), why: "not a blob".into(),
        }])),
        MissingEvidence(Ok(vec![EvidenceGap { commit: oid("6"), name: "review".into() }])),
        Bisect(Ok(BisectReport { answer: BisectAnswer::NotFound(BisectNotFound::FailedPasses), probes: vec![] })),
        CulpritResolution(Ok(Some(oid("7")))),
        Backup(Ok(types::Backup { pushed: vec!["p".into()], unchanged: vec!["u".into()] })),
        RestoreBackup(Ok(vec![Restored::Same { refname: "refs/heads/zone".into() }])),
        Promote(Ok(Promoted::Held { to: oid("8") })),
        AnswerRereview(Ok(RereviewAnswer { text: "same".into(), same_patch: true })),
        Withdraw(Ok(WithdrawAnswer::Absent)),
        WithdrawRequest(Ok(WithdrawAnswer::Withdrawn { commit: oid("9"), change_id: None })),
    ]
}
