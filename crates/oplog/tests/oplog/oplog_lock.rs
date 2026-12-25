// codechi:test zut
use crate::{apply::{movement, NAME}, support::StandIns};
use oplog::{apply_in, read_op_log_in};
use wuji_types::{LockError, OpPhase, OplogError, PidState};
use std::time::Duration;

pub const HELD: &str = "pid=42\nhost=box\nkey=other\nsince=7\n";

#[test]
fn a_live_oplog_holder_past_the_bound_refuses_the_writer_naming_it() {
    let f = StandIns::new();
    f.memory.set_lock_text("oplog.lock", HELD);
    f.memory.set_pid_state(42, PidState::Alive(None));
    let store = f.memory.store();
    let op = movement(NAME, None, &f.commit(&[], "tip"));
    let result = apply_in(&f.git, store, &op);
    assert!(matches!(result, Err(OplogError::Lock(LockError::Held { holder, .. })) if holder.pid == 42 && holder.since == 7));
    assert!(store.clock.monotonic() > Duration::ZERO);
    assert_eq!(f.memory.log_bytes(), None);
    assert!(f.git.labels().is_empty());
}

#[test]
fn a_dead_oplog_holder_is_taken_over_and_logged_before_the_writer() {
    let f = StandIns::new();
    f.memory.set_host_name(Ok("box".into()));
    f.memory.set_lock_text("oplog.lock", HELD);
    f.memory.set_pid_state(42, PidState::Dead);
    let store = f.memory.store();
    apply_in(&f.git, store, &movement(NAME, None, &f.commit(&[], "tip"))).unwrap();
    let rows = read_op_log_in(store).unwrap().records;
    assert_eq!(rows.iter().map(|r| (r.kind.as_str(), r.phase)).collect::<Vec<_>>(), [
        ("lock-takeover", OpPhase::Intent), ("lock-takeover", OpPhase::Done),
        ("join", OpPhase::Intent), ("join", OpPhase::Done),
    ]);
    assert!(f.memory.lock_files().is_empty());
}
