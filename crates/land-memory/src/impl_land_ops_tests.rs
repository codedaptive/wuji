// codechi:test zut
use crate::test_answers::every_answer;
use crate::test_calls::every_call;
use crate::test_values::{change_id, none, oid, pause, refs, rule, settled, squash, zone_requests};
use crate::{LandCall, LandMemory, LandMemoryAnswer};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::time::Duration;
use wuji_api::LandOps;
use wuji_types::{
    Backup, BackupError, BatchBackOutAnswer, BatchLandAnswer, BatchMember, BisectAnswer, BisectNotFound,
    BisectReport, BranchPush, CommitFilesAnswer, EvidenceChecked, EvidenceEntry, EvidenceError, EvidenceGap,
    EvidenceStage, GuardChainState, GuardFile, GuardHook, GuardRemoved, GuardState, HookState, HotfixJudged,
    PromoteError, Promoted, PublishJudged, PushPlan, Receipts, RecordEvidenceAnswer, RefFacts, RereviewAnswer,
    ResolvedLandAnswer, Restored, SquashAnswer, SquashPart, SquashPartAnswer, SquashRequestAnswer, TestCommand,
    WithdrawAnswer, WouldMerge, WouldMergeWith, ZoneMove, ZoneResolved,
};

fn answering() -> LandMemory {
    let land = LandMemory::new();
    every_answer().into_iter().for_each(|answer| land.set_answer(answer));
    land
}

fn squashes_and_batches(land: &LandMemory) {
    let (refs, r, one) = (refs(), Receipts(&none), oid("1"));
    assert_eq!(land.read_squash(&one).unwrap(), squash("1"), "read_squash");
    let made = settled(SquashAnswer::Made(squash("2")));
    assert_eq!(land.squash_with_commit_hooks(&refs, "z", "a", None, &r).unwrap(), made, "squash");
    let part = SquashPart::Without { requests: vec![] };
    let no_squash = settled(SquashPartAnswer::NoSquashOut);
    assert_eq!(land.squash_part_with_commit_hooks(&refs, "z", &part, "a", None, &r).unwrap(), no_squash, "part");
    let merge = settled(SquashRequestAnswer::MergeInRequest { commit: oid("4") });
    let request = land.squash_request_with_commit_hooks(&refs, "z", "q", "refs/q", None, "a", None, &r);
    assert_eq!(request.unwrap(), merge, "squash_request");
    assert_eq!(land.would_merge(&refs, &squash("a"), &r).unwrap(), settled(WouldMerge::Yes), "would_merge");
    let clean = settled(WouldMergeWith::Clean);
    assert_eq!(land.would_merge_with(&refs, &squash("a"), &[], &r).unwrap(), clean, "would_merge_with");
    let landed = settled(EvidenceChecked::Done(BatchLandAnswer::Landed { integration: oid("7") }));
    assert_eq!(land.land_batch_checked(&refs, &squash("a"), "a", None, &r).unwrap(), landed, "land_batch_checked");
    let not_conflicted = settled(EvidenceChecked::Done(ResolvedLandAnswer::NotConflicted));
    let resolved = land.land_batch_checked_with_resolution(&refs, &squash("a"), &one, "a", None, &r);
    assert_eq!(resolved.unwrap(), not_conflicted, "land_batch_checked_with_resolution");
    assert_eq!(land.back_out_batch(&refs, "a").unwrap(), BatchBackOutAnswer::NothingToBackOut, "back_out_batch");
    let committed = CommitFilesAnswer::Committed { commit: oid("a") };
    assert_eq!(land.commit_files_with_commit_hooks(&refs, &[], "m", "a").unwrap(), committed, "commit_files");
    let member = BatchMember { change_id: change_id("l"), zone: "land".into() };
    assert_eq!(land.read_landing_batch().unwrap(), Some(vec![member]), "read_landing_batch");
    let request = ("x".to_string(), "y".to_string(), "z".to_string());
    assert_eq!(land.read_landing_requests().unwrap(), Some(vec![request]), "read_landing_requests");
    let resolution = ("w".to_string(), oid("d"));
    assert_eq!(land.read_landing_resolutions().unwrap(), Some(vec![resolution]), "read_landing_resolutions");
}

