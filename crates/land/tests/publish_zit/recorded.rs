use crate::fixture::{refs, Fixture, ACTOR};
use crate::push_close_lock::during_push;
use crate::require_none::REQUIRE_NONE;
use land::{publish_with_push_judged_recorded, PublishRecordedError};
use oplog::{open_intents, read_op_log};

fn push_not_recorded(refuse: bool) {
    let (fx, squash) = Fixture::landed();
    let answer = during_push(&fx.repo.path, &fx.common, refuse, || {
        publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE))
    });
    let records = read_op_log(&fx.common).unwrap().records;
    let open: Vec<_> = open_intents(&records).into_iter().filter(|r| r.kind == "publish-push").collect();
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
