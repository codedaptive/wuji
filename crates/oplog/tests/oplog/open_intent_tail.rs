// codechi:test zut
use crate::seeded::{line, movement};
use crate::support::StandIns;
use oplog::open_intent_in;
use wuji_types::{OpPhase::*, OplogError};

#[test]
fn open_intent_tail_matches_whole_log() {
    let f = StandIns::new();
    let moves = vec![movement("refs/wuji/a", None, &f.commit(&[], "new"))];
    let log = line("open", Intent, &moves) + "{\n" + &line("done", Intent, &moves)
        + &line("failed", Intent, &moves) + &line("done", Done, &moves) + &line("failed", Failed, &moves);
    f.memory.set_log_bytes(&[log.as_bytes(), b"\xe2\x82"].concat());
    for (id, expected) in [("open", Some(moves)), ("done", None), ("failed", None), ("missing", None)] {
        assert_eq!(open_intent_in(f.memory.store(), id).unwrap(), expected, "{id}");
    }
}

#[test]
fn open_intent_tail_stops_before_early_malformed_line() {
    let f = StandIns::new();
    let log = line("old", Intent, &[]) + "{}\n" + &line("recent", Intent, &[]);
    f.memory.set_log_bytes(log.as_bytes());
    assert_eq!(open_intent_in(f.memory.store(), "recent").unwrap(), Some(vec![]));
    assert!(matches!(open_intent_in(f.memory.store(), "old"), Err(OplogError::Malformed { line: None, .. })));
}