fn publishing_and_replays(land: &LandMemory) {
    let (refs, r, one, folder) = (refs(), Receipts(&none), oid("1"), Path::new("f"));
    let behind = PublishJudged::RemoteBehind { found: None, expected: oid("e") };
    assert_eq!(land.publish_with_push_judged_recorded(&refs, "a", true, true, None).unwrap(), behind, "publish");
    let diverged = HotfixJudged::RemoteDiverged { found: oid("f"), expected: oid("1") };
    assert_eq!(land.publish_hotfix_recorded(&refs, "a", true, true, None, None, &one).unwrap(), diverged, "hotfix");
    let moves = (vec![settled(ZoneMove::Current { zone: "join".into(), tip: oid("2") })], vec![]);
    let published = land.after_publish_pausing(&refs, &zone_requests("z"), &[], "a", &r);
    assert_eq!(published.unwrap(), moves, "after_publish_pausing");
    let paused = (vec![], vec![pause("cli")]);
    assert_eq!(land.after_hotfix_pausing(&refs, &[], "a", &r).unwrap(), paused, "after_hotfix_pausing");
    assert_eq!(land.pause_zone_replay(folder, &pause("z")).unwrap(), PathBuf::from("paused.json"), "pause");
    let written = settled(ZoneResolved::FilesWritten {
        written: vec!["w.txt".into()], skipped: vec!["k.txt".into()], gitlinks: vec![],
    });
    assert_eq!(land.resolve_zone_replay(folder, &one, "a", &r, &[]).unwrap(), written, "resolve_zone_replay");
    assert_eq!(land.published_zone_squash(&refs, "z").unwrap(), Some(oid("3")), "published_zone_squash");
}

fn guard(land: &LandMemory) {
    let (refs, hook) = (refs(), GuardHook::ReferenceTransaction { state: "prepared".into() });
    assert!(land.check_hooks_path().is_ok(), "check_hooks_path");
    assert!(land.check_chain("c").is_ok(), "check_chain");
    let file = GuardFile { refs: refs.clone(), chain: None, protected: vec!["stable".into()] };
    assert_eq!(land.read_guard_file().unwrap(), Some(file), "read_guard_file");
    assert_eq!(land.read_guard_chain().unwrap(), Some("hooks/chain".to_string()), "read_guard_chain");
    let state = GuardState {
        refs: None, protected: vec!["release".into()], hooks_dir: "hooks".into(),
        reference_transaction: HookState::Wuji, pre_push: HookState::Foreign, shared: None, relative: None,
    };
    assert_eq!(land.guard_status().unwrap(), state, "guard_status");
    let chain = GuardChainState { chain: None, unrun: vec!["pre-push".into()] };
    assert_eq!(land.guard_chain_status().unwrap(), chain, "guard_chain_status");
    assert!(land.guard_install_chained(&refs, None, &[]).is_ok(), "guard_install_chained");
    let removed = GuardRemoved { removed: vec!["pre-push".into()], chain: None, hooks_path: None, shared: None };
    assert_eq!(land.guard_uninstall().unwrap(), removed, "guard_uninstall");
    let facts = RefFacts { refname: "refs/heads/main".into(), resolved: None, packed: Some(oid("5")) };
    assert_eq!(land.read_guard_packs(&hook, "i", &refs, &[]).unwrap(), vec![facts], "read_guard_packs");
    let rewritten = vec![PathBuf::from("hooks/pre-push")];
    assert_eq!(land.rewrite_old_guard_hooks().unwrap(), rewritten, "rewrite_old_guard_hooks");
}

