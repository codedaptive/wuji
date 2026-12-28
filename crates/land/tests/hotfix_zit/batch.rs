// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, NOT_GUARDED, SQUASH_REF};
use join_memory::JoinMemory;
use land::{land_batch_checked_settling, publish_hotfix_recorded, publish_with_push_judged_recorded};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{
    BatchLandAnswer, HotfixJudged, PublishJudged, Receipts,
};

#[test]
fn in_flight_batch_is_preserved_when_hotfix_moves_origin() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let squash = fx.landed();
    let state = fx.landing();
    assert!(state.is_some());
    let h = fx.hotfix();
    assert_eq!(publish_hotfix_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, &h).unwrap(),
        HotfixJudged::Published { origin: h.clone(), integration_followed: false, pushed: true });
    assert_eq!(fx.branch("main"), h);
    assert_eq!(fx.remote_main(), h);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing(), state);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false).unwrap(),
        PublishJudged::OriginMoved { found: h.clone() });
    let join = JoinMemory::new(&fx.git);
    let BatchLandAnswer::Landed { integration } = land_batch_checked_settling(
        &fx.git, &log, &join, &fx.fs, &refs(), &squash, ACTOR, &Receipts(&|_: &Path| false),
    ).unwrap().answer else { panic!("the batch must land again") };
    assert_eq!(fx.git.commit_info(&integration).unwrap().parents, vec![h, squash.commit]);
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false).unwrap(),
        PublishJudged::Published { origin: integration.clone(), pushed: true });
    assert_eq!(fx.branch("main"), integration);
    assert_eq!(fx.remote_main(), integration);
}
