// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, NOT_GUARDED};
use crate::require_none::REQUIRE_NONE;
use land::{publish_with_push_judged_recorded, PublishRecordedError};
use oplog_memory::LogMemory;
use wuji_api::LogOps;
use wuji_types::{open_intents, GitError, OplogError};

fn push_not_recorded(refuse: bool) {
    let (fx, squash) = Fixture::landed();
    let log = LogMemory::new(&fx.git);
    log.fail_once("close_intent", OplogError::StepRefused { why: "op log unavailable".into() });
    if refuse {
        fx.git.fail_once("push_labelled", GitError::refusal(vec![], "push unavailable"));
    }
    let answer = publish_with_push_judged_recorded(
        &fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE),
    );
    let records = log.read_op_log().unwrap().records;
    let open: Vec<_> = open_intents(&records).into_iter().filter(|record| record.kind == "publish-push").collect();
    assert_eq!(open.len(), 1);
    match answer {
        Err(PublishRecordedError::PushNotRecorded { op_id, pushed }) => {
            assert_eq!(op_id, open[0].op_id);
            assert_eq!(pushed, !refuse);
        }
        other => panic!("expected PushNotRecorded: {other:?}"),
    }
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.remote_main(), Some(if refuse { fx.base } else { squash.commit }));
}

macro_rules! cases {
    ($($name:ident: $refuse:expr),+ $(,)?) => {$(
        #[test]
        fn $name() { push_not_recorded($refuse); }
    )+};
}
cases!(push_landed_close_failed: false, push_refused_close_failed: true);