fn evidence_and_recovery(land: &LandMemory) {
    let (refs, one) = (refs(), oid("1"));
    let recorded = RecordEvidenceAnswer::Recorded { refname: "refs/evidence/unit".into() };
    assert_eq!(land.record_evidence("unit", &one, "a", "d", None).unwrap(), recorded, "record_evidence");
    let entry = EvidenceEntry::Unreadable {
        name: "unit".into(), refname: "refs/evidence/unit".into(), why: "not a blob".into(),
    };
    assert_eq!(land.evidence_for(&one).unwrap(), vec![entry], "evidence_for");
    let gap = EvidenceGap { commit: oid("6"), name: "review".into() };
    let missing = land.missing_evidence(&rule("unit"), EvidenceStage::Land, &[]);
    assert_eq!(missing.unwrap(), vec![gap], "missing_evidence");
    let report = BisectReport { answer: BisectAnswer::NotFound(BisectNotFound::FailedPasses), probes: vec![] };
    let command = TestCommand { program: "make".into(), args: vec![] };
    let bisected = land.bisect(Path::new("p"), &refs, &one, &one, &command, Duration::from_secs(1));
    assert_eq!(bisected.unwrap(), report, "bisect");
    assert_eq!(land.culprit_resolution(&one).unwrap(), Some(oid("7")), "culprit_resolution");
    let backup = Backup { pushed: vec!["p".into()], unchanged: vec!["u".into()] };
    assert_eq!(land.backup(&refs, "a").unwrap(), backup, "backup");
    let same = Restored::Same { refname: "refs/heads/zone".into() };
    assert_eq!(land.restore_backup(&refs, "h", "a").unwrap(), vec![same], "restore_backup");
    let plan = PushPlan { kind: "push".into(), refname: "refs/heads/feature".into(), tip: one.clone(), kept: None };
    let ahead = BranchPush::RemoteAhead { remote_id: oid("b") };
    assert_eq!(land.push_branch("origin", plan, "ann"), ahead, "push_branch");
    assert_eq!(land.promote(&refs, &["b".into()], "b", "c", "a").unwrap(), Promoted::Held { to: oid("8") }, "promote");
    let rereview = RereviewAnswer { text: "same".into(), same_patch: true };
    assert_eq!(land.answer_rereview(&one, &one).unwrap(), rereview, "answer_rereview");
    assert_eq!(land.withdraw(&refs, "z", "a").unwrap(), WithdrawAnswer::Absent, "withdraw");
    let withdrawn = WithdrawAnswer::Withdrawn { commit: oid("9"), change_id: None };
    assert_eq!(land.withdraw_request(&refs, "z", "q", "a").unwrap(), withdrawn, "withdraw_request");
}

#[test]
fn answered_from_what_the_test_set() {
    let land = answering();
    squashes_and_batches(&land);
    publishing_and_replays(&land);
    guard(&land);
    evidence_and_recovery(&land);
    assert!(land.lock().answers.is_empty(), "every answer taken once");
}

#[test]
fn record_evidence_with_a_bad_name_keeps_the_set_answer() {
    let land = LandMemory::new();
    let recorded = || RecordEvidenceAnswer::Recorded { refname: "refs/evidence/unit".into() };
    land.set_answer(LandMemoryAnswer::RecordEvidence(Ok(recorded())));
    let refused = land.record_evidence("Bad Name", &oid("1"), "ann", "passed", None);
    assert!(matches!(refused, Err(EvidenceError::BadName { name }) if name == "Bad Name"), "bad name");
    assert_eq!(land.record_evidence("unit", &oid("1"), "ann", "passed", None).unwrap(), recorded(), "good name");
}

#[test]
fn record_evidence_with_a_bad_detail_keeps_the_set_answer() {
    let land = LandMemory::new();
    let recorded = || RecordEvidenceAnswer::Recorded { refname: "refs/evidence/unit".into() };
    land.set_answer(LandMemoryAnswer::RecordEvidence(Ok(recorded())));
    let refused = land.record_evidence("unit", &oid("1"), "ann", "two\nlines", None);
    assert!(matches!(refused, Err(EvidenceError::BadDetail { detail }) if detail == "two\nlines"), "bad detail");
    let call = LandCall::RecordEvidence {
        name: "unit".into(), commit: oid("1"), actor: "ann".into(), detail: "two\nlines".into(), file: None,
    };
    assert_eq!(land.calls(), vec![call], "refused call recorded");
    assert_eq!(land.record_evidence("unit", &oid("1"), "ann", "passed", None).unwrap(), recorded(), "good detail");
}

#[test]
fn restore_backup_with_a_bad_host_keeps_the_set_answer() {
    let land = LandMemory::new();
    let restored = || vec![Restored::Same { refname: "refs/heads/zone".into() }];
    land.set_answer(LandMemoryAnswer::RestoreBackup(Ok(restored())));
    let refused = land.restore_backup(&refs(), "a/b", "ann");
    assert!(matches!(refused, Err(BackupError::BadHost(host)) if host == "a/b"), "bad host");
    let call = LandCall::RestoreBackup { refs: refs(), host: "a/b".into(), actor: "ann".into() };
    assert_eq!(land.calls(), vec![call], "refused call recorded");
    assert_eq!(land.restore_backup(&refs(), "omega", "ann").unwrap(), restored(), "good host");
}

