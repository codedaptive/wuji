use crate::test_values::{none, oid, open_request, pause, refs, rule, squash, zone_requests};
use crate::LandMemory;
use std::path::Path;
use std::time::Duration;
use wuji_api::LandOps;
use wuji_types::{EvidenceFile, EvidenceStage, GuardHook, HotfixRule, PushPlan, Receipts, SquashPart, TestCommand};

pub(crate) fn every_call() -> [fn(&LandMemory); 42] {
    [
        |land| drop(land.read_squash(&oid("1"))),
        |land| drop(land.squash_with_commit_hooks(&refs(), "land", "ann", Some("why"), &Receipts(&none))),
        |land| {
            let part = SquashPart::Fix { request: "wo-2".into() };
            drop(land.squash_part_with_commit_hooks(&refs(), "land", &part, "ann", None, &Receipts(&none)))
        },
        |land| {
            drop(land.squash_request_with_commit_hooks(
                &refs(), "land", "wo-3", "refs/heads/wo-3", Some(&oid("2")), "ann", Some("why"), &Receipts(&none),
            ))
        },
        |land| drop(land.would_merge(&refs(), &squash("3"), &Receipts(&none))),
        |land| drop(land.would_merge_with(&refs(), &squash("4"), &[squash("5"), squash("6")], &Receipts(&none))),
        |land| drop(land.land_batch_checked(&refs(), &squash("7"), "ann", Some(&rule("unit")), &Receipts(&none))),
        |land| {
            drop(land.land_batch_checked_with_resolution(
                &refs(), &squash("8"), &oid("9"), "ann", None, &Receipts(&none),
            ))
        },
        |land| drop(land.back_out_batch(&refs(), "ann")),
        |land| drop(land.commit_files_with_commit_hooks(&refs(), &["a.txt".into(), "b.txt".into()], "docs", "ann")),
        |land| drop(land.read_landing_batch()),
        |land| drop(land.read_landing_requests()),
        |land| drop(land.read_landing_resolutions()),
        |land| drop(land.publish_with_push_judged_recorded(&refs(), "ann", true, false, Some(&rule("review")))),
        |land| {
            let hotfix_rule = HotfixRule { names: vec!["bob".into()] };
            drop(land.publish_hotfix_recorded(&refs(), "ann", false, true, None, Some(&hotfix_rule), &oid("a")))
        },
        |land| {
            let others = [zone_requests("join"), zone_requests("cli")];
            drop(land.after_publish_pausing(&refs(), &zone_requests("land"), &others, "ann", &Receipts(&none)))
        },
        |land| drop(land.after_hotfix_pausing(&refs(), &[zone_requests("oplog")], "ann", &Receipts(&none))),
        |land| drop(land.pause_zone_replay(Path::new("folder"), &pause("land"))),
        |land| {
            let open = [open_request("wo-4")];
            drop(land.resolve_zone_replay(Path::new("folder"), &oid("b"), "ann", &Receipts(&none), &open))
        },
        |land| drop(land.published_zone_squash(&refs(), "land")),
        |land| drop(land.check_hooks_path()),
        |land| drop(land.check_chain("hooks/chain")),
        |land| drop(land.read_guard_file()),
        |land| drop(land.read_guard_chain()),
        |land| drop(land.guard_status()),
        |land| drop(land.guard_chain_status()),
        |land| drop(land.guard_install_chained(&refs(), Some("hooks/chain"), &["stable".into()])),
        |land| drop(land.guard_uninstall()),
        |land| {
            let hook = GuardHook::PrePush { remote: "origin".into(), url: "url".into(), push_urls: None };
            drop(land.read_guard_packs(&hook, "packs input", &refs(), &["stable".into()]))
        },
        |land| drop(land.rewrite_old_guard_hooks()),
        |land| {
            let file = EvidenceFile { name: "log.txt".into(), bytes: vec![1, 2] };
            drop(land.record_evidence("unit", &oid("c"), "ann", "passed", Some(&file)))
        },
        |land| drop(land.evidence_for(&oid("d"))),
        |land| drop(land.missing_evidence(&rule("unit"), EvidenceStage::Publish, &[oid("e"), oid("f")])),
        |land| {
            let command = TestCommand { program: "make".into(), args: vec!["check".into()] };
            let timeout = Duration::from_secs(60);
            drop(land.bisect(Path::new("probes"), &refs(), &oid("1"), &oid("2"), &command, timeout))
        },
        |land| drop(land.culprit_resolution(&oid("3"))),
        |land| drop(land.backup(&refs(), "ann")),
        |land| drop(land.restore_backup(&refs(), "omega", "ann")),
        |land| {
            let plan = PushPlan { kind: "push".into(), refname: "refs/heads/feature".into(), tip: oid("6"), kept: None };
            drop(land.push_branch("origin", plan, "ann"))
        },
        |land| drop(land.promote(&refs(), &["release".into()], "release", "HEAD", "ann")),
        |land| drop(land.answer_rereview(&oid("4"), &oid("5"))),
        |land| drop(land.withdraw(&refs(), "land", "ann")),
        |land| drop(land.withdraw_request(&refs(), "land", "wo-5", "ann")),
    ]
}
