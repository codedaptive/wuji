// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, NOT_GUARDED, OPEN_PUSH_OP_ID, SQUASH_REF};
use crate::require_none::REQUIRE_NONE;
use crate::require_publish_done::require_publish_done;
use land::{publish_with_push_judged_recorded, PublishAnswer, PublishError, PublishOutcome, PublishRecordedError};
use oplog_memory::LogMemory;
use wuji_api::{GitRefs, LogOps};
use wuji_types::OpPhase;

#[test]
fn open_push_intent_refuses_push_off_then_push_on_finishes() {
    let (fx, squash) = Fixture::landed();
    let log = LogMemory::new(&fx.git);
    fx.open_push_intent(&log, &squash.commit);
    let landing = fx.landing_json();
    let records = log.read_op_log().unwrap().records.len();
    let result = publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, false, false, Some(&REQUIRE_NONE)).map(require_publish_done);
    assert!(matches!(&result, Err(PublishRecordedError::Publish(PublishError::PushIntent { op_id, phase: OpPhase::Intent })) if op_id == OPEN_PUSH_OP_ID), "{result:?}");
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing_json(), landing);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
    assert_eq!(log.read_op_log().unwrap().records.len(), records);
    assert_eq!(fx.remote_main(), Some(fx.base.clone()));
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap(), PublishOutcome { answer: PublishAnswer::Published { origin: squash.commit.clone() }, pushed: true });
    assert_eq!(fx.branch("main"), squash.commit);
    assert_eq!(fx.remote_main(), Some(squash.commit));
}
