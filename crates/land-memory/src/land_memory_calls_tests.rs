// codechi:test zut
use crate::test_answers::every_answer;
use crate::test_calls::every_call;
use crate::test_values::{oid, open_request, pause, refs, rule, squash, zone_requests};
use crate::LandCall::{self, *};
use crate::LandMemory;
use std::time::Duration;
use wuji_api::LandOps;
use wuji_types::{EvidenceFile, EvidenceStage, GuardHook, HotfixRule, PushPlan, SquashPart, TestCommand};

fn squash_rows() -> Vec<(&'static str, LandCall)> {
    vec![
        ("read_squash", ReadSquash { commit: oid("1") }),
        ("squash_with_commit_hooks", SquashWithCommitHooks {
            refs: refs(), zone: "land".into(), actor: "ann".into(), message: Some("why".into()),
        }),
        ("squash_part_with_commit_hooks", SquashPartWithCommitHooks {
            refs: refs(), zone: "land".into(), part: SquashPart::Fix { request: "wo-2".into() }, actor: "ann".into(),
            message: None,
        }),
        ("squash_request_with_commit_hooks", SquashRequestWithCommitHooks {
            refs: refs(), zone: "land".into(), request: "wo-3".into(), request_ref: "refs/heads/wo-3".into(),
            base: Some(oid("2")), actor: "ann".into(), message: Some("why".into()),
        }),
        ("would_merge", WouldMerge { refs: refs(), squash: squash("3") }),
        ("would_merge_with", WouldMergeWith {
            refs: refs(), squash: squash("4"), with: vec![squash("5"), squash("6")],
        }),
        ("land_batch_checked", LandBatchChecked {
            refs: refs(), squash: squash("7"), actor: "ann".into(), rule: Some(rule("unit")),
        }),
        ("land_batch_checked_with_resolution", LandBatchCheckedWithResolution {
            refs: refs(), squash: squash("8"), resolution: oid("9"), actor: "ann".into(), rule: None,
        }),
        ("back_out_batch", BackOutBatch { refs: refs(), actor: "ann".into() }),
        ("commit_files_with_commit_hooks", CommitFilesWithCommitHooks {
            refs: refs(), paths: vec!["a.txt".into(), "b.txt".into()], message: "docs".into(), actor: "ann".into(),
        }),
        ("read_landing_batch", ReadLandingBatch),
        ("read_landing_requests", ReadLandingRequests),
        ("read_landing_resolutions", ReadLandingResolutions),
    ]
}

fn publish_rows() -> Vec<(&'static str, LandCall)> {
    vec![
        ("publish_with_push_judged_recorded", PublishWithPushJudgedRecorded {
            refs: refs(), actor: "ann".into(), push: true, catch_up: false, rule: Some(rule("review")),
        }),
        ("publish_hotfix_recorded", PublishHotfixRecorded {
            refs: refs(), actor: "ann".into(), push: false, catch_up: true, rule: None,
            hotfix_rule: Some(HotfixRule { names: vec!["bob".into()] }), hotfix: oid("a"),
        }),
        ("after_publish_pausing", AfterPublishPausing {
            refs: refs(), published: zone_requests("land"), others: vec![zone_requests("join"), zone_requests("cli")],
            actor: "ann".into(),
        }),
        ("after_hotfix_pausing", AfterHotfixPausing {
            refs: refs(), zones: vec![zone_requests("oplog")], actor: "ann".into(),
        }),
        ("pause_zone_replay", PauseZoneReplay { folder: "folder".into(), pause: pause("land") }),
        ("resolve_zone_replay", ResolveZoneReplay {
            folder: "folder".into(), tree: oid("b"), actor: "ann".into(), open_requests: vec![open_request("wo-4")],
        }),
        ("published_zone_squash", PublishedZoneSquash { refs: refs(), zone: "land".into() }),
    ]
}

fn guard_rows() -> Vec<(&'static str, LandCall)> {
    vec![
        ("check_hooks_path", CheckHooksPath),
        ("check_chain", CheckChain { chain: "hooks/chain".into() }),
        ("read_guard_file", ReadGuardFile),
        ("read_guard_chain", ReadGuardChain),
        ("guard_status", GuardStatus),
        ("guard_chain_status", GuardChainStatus),
        ("guard_install_chained", GuardInstallChained {
            refs: refs(), chain: Some("hooks/chain".into()), protected: vec!["stable".into()],
        }),
        ("guard_uninstall", GuardUninstall),
        ("read_guard_packs", ReadGuardPacks {
            hook: GuardHook::PrePush { remote: "origin".into(), url: "url".into(), push_urls: None },
            input: "packs input".into(), refs: refs(), protected: vec!["stable".into()],
        }),
        ("rewrite_old_guard_hooks", RewriteOldGuardHooks),
    ]
}

fn evidence_rows() -> Vec<(&'static str, LandCall)> {
    vec![
        ("record_evidence", RecordEvidence {
            name: "unit".into(), commit: oid("c"), actor: "ann".into(), detail: "passed".into(),
            file: Some(EvidenceFile { name: "log.txt".into(), bytes: vec![1, 2] }),
        }),
        ("evidence_for", EvidenceFor { commit: oid("d") }),
        ("missing_evidence", MissingEvidence {
            rule: rule("unit"), stage: EvidenceStage::Publish, commits: vec![oid("e"), oid("f")],
        }),
        ("bisect", Bisect {
            probe_root: "probes".into(), refs: refs(), last_pass: oid("1"), failed: oid("2"),
            test_command: TestCommand { program: "make".into(), args: vec!["check".into()] },
            timeout: Duration::from_secs(60),
        }),
        ("culprit_resolution", CulpritResolution { commit: oid("3") }),
        ("backup", Backup { refs: refs(), actor: "ann".into() }),
        ("restore_backup", RestoreBackup { refs: refs(), host: "omega".into(), actor: "ann".into() }),
        ("push_branch", PushBranch {
            remote: "origin".into(),
            plan: PushPlan { kind: "push".into(), refname: "refs/heads/feature".into(), tip: oid("6"), kept: None },
            actor: "ann".into(),
        }),
        ("promote", Promote {
            refs: refs(), protected: vec!["release".into()], branch: "release".into(), commit: "HEAD".into(),
            actor: "ann".into(),
        }),
        ("answer_rereview", AnswerRereview { reviewed: oid("4"), new: oid("5") }),
        ("withdraw", Withdraw { refs: refs(), zone: "land".into(), actor: "ann".into() }),
        ("withdraw_request", WithdrawRequest {
            refs: refs(), zone: "land".into(), request: "wo-5".into(), actor: "ann".into(),
        }),
        ("record_evidence with a bad name", RecordEvidence {
            name: "Bad Name".into(), commit: oid("6"), actor: "ann".into(), detail: "passed".into(), file: None,
        }),
    ]
}

#[test]
fn calls() {
    let land = LandMemory::new();
    every_answer().into_iter().for_each(|answer| land.set_answer(answer));
    every_call().into_iter().for_each(|call| call(&land));
    let _ = land.record_evidence("Bad Name", &oid("6"), "ann", "passed", None);
    let rows = [squash_rows(), publish_rows(), guard_rows(), evidence_rows()].concat();
    let calls = land.calls();
    assert_eq!(rows.len(), 43);
    assert_eq!(calls.len(), 43);
    for ((label, expected), call) in rows.into_iter().zip(calls) {
        assert_eq!(call, expected, "{label}");
    }
}
