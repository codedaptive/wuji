// codechi:test zit
use crate::fixture::{refs, Fixture, ID_A, OPEN_PUSH_OP_ID};
use land::{read_landing_status, LandingStatus, OpenPushIntent};
use oplog_memory::LogMemory;
use wuji_types::ChangeId;

#[test]
fn landing_status_names_an_open_push_intent() {
    let (fx, squash) = Fixture::landed();
    let log = LogMemory::new(&fx.git);
    fx.open_push_intent(&log, &squash.commit);
    assert_eq!(read_landing_status(&fx.git, &log, &fx.fs, &refs()).unwrap(), Some(LandingStatus {
        change_id: ChangeId::parse(ID_A).unwrap(), zone: "land".into(), squash: squash.commit.clone(),
        origin_at_start: fx.base.clone(), integration: squash.commit, resolution: None,
        open_push: Some(OpenPushIntent { op_id: OPEN_PUSH_OP_ID.into() }),
    }));
}

#[test]
fn with_no_publish_in_progress_the_landing_status_carries_no_intent() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    assert_eq!(read_landing_status(&fx.git, &log, &fx.fs, &refs()).unwrap(), None);
    let (fx, squash) = Fixture::landed();
    let log = LogMemory::new(&fx.git);
    assert_eq!(read_landing_status(&fx.git, &log, &fx.fs, &refs()).unwrap(), Some(LandingStatus {
        change_id: ChangeId::parse(ID_A).unwrap(), zone: "land".into(), squash: squash.commit.clone(),
        origin_at_start: fx.base.clone(), integration: squash.commit, resolution: None, open_push: None,
    }));
}
