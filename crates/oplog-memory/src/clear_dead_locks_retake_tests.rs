use crate::clear_dead_locks_retake;
use std::path::PathBuf;
use wuji_types::{LockError, LockName, LockRecord, PidState};

fn holder(key: &str, since: u64) -> LockRecord {
    LockRecord { pid: 7, host: "memory".into(), key: key.into(), since, start: None }
}

#[test]
fn clear_dead_locks_retake() {
    for (case, now, pids, expected) in [
        (
            "replaced holder",
            holder("other", 9),
            [(7, PidState::Alive(None))],
            Ok((vec![], vec![(LockName::Land, holder("other", 9))])),
        ),
        (
            "record changed",
            holder("busy", 8),
            [(7, PidState::Dead)],
            Ok((vec![], vec![(LockName::Land, holder("busy", 8))])),
        ),
        (
            "judged dead now live",
            holder("busy", 7),
            [(7, PidState::Alive(None))],
            Err((PathBuf::from("land.lock"), holder("busy", 7))),
        ),
    ] {
        let got = match clear_dead_locks_retake::clear_dead_locks_retake(
            vec![("land.lock".to_string(), LockName::Land, holder("busy", 7))],
            &[(LockName::Land, now)],
            "memory",
            |pid| pids.iter().find(|(p, _)| *p == pid).map_or(PidState::Dead, |(_, s)| *s),
        ) {
            Ok(cleared) => Ok(cleared),
            Err(LockError::Held { path, holder, .. }) => Err((path, holder)),
            Err(other) => panic!("{case}: {other:?}"),
        };
        assert_eq!(got, expected, "{case}");
    }
}