#[test]
fn promote_with_an_unprotected_branch_keeps_the_set_answer() {
    let land = LandMemory::new();
    let protected = ["main".to_string()];
    land.set_answer(LandMemoryAnswer::Promote(Ok(Promoted::Held { to: oid("8") })));
    let refused = land.promote(&refs(), &protected, "other", "HEAD", "ann");
    assert!(matches!(refused, Err(PromoteError::NotProtected { branch }) if branch == "other"), "not protected");
    let call = LandCall::Promote {
        refs: refs(), protected: vec!["main".into()], branch: "other".into(), commit: "HEAD".into(),
        actor: "ann".into(),
    };
    assert_eq!(land.calls(), vec![call], "refused call recorded");
    let promoted = land.promote(&refs(), &protected, "main", "HEAD", "ann");
    assert_eq!(promoted.unwrap(), Promoted::Held { to: oid("8") }, "protected branch");
}

#[test]
#[should_panic(expected = "LandMemory: no answer set for check_hooks_path")]
fn another_methods_answer_does_not_answer() {
    let land = LandMemory::new();
    land.set_answer(LandMemoryAnswer::CheckChain(Ok(())));
    drop(land.check_hooks_path());
}

fn panic_message(call: impl Fn()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(call)).unwrap_err();
    payload.downcast_ref::<String>().cloned().unwrap_or_default()
}

#[test]
fn no_answer_left_panics_naming_the_method() {
    let expected = [
        "LandMemory: no answer set for read_squash",
        "LandMemory: no answer set for squash_with_commit_hooks",
        "LandMemory: no answer set for squash_part_with_commit_hooks",
        "LandMemory: no answer set for squash_request_with_commit_hooks",
        "LandMemory: no answer set for would_merge",
        "LandMemory: no answer set for would_merge_with",
        "LandMemory: no answer set for land_batch_checked",
        "LandMemory: no answer set for land_batch_checked_with_resolution",
        "LandMemory: no answer set for back_out_batch",
        "LandMemory: no answer set for commit_files_with_commit_hooks",
        "LandMemory: no answer set for read_landing_batch",
        "LandMemory: no answer set for read_landing_requests",
        "LandMemory: no answer set for read_landing_resolutions",
        "LandMemory: no answer set for publish_with_push_judged_recorded",
        "LandMemory: no answer set for publish_hotfix_recorded",
        "LandMemory: no answer set for after_publish_pausing",
        "LandMemory: no answer set for after_hotfix_pausing",
        "LandMemory: no answer set for pause_zone_replay",
        "LandMemory: no answer set for resolve_zone_replay",
        "LandMemory: no answer set for published_zone_squash",
        "LandMemory: no answer set for check_hooks_path",
        "LandMemory: no answer set for check_chain",
        "LandMemory: no answer set for read_guard_file",
        "LandMemory: no answer set for read_guard_chain",
        "LandMemory: no answer set for guard_status",
        "LandMemory: no answer set for guard_chain_status",
        "LandMemory: no answer set for guard_install_chained",
        "LandMemory: no answer set for guard_uninstall",
        "LandMemory: no answer set for read_guard_packs",
        "LandMemory: no answer set for rewrite_old_guard_hooks",
        "LandMemory: no answer set for record_evidence",
        "LandMemory: no answer set for evidence_for",
        "LandMemory: no answer set for missing_evidence",
        "LandMemory: no answer set for bisect",
        "LandMemory: no answer set for culprit_resolution",
        "LandMemory: no answer set for backup",
        "LandMemory: no answer set for restore_backup",
        "LandMemory: no answer set for push_branch",
        "LandMemory: no answer set for promote",
        "LandMemory: no answer set for answer_rereview",
        "LandMemory: no answer set for withdraw",
        "LandMemory: no answer set for withdraw_request",
    ];
    let land = LandMemory::new();
    for (call, expected) in every_call().into_iter().zip(expected) {
        assert_eq!(panic_message(|| call(&land)), expected);
    }
}
