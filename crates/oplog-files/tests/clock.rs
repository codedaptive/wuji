// codechi:test zit
mod support;
use support::Owner;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn unix_now() {
    let owner = Owner::fresh();
    let before = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let nanos = owner.files.store().clock.unix_nanos();
    let seconds = oplog_files::unix_now();
    let after = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    assert!((before.as_secs()..=after.as_secs()).contains(&seconds));
    assert!((before.as_nanos()..=after.as_nanos()).contains(&nanos));
}
