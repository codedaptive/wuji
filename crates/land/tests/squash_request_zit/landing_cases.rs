// codechi:test zit
use crate::fixture::*;
use git_memory::GitMemory;
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{after_hotfix_settling, after_publish_settling, land_batch_checked_settling, publish_with_push_judged_recorded, squash_with_commit_hooks_settling};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{BatchLandAnswer, CheckedPublish, EvidenceChecked, EvidenceRule, MappedCommit, MappedReplay, MergeTreeOutcome,
    PublishAnswer, PublishJudged, PublishOutcome, Receipts, ReplayResult, Settled, SquashAnswer, SquashRequestAnswer, ZoneMove,
    ZoneRequests};

const NOT_GUARDED: Option<(&'static GitMemory, &'static LogMemory<'static, GitMemory>)> = None;

#[test]
fn request_landing_blocks_resquash_and_zone_batch_then_publish_cleans_only_request() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let request = fx.commit(&fx.base, &[("docs", "docs\n")], "docs work", REQUEST);
    fx.set_ref(ZONE_REF, &request);
    fx.set_ref(REQUEST_REF, &request);
    let receipts = Receipts(&|_: &Path| false);
    let zone_squash = match squash_with_commit_hooks_settling(&fx.git, &log, &join, &refs(), ZONE, ACTOR, None, &receipts).unwrap().answer {
        SquashAnswer::Made(squash) => squash,
        other => panic!("expected zone squash: {other:?}"),
    };
    join.set_answer(JoinMemoryAnswer::ReplayRangeStartWithOrigin(Ok(Some(request.clone()))));
    answer_clean(&join, &request);
    let request_squash = made(fx.squash(&log, &join, &fx.base));
    let rule = EvidenceRule { land: vec![], publish: vec![] };
    let land = land_batch_checked_settling(&fx.git, &log, &join, &fx.fs, &refs(), &request_squash, ACTOR, Some(&rule), &receipts).unwrap();
    assert_eq!(land.answer, EvidenceChecked::Done(BatchLandAnswer::Landed { integration: request_squash.commit.clone() }));
    assert_eq!(fx.squash(&log, &join, &fx.base), SquashRequestAnswer::Landing {
        commit: request_squash.commit.clone(), change_id: request_squash.change_id.clone(),
    });
    let before = fx.git.list_refs("refs/").unwrap();
    let records = log.read_op_log().unwrap().records;
    let refused = land_batch_checked_settling(&fx.git, &log, &join, &fx.fs, &refs(), &zone_squash, ACTOR, Some(&rule), &receipts).unwrap();
    assert_eq!(refused.answer, EvidenceChecked::Done(BatchLandAnswer::ZoneInBatch { zone: ZONE.into(), change_id: request_squash.change_id.clone() }));
    assert_eq!(fx.git.list_refs("refs/").unwrap(), before);
    assert_eq!(log.read_op_log().unwrap().records, records);
    let published = publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, false, false, Some(&rule)).unwrap();
    assert_eq!(published, PublishJudged::Checked(CheckedPublish::Done(PublishOutcome {
        answer: PublishAnswer::Published { origin: request_squash.commit.clone() }, pushed: false,
    })));
    assert_eq!(fx.git.read_ref(REQUEST_SQUASH_REF).unwrap(), None);
    assert_eq!(fx.git.read_ref("refs/wuji/squash/land").unwrap(), Some(zone_squash.commit.clone()));
    let zone = ZoneRequests { zone: ZONE.into(), requests: vec![] };
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(request_squash.commit.clone()),
        mapped: vec![MappedCommit { source: request.clone(), replayed: request_squash.commit.clone() }],
    }, settled: vec![] })));
    let moved = after_hotfix_settling(&fx.git, &log, &join, &refs(), &[zone.clone()], ACTOR, &receipts).unwrap();
    assert_eq!(moved[0].answer, ZoneMove::Moved { zone: ZONE.into(), old: request.clone(), new: request_squash.commit.clone(), rebase: vec![] });
    let record = format!("refs/wuji/replayed/land/{request}");
    assert_eq!(fx.git.read_ref(&record).unwrap(), Some(request_squash.commit.clone()));
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(request_squash.commit.clone()));
    let landed = land_batch_checked_settling(&fx.git, &log, &join, &fx.fs, &refs(), &zone_squash, ACTOR, Some(&rule), &receipts).unwrap();
    let EvidenceChecked::Done(BatchLandAnswer::Landed { integration }) = landed.answer else { panic!("expected zone landing: {:?}", landed.answer) };
    assert_eq!(fx.git.commit_info(&integration).unwrap().parents, vec![request_squash.commit.clone(), zone_squash.commit.clone()]);
    let published = publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, false, false, Some(&rule)).unwrap();
    assert_eq!(published, PublishJudged::Checked(CheckedPublish::Done(PublishOutcome {
        answer: PublishAnswer::Published { origin: integration.clone() }, pushed: false,
    })));
    let moved = after_publish_settling(&fx.git, &log, &join, &refs(), &zone, &[], ACTOR, &receipts).unwrap();
    assert_eq!(join.calls(), vec![
        JoinCall::SettleReceipts { onto: fx.base.clone(), outcome: MergeTreeOutcome::Clean(fx.git.commit_info(&request).unwrap().tree) },
        JoinCall::ReplayRangeStartWithOrigin { zone_tip: request.clone(), origin_tip: Some(fx.base.clone()), request_tip: request.clone(), base: Some(fx.base.clone()) },
        JoinCall::ReplayMappedById { base: fx.base.clone(), tip: request.clone(), onto: fx.base.clone() },
        JoinCall::ReplayMapped { base: fx.base.clone(), tip: ZONE_REF.into(), onto: request_squash.commit.clone() },
        JoinCall::SettleReceipts { onto: request_squash.commit.clone(), outcome: MergeTreeOutcome::Clean(fx.git.commit_info(&request).unwrap().tree) },
    ]);
    assert_eq!(moved[0].answer, ZoneMove::Moved { zone: ZONE.into(), old: request_squash.commit.clone(), new: integration.clone(), rebase: vec![] });
    assert_eq!(fx.git.read_ref("refs/heads/main").unwrap(), Some(integration.clone()));
    assert_eq!(fx.git.read_ref("refs/heads/integration").unwrap(), Some(integration.clone()));
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(integration));
    assert_eq!(fx.git.read_ref(REQUEST_REF).unwrap(), Some(request));
    assert_eq!(fx.git.read_ref(REQUEST_SQUASH_REF).unwrap(), None);
    assert_eq!(fx.git.read_ref("refs/wuji/squash/land").unwrap(), None);
    assert_eq!(fx.git.read_ref(&record).unwrap(), None);
}
