// codechi:test rit
use crate::fixture::{hotfix_rule, record, refs, Fixture, ACTOR, SQUASH_REF};
use crate::require_none::REQUIRE_NONE;
use join::Receipts;
use land::{
    land_batch_checked_settling, publish_hotfix_recorded, publish_with_push_judged_recorded, BatchLandAnswer,
    CheckedPublish, EvidenceChecked, HotfixJudged, HotfixOutcome, PublishAnswer, PublishJudged, PublishOutcome,
};
use std::path::Path;

#[test]
fn in_flight_batch_is_preserved_then_relanded_on_the_hotfix() {
    let fx = Fixture::new();
    let squash = fx.landed();
    let state = fx.landing();
    assert!(state.is_some());
    let h = fx.hotfix();
    record(&fx.git, "hotfix-proof", &h);
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: h.clone(), integration_followed: false, pushed: true })));
    assert_eq!(fx.branch("main"), h);
    assert_eq!(fx.remote_main(), h);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing(), state);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).unwrap(),
        PublishJudged::Checked(CheckedPublish::Done(PublishOutcome {
            answer: PublishAnswer::OriginMoved { found: h.clone() },
            pushed: false,
        })));
    let EvidenceChecked::Done(BatchLandAnswer::Landed { integration }) =
        land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).unwrap().answer else {
            panic!("the batch must land again");
        };
    assert_eq!(fx.git.commit_info(&integration).unwrap().parents, vec![h.clone(), squash.commit]);
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).unwrap(),
        PublishJudged::Checked(CheckedPublish::Done(PublishOutcome {
            answer: PublishAnswer::Published { origin: integration.clone() },
            pushed: true,
        })));
    assert_eq!(fx.branch("main"), integration);
    assert_eq!(fx.remote_main(), integration);
}
